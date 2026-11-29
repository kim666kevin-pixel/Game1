import { useCallback, useEffect, useRef, useState } from "react";
import {
  DrawerQuickDto,
  exportSaveCode,
  FarmingPanelDto,
  fetchDrawerQuick,
  fetchFarmingPanel,
  fetchFishingPanel,
  fetchHudSummary,
  fetchProgressionPanel,
  fetchSensorMode,
  FishingPanelDto,
  FocusSensorMode,
  hideL2Drawer,
  HudSummary,
  importSaveCode,
  openL3Console,
  ProgressionPanelDto,
  saveNow,
  sendGameCommand,
  setCaptureExcluded,
  setSensorMode,
  startL1DragAndSnap,
  toggleBossKey,
  toggleL2Drawer,
} from "./tauriBridge";

const SKINS = ["ime", "monitor", "ide"] as const;
type SkinId = (typeof SKINS)[number];
const OPACITIES = [1.0, 0.85, 0.65] as const;

const DEFAULT_HUD: HudSummary = {
  skin_id: "ime",
  season_label: "立春",
  rate_display: "1.2/s",
  focus_pct: 86,
  pending_count: 1,
  coin_display: "0",
};

const DEFAULT_DRAWER: DrawerQuickDto = {
  hud: DEFAULT_HUD,
  recent_events: [{ ts_ms: 0, text: "农田引擎就绪，等待首次收割" }],
  auto_replant: true,
  boss_hidden: false,
  offline_flux_secs: 0,
  last_offline_report: null,
};

function getRoute(): "l1" | "l2" | "l3" {
  const hash = window.location.hash.split("?")[0].replace(/^#\/?/, "");
  if (hash === "l1") return "l1";
  if (hash === "l2") return "l2";
  return "l3";
}

function formatL1Text(hud: HudSummary, skin: SkinId, tickerTick: number): [string, string] {
  const showPendingHint = hud.pending_count > 0 && tickerTick % 4 === 3;
  if (skin === "monitor") {
    return [
      `CPU ${hud.rate_display} | MEM ${hud.focus_pct}%`,
      showPendingHint ? `IO(${hud.pending_count})` : `${hud.coin_display}B`,
    ];
  }
  if (skin === "ide") {
    return [
      `main* | UTF-8 | ${hud.rate_display}`,
      showPendingHint ? `Tasks(${hud.pending_count})` : `${hud.focus_pct}%`,
    ];
  }
  return [
    `拼 | ${hud.season_label} · ${hud.rate_display}`,
    showPendingHint ? `待收(${hud.pending_count})` : `充能 ${hud.focus_pct}%`,
  ];
}

export function App() {
  const [route, setRoute] = useState<"l1" | "l2" | "l3">(getRoute);
  const [hud, setHud] = useState<HudSummary>(DEFAULT_HUD);
  const [drawer, setDrawer] = useState<DrawerQuickDto>(DEFAULT_DRAWER);
  const [skin, setSkin] = useState<SkinId>("ime");
  const [opacityIdx, setOpacityIdx] = useState<number>(0);
  const [tickerTick, setTickerTick] = useState<number>(0);
  const [captureExcluded, setCaptureExcludedState] = useState<boolean>(true);
  const [sensor, setSensor] = useState<FocusSensorMode>("activity_poll");
  const [saveCodeInput, setSaveCodeInput] = useState<string>("");
  const [saveStatus, setSaveStatus] = useState<string>("");
  const [farming, setFarming] = useState<FarmingPanelDto | null>(null);
  const [fishing, setFishing] = useState<FishingPanelDto | null>(null);
  const [progression, setProgression] = useState<ProgressionPanelDto | null>(null);
  const [l3Tab, setL3Tab] = useState<"farming" | "fishing" | "progression">("farming");
  const dragStartRef = useRef<{ x: number; y: number } | null>(null);
  const didDragRef = useRef<boolean>(false);

  const refreshDrawer = useCallback(async () => {
    const next = await fetchDrawerQuick();
    if (next) {
      setDrawer(next);
      setHud(next.hud);
    }
    if (route === "l3") {
      const [f, fi, pr] = await Promise.all([
        fetchFarmingPanel(),
        fetchFishingPanel(),
        fetchProgressionPanel(),
      ]);
      if (f) setFarming(f);
      if (fi) setFishing(fi);
      if (pr) setProgression(pr);
    }
  }, [route]);

  useEffect(() => {
    const onHashChange = () => setRoute(getRoute());
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  useEffect(() => {
    const timer = window.setInterval(async () => {
      setTickerTick((t) => t + 1);
      if (route === "l2" || route === "l3") {
        await refreshDrawer();
      } else {
        const next = await fetchHudSummary();
        if (next) setHud(next);
      }
    }, 1000);
    return () => window.clearInterval(timer);
  }, [route, refreshDrawer]);

  useEffect(() => {
    if (route === "l3") {
      void refreshDrawer();
      void fetchSensorMode().then((m) => {
        if (m) setSensor(m);
      });
    }
    if (route !== "l2") return;
    void refreshDrawer();
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void hideL2Drawer();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [route, refreshDrawer]);

  const cycleSkin = async () => {
    const next = SKINS[(SKINS.indexOf(skin) + 1) % SKINS.length];
    setSkin(next);
    const res = await sendGameCommand({ cmd: "toggle_disguise_skin", skin_id: next });
    if (res) setHud(res.hud);
    if (route === "l2" || route === "l3") await refreshDrawer();
  };

  if (route === "l1") {
    const [left, right] = formatL1Text(hud, skin, tickerTick);
    return (
      <div
        className={`l1-bar l1-skin-${skin}`}
        style={{ opacity: OPACITIES[opacityIdx] }}
        title="单击展开抽屉 | 双击打开 L3 控制台 | 拖拽吸附边缘 | 右键切换皮肤"
        onMouseDown={(e) => {
          if (e.button === 0 && !e.altKey) {
            dragStartRef.current = { x: e.clientX, y: e.clientY };
            didDragRef.current = false;
          }
        }}
        onMouseMove={(e) => {
          if (dragStartRef.current && !didDragRef.current) {
            const dx = Math.abs(e.clientX - dragStartRef.current.x);
            const dy = Math.abs(e.clientY - dragStartRef.current.y);
            if (dx > 4 || dy > 4) {
              didDragRef.current = true;
              dragStartRef.current = null;
              void startL1DragAndSnap();
            }
          }
        }}
        onMouseUp={(e) => {
          if (e.button === 0 && dragStartRef.current && !didDragRef.current && !e.altKey) {
            void toggleL2Drawer();
          }
          dragStartRef.current = null;
        }}
        onDoubleClick={() => void openL3Console()}
        onClick={(e) => {
          if (e.altKey) {
            setOpacityIdx((i) => (i + 1) % OPACITIES.length);
          }
        }}
        onContextMenu={(e) => {
          e.preventDefault();
          void cycleSkin();
        }}
      >
        <span className="l1-left">{left}</span>
        <span className="l1-right">{right}</span>
      </div>
    );
  }

  if (route === "l2") {
    return (
      <div className="l2-drawer">
        <div className="l2-header">
          <span>快捷面板 · {drawer.hud.season_label}</span>
          <span>{drawer.hud.rate_display} | 专注 {drawer.hud.focus_pct}%</span>
        </div>
        <div className="l2-actions">
          <button
            className="btn-plain"
            onClick={async () => {
              await sendGameCommand({ cmd: "harvest_all", node_group: "farming" });
              await refreshDrawer();
            }}
          >
            [一键收种]
          </button>
          <button
            className="btn-plain"
            onClick={async () => {
              await sendGameCommand({ cmd: "toggle_auto_replant" });
              await refreshDrawer();
            }}
          >
            [补种:{drawer.auto_replant ? "开" : "关"}]
          </button>
          <button
            className="btn-plain"
            onClick={async () => {
              await sendGameCommand({ cmd: "activate_focus_overdrive" });
              await refreshDrawer();
            }}
          >
            [专注过载]
          </button>
          <button className="btn-plain" onClick={() => void cycleSkin()}>
            [切换皮肤]
          </button>
          <button className="btn-plain" onClick={() => void toggleBossKey()}>
            [老板键隐身]
          </button>
          <button className="btn-plain" onClick={() => void hideL2Drawer()}>
            [收起 Esc]
          </button>
        </div>
        <div className="l2-events">
          {drawer.recent_events.slice(0, 5).map((ev, idx) => (
            <div key={`${ev.ts_ms}-${idx}`} className="l2-event-line">
              · {ev.text}
            </div>
          ))}
        </div>
        <div className="l2-footer">
          铜钱: {drawer.hud.coin_display} · 沙漏: {drawer.offline_flux_secs}s · Esc收起
        </div>
      </div>
    );
  }

  return (
    <div className="l3-shell">
      <h2>Ops Telemetry Console (L3 · 127.0.0.1 Token Auth)</h2>
      <p>Local-First BI 伪装控制台（#/l1 浮条 · #/l2 抽屉 · #/l3 控制台）</p>
      <div className="l3-toolbar">
        <label>
          伪装皮肤：
          <select
            value={skin}
            onChange={(e) => {
              const val = e.target.value as SkinId;
              setSkin(val);
              void sendGameCommand({ cmd: "toggle_disguise_skin", skin_id: val });
            }}
          >
            <option value="ime">输入法浮条 (ime)</option>
            <option value="monitor">硬件监控条 (monitor)</option>
            <option value="ide">IDE 状态栏 (ide)</option>
          </select>
        </label>
        <label>
          专注采集模式：
          <select
            value={sensor}
            onChange={async (e) => {
              const next = e.target.value as FocusSensorMode;
              setSensor(next);
              await setSensorMode(next);
            }}
          >
            <option value="activity_poll">GetLastInputInfo 零钩子活跃度</option>
            <option value="pure_time">纯时间挂机（禁用输入检测）</option>
            <option value="pomodoro">番茄钟稳态充能</option>
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={captureExcluded}
            onChange={(e) => {
              const next = e.target.checked;
              setCaptureExcludedState(next);
              void setCaptureExcluded(next);
            }}
          />{" "}
          防截屏/投屏隐身
        </label>
        <button
          className="btn-plain"
          onClick={async () => {
            await sendGameCommand({ cmd: "harvest_all", node_group: "farming" });
            await refreshDrawer();
          }}
        >
          [一键收种]
        </button>
        <button
          className="btn-plain"
          onClick={async () => {
            await sendGameCommand({ cmd: "activate_focus_overdrive" });
            await refreshDrawer();
          }}
        >
          [专注过载]
        </button>
        <button
          className="btn-plain"
          onClick={async () => {
            await sendGameCommand({ cmd: "consume_offline_flux", secs: 300 });
            await refreshDrawer();
          }}
        >
          [消耗沙漏加速 5m]
        </button>
      </div>

      <div className="l3-toolbar">
        <button
          className="btn-plain"
          onClick={async () => {
            await saveNow();
            setSaveStatus("已触发异步原子存档");
          }}
        >
          [立即存档]
        </button>
        <button
          className="btn-plain"
          onClick={async () => {
            const code = await exportSaveCode();
            if (code) {
              setSaveCodeInput(code);
              setSaveStatus("已导出 Base64 校验存档码");
            }
          }}
        >
          [导出存档码]
        </button>
        <input
          type="text"
          value={saveCodeInput}
          onChange={(e) => setSaveCodeInput(e.target.value)}
          placeholder="粘贴 G1S1:... 存档码"
          style={{ flex: 1, minWidth: 220, padding: "4px 6px", fontSize: 11 }}
        />
        <button
          className="btn-plain"
          onClick={async () => {
            const restored = await importSaveCode(saveCodeInput);
            if (restored) {
              setHud(restored);
              await refreshDrawer();
              setSaveStatus("存档导入成功");
            } else {
              setSaveStatus("存档导入失败（校验不通过）");
            }
          }}
        >
          [导入存档码]
        </button>
        {saveStatus && <span>{saveStatus}</span>}
      </div>

      <table className="l3-table">
        <thead>
          <tr>
            <th>指标节点</th>
            <th>状态</th>
            <th>实时值</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td>农田生产管线</td>
            <td>{drawer.hud.season_label} / 自动补种:{drawer.auto_replant ? "开" : "关"}</td>
            <td>{drawer.hud.rate_display}</td>
          </tr>
          <tr>
            <td>专注能量槽（{sensor}）</td>
            <td>活跃充能</td>
            <td>{drawer.hud.focus_pct}%</td>
          </tr>
          <tr>
            <td>离线时间沙漏（Offline Flux）</td>
            <td>
              {drawer.last_offline_report
                ? `最近结算 ${Math.round(drawer.last_offline_report.elapsed_secs)}s`
                : "待离线积攒"}
            </td>
            <td>{drawer.offline_flux_secs}s</td>
          </tr>
          <tr>
            <td>铜钱储备</td>
            <td>待收({drawer.hud.pending_count})</td>
            <td>{drawer.hud.coin_display}</td>
          </tr>
        </tbody>
      </table>
      <div className="l3-toolbar">
        <button className="btn-plain" onClick={() => setL3Tab("farming")}>
          {l3Tab === "farming" ? "▶ 01 农田与节气" : "01 农田与节气"}
        </button>
        <button className="btn-plain" onClick={() => setL3Tab("fishing")}>
          {l3Tab === "fishing" ? "▶ 02 溪畔垂钓" : "02 溪畔垂钓"}
        </button>
        <button className="btn-plain" onClick={() => setL3Tab("progression")}>
          {l3Tab === "progression" ? "▶ 03 任务与科技精通" : "03 任务与科技精通"}
        </button>
      </div>
      {l3Tab === "farming" && farming && (
        <>
          <div className="l3-toolbar">
            <strong>
              01 农田网格 · {farming.season} / {farming.solar_term}（{farming.solar_effect}）
            </strong>
            <button
              className="btn-plain"
              onClick={async () => {
                await sendGameCommand({ cmd: "irrigate_all" });
                await refreshDrawer();
              }}
            >
              [一键灌溉]
            </button>
            {farming.can_unlock_more && (
              <button
                className="btn-plain"
                onClick={async () => {
                  await sendGameCommand({ cmd: "unlock_plot" });
                  await refreshDrawer();
                }}
              >
                [开垦新地块 ({farming.unlock_cost} 铜钱)]
              </button>
            )}
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>地块</th>
                <th>当前作物</th>
                <th>生长进度</th>
                <th>肥力 / 湿度</th>
                <th>轮作连击</th>
                <th>待收轮次</th>
              </tr>
            </thead>
            <tbody>
              {farming.plots.map((p) => (
                <tr key={p.plot_id}>
                  <td>#{p.plot_id}</td>
                  <td>
                    <select
                      value={p.crop_id}
                      onChange={async (e) => {
                        await sendGameCommand({
                          cmd: "plant_crop",
                          plot_id: p.plot_id,
                          crop_id: e.target.value,
                        });
                        await refreshDrawer();
                      }}
                    >
                      {farming.catalog.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.name} ({c.grow_secs}s)
                        </option>
                      ))}
                    </select>
                  </td>
                  <td>{p.progress_pct}%</td>
                  <td>
                    {p.fertility_pct}% / {p.moisture_pct}%
                  </td>
                  <td>x{p.rotation_streak}</td>
                  <td>{p.ready_count}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
      {l3Tab === "fishing" && fishing && (
        <>
          <div className="l3-toolbar">
            <strong>
              02 溪畔垂钓 · 进度 {fishing.cast_progress_pct}% · 总渔获 {fishing.total_catches} · 图鉴 {fishing.discovered_count}/{fishing.total_fish_count}
            </strong>
            <button
              className="btn-plain"
              onClick={async () => {
                await sendGameCommand({ cmd: "open_bottle" });
                await refreshDrawer();
              }}
            >
              [拆漂流瓶 ({fishing.bottle_count})]
            </button>
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>钓点</th>
                <th>抛竿周期</th>
                <th>解锁条件</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {fishing.spots.map((s) => (
                <tr key={s.id}>
                  <td>{s.name}</td>
                  <td>{s.cast_secs}s</td>
                  <td>{s.unlocked ? "已解锁" : `${s.unlock_cost} 铜钱`}</td>
                  <td>
                    <button
                      className="btn-plain"
                      disabled={s.active}
                      onClick={async () => {
                        await sendGameCommand({ cmd: "select_fishing_spot", spot_id: s.id });
                        await refreshDrawer();
                      }}
                    >
                      {s.active ? "垂钓中" : s.unlocked ? "切换" : "解锁并切换"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
      {l3Tab === "progression" && progression && (
        <>
          <div className="l3-toolbar">
            <strong>
              03 通用精通池 Lv.{progression.mastery_global_level}（全局加成 {progression.mastery_global_mult_pct}%）· 科技 {progression.unlocked_tech_count}/{progression.total_tech_count}
            </strong>
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>滚动迷你任务</th>
                <th>进度</th>
                <th>奖励</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {progression.tasks.map((t) => (
                <tr key={t.task_id}>
                  <td>{t.title}</td>
                  <td>
                    {t.progress}/{t.target}
                  </td>
                  <td>{t.reward_coins} 铜钱</td>
                  <td>
                    <button
                      className="btn-plain"
                      disabled={!t.claimable}
                      onClick={async () => {
                        await sendGameCommand({ cmd: "claim_task", task_id: t.task_id });
                        await refreshDrawer();
                      }}
                    >
                      {t.claimable ? "领取" : "进行中"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <table className="l3-table">
            <thead>
              <tr>
                <th>科技名称</th>
                <th>分支</th>
                <th>效果</th>
                <th>消耗</th>
                <th>状态</th>
              </tr>
            </thead>
            <tbody>
              {progression.techs.map((tech) => (
                <tr key={tech.id}>
                  <td>{tech.name}</td>
                  <td>{tech.branch}</td>
                  <td>{tech.desc}</td>
                  <td>{tech.cost}</td>
                  <td>
                    <button
                      className="btn-plain"
                      disabled={tech.unlocked}
                      onClick={async () => {
                        await sendGameCommand({ cmd: "unlock_tech", tech_id: tech.id });
                        await refreshDrawer();
                      }}
                    >
                      {tech.unlocked ? "已研发" : "研发"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
      <table className="l3-table">
        <thead>
          <tr>
            <th>最近事件日志（最新 5 条）</th>
          </tr>
        </thead>
        <tbody>
          {drawer.recent_events.slice(0, 5).map((ev, idx) => (
            <tr key={`${ev.ts_ms}-${idx}`}>
              <td>{ev.text}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
