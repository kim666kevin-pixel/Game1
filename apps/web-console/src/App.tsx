import { useEffect, useState } from "react";
import {
  fetchHudSummary,
  HudSummary,
  sendGameCommand,
  setCaptureExcluded,
  startL1DragAndSnap,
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

function getRoute(): "l1" | "l2" | "l3" {
  const hash = window.location.hash.replace(/^#\/?/, "");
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
  const [skin, setSkin] = useState<SkinId>("ime");
  const [opacityIdx, setOpacityIdx] = useState<number>(0);
  const [tickerTick, setTickerTick] = useState<number>(0);
  const [captureExcluded, setCaptureExcludedState] = useState<boolean>(true);

  useEffect(() => {
    const onHashChange = () => setRoute(getRoute());
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  useEffect(() => {
    const timer = window.setInterval(async () => {
      setTickerTick((t) => t + 1);
      const next = await fetchHudSummary();
      if (next) setHud(next);
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);

  const cycleSkin = async () => {
    const next = SKINS[(SKINS.indexOf(skin) + 1) % SKINS.length];
    setSkin(next);
    await sendGameCommand({ cmd: "toggle_disguise_skin", skin_id: next });
  };

  if (route === "l1") {
    const [left, right] = formatL1Text(hud, skin, tickerTick);
    return (
      <div
        className={`l1-bar l1-skin-${skin}`}
        style={{ opacity: OPACITIES[opacityIdx] }}
        title="左键拖拽吸附边缘 | 右键切换伪装皮肤 | Alt+点击调节透明度"
        onMouseDown={(e) => {
          if (e.button === 0 && !e.altKey) {
            void startL1DragAndSnap();
          }
        }}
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
        <div className="l2-actions">
          <button
            className="btn-plain"
            onClick={async () => {
              const res = await sendGameCommand({ cmd: "harvest_all", node_group: "farming" });
              if (res) setHud(res.hud);
            }}
          >
            [一键收种]
          </button>
          <button className="btn-plain">[补种队列]</button>
          <button className="btn-plain">[专注过载]</button>
          <button className="btn-plain">[溪畔垂钓]</button>
          <button className="btn-plain">[迷你任务]</button>
          <button className="btn-plain" onClick={() => void cycleSkin()}>
            [切换皮肤]
          </button>
        </div>
        <div>
          铜钱: {hud.coin_display} | 产率: {hud.rate_display} | 专注: {hud.focus_pct}%
        </div>
      </div>
    );
  }

  return (
    <div className="l3-shell">
      <h2>Ops Telemetry Console (v0.1 · V02 Stealth)</h2>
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
          透明度：{Math.round(OPACITIES[opacityIdx] * 100)}%{" "}
          <button
            className="btn-plain"
            onClick={() => setOpacityIdx((i) => (i + 1) % OPACITIES.length)}
          >
            切换透明度
          </button>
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
          防截屏/投屏隐身 (WDA_EXCLUDEFROMCAPTURE)
        </label>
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
            <td>{hud.season_label} / 运行中</td>
            <td>{hud.rate_display}</td>
          </tr>
          <tr>
            <td>专注能量槽（GetLastInputInfo）</td>
            <td>活跃充能</td>
            <td>{hud.focus_pct}%</td>
          </tr>
          <tr>
            <td>铜钱储备</td>
            <td>正常</td>
            <td>{hud.coin_display}</td>
          </tr>
        </tbody>
      </table>
    </div>
  );
}
