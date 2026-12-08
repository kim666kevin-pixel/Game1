import { useState } from "react";
import type {
  CityGridPanelDto,
  Era4BankPanelDto,
  Era4GuildsPanelDto,
  Era4MilitaryCouncilPanelDto,
  Era4NotablesPanelDto,
  Era4OverviewPanelDto,
  Era4PrestigePanelDto,
  Era4PrintLuxuryPanelDto,
  Era4ProgressionPanelDto,
  Era4ScriptingPanelDto,
  Era4SteamPanelDto,
  Era4TradePanelDto,
  HeirloomChroniclePanelDto,
} from "./tauriBridge";
import { HelpTip } from "./components/hmi/HelpTip";
import { InPlaceWorkforceBar } from "./components/hmi/InPlaceWorkforceBar";
import { MicroGuideStrip } from "./components/hmi/MicroGuideStrip";
import { ConfirmButton } from "./components/hmi/ConfirmButton";
import { CompendiumShell } from "./components/hmi/CompendiumShell";
import { UnifiedTechFilterBar } from "./components/hmi/UnifiedTechFilterBar";

export type Era4TabId =
  | "city_grid"
  | "steam_factories"
  | "print_luxury"
  | "scripting"
  | "trade_warehouse"
  | "bank_bonds"
  | "guilds_notables"
  | "army_council"
  | "legacy_prestige"
  | "e4_tech"
  | "e4_compendium";

interface Era4ConsoleProps {
  activeTab: Era4TabId;
  overview: Era4OverviewPanelDto | null;
  grid: CityGridPanelDto | null;
  steam: Era4SteamPanelDto | null;
  trade: Era4TradePanelDto | null;
  bank: Era4BankPanelDto | null;
  prestige: Era4PrestigePanelDto | null;
  scripting: Era4ScriptingPanelDto | null;
  guilds: Era4GuildsPanelDto | null;
  notables: Era4NotablesPanelDto | null;
  printLuxury: Era4PrintLuxuryPanelDto | null;
  militaryCouncil: Era4MilitaryCouncilPanelDto | null;
  progression: Era4ProgressionPanelDto | null;
  heirloomPanel: HeirloomChroniclePanelDto | null;
  onRefreshHeirloom: () => void;
  onCommand: (cmd: Record<string, unknown>, floatText?: string, evt?: React.MouseEvent) => Promise<unknown> | void;
}

export function Era4Console({
  activeTab,
  overview,
  grid,
  steam,
  trade,
  bank,
  prestige,
  scripting,
  guilds,
  notables,
  printLuxury,
  militaryCouncil,
  progression,
  heirloomPanel,
  onRefreshHeirloom,
  onCommand,
}: Era4ConsoleProps) {
  const [selectedBuildingId, setSelectedBuildingId] = useState("commerce_plaza");
  const [selectedCell, setSelectedCell] = useState<[number, number]>([0, 0]);
  const [caravanOrigin, setCaravanOrigin] = useState("salt_lake");
  const [caravanTarget, setCaravanTarget] = useState("anvil_fort");
  const [caravanInsured, setCaravanInsured] = useState(true);
  const [bankAmount, setBankAmount] = useState("50000");
  const [scriptSlot, setScriptSlot] = useState(0);
  const [scriptName, setScriptName] = useState("自动清仓");
  const [scriptCondA, setScriptCondA] = useState("cond_04");
  const [scriptThA, setScriptThA] = useState("10");
  const [scriptOp, setScriptOp] = useState<string>("AND");
  const [scriptCondB, setScriptCondB] = useState<string>("cond_16");
  const [scriptThB, setScriptThB] = useState("1000");
  const [scriptAction, setScriptAction] = useState("act_01");
  const [scriptCodeInput, setScriptCodeInput] = useState("");
  const [selectedTerrain, setSelectedTerrain] = useState("canal_city");
  const [selectedFormationUnit, setSelectedFormationUnit] = useState("heavy_shield");
  const [techBranch, setTechBranch] = useState("all");
  const [techHideUnlocked, setTechHideUnlocked] = useState(false);
  const [compSubView, setCompSubView] = useState<"compendium" | "heirloom">("compendium");
  const [showAllLaws, setShowAllLaws] = useState(false);
  const [showAllTechs, setShowAllTechs] = useState(false);

  const renderWorkforce = (nodeId: string, label: string) => {
    return (
      <InPlaceWorkforceBar
        nodeId={nodeId}
        label={label}
        era="era4"
        workforce={overview?.workforce}
        onCommand={onCommand}
      />
    );
  };

  if (activeTab === "city_grid") {
    const sz = grid?.size ?? 8;
    const tileMap = new Map<string, (typeof grid extends null ? never : NonNullable<typeof grid>["tiles"][number])>();
    for (const t of grid?.tiles ?? []) {
      tileMap.set(`${t.x},${t.y}`, t);
    }
    const selTile = tileMap.get(`${selectedCell[0]},${selectedCell[1]}`);

    return (
      <div className="stack-col">
        <MicroGuideStrip
          guideKey="e4_city_grid"
          steps={[
            { label: "1. 选中空地建造商业/工业建筑", done: (grid?.built_count ?? 0) >= 2 },
            { label: "2. 放置公园隔离煤烟", done: (grid?.evaluation.net_pollution ?? 0) <= 0 && (grid?.built_count ?? 0) >= 3 },
            { label: "3. 扩建 9×9 / 10×10 网格", done: (grid?.size ?? 8) >= 9 },
          ]}
        />
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              城区 {sz}×{sz} 空间网格与地价协同
              <HelpTip text="商业区邻钟楼/银行触发黄金地段地价翻倍；炼焦炉邻住宅触发煤烟减士气，需用中心公园/林荫带隔离。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">已建 {grid?.built_count ?? 0}/{grid?.max_tiles ?? 64}</span>
              <span className="pill">市民上限 {overview?.workforce.total_capacity ?? 500}</span>
              <span className="pill">净污染 {grid?.evaluation.net_pollution ?? 0}</span>
              <span className="pill">税率 {grid?.evaluation.total_tax_per_sec.toFixed(1) ?? "0"}/s</span>
              {grid?.next_expand_size && (
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "expand_era4_grid" }, `扩建 ${grid.next_expand_size}×${grid.next_expand_size}`, e)}
                >
                  扩建至 {grid.next_expand_size}×{grid.next_expand_size}
                </button>
              )}
            </div>
          </div>
          {grid?.next_expand_hint && <div className="muted-line">{grid.next_expand_hint}</div>}

          <div className="row-wrap" style={{ marginTop: 8, marginBottom: 8 }}>
            <label className="muted-line">建造蓝图：</label>
            <select
              value={selectedBuildingId}
              onChange={(e) => setSelectedBuildingId(e.target.value)}
            >
              {(grid?.available_buildings ?? []).map((b) => (
                <option key={b.id} value={b.id} disabled={!b.unlocked_at_current_size}>
                  {b.name} [{b.zone}] · {b.cost_guild_gold}金币{b.unlocked_at_current_size ? "" : "（需扩建）"}
                </option>
              ))}
            </select>
            <span className="pill">选中格：({selectedCell[0]}, {selectedCell[1]})</span>
            {selTile ? (
              <>
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "upgrade_era4_building", x: selectedCell[0], y: selectedCell[1] }, "升级", e)}
                >
                  就地升级 {selTile.name} Lv.{selTile.level}
                </button>
                <ConfirmButton
                  className="btn-ghost"
                  confirmText="再次点击拆除？"
                  onConfirm={(e) => onCommand({ cmd: "demolish_era4_building", x: selectedCell[0], y: selectedCell[1] }, "拆除", e)}
                >
                  拆除返还
                </ConfirmButton>
              </>
            ) : (
              <span className="muted-line">点击下方空地可直接就地建造所选蓝图</span>
            )}
          </div>

          <div
            style={{
              display: "grid",
              gridTemplateColumns: `repeat(${sz}, minmax(0, 1fr))`,
              gap: 4,
              marginTop: 8,
            }}
          >
            {Array.from({ length: sz * sz }).map((_, i) => {
              const x = i % sz;
              const y = Math.floor(i / sz);
              const t = tileMap.get(`${x},${y}`);
              const isSel = selectedCell[0] === x && selectedCell[1] === y;
              return (
                <button
                  key={`${x}-${y}`}
                  type="button"
                  onClick={(e) => {
                    setSelectedCell([x, y]);
                    if (!t) {
                      void onCommand(
                        { cmd: "place_era4_building", x, y, building_id: selectedBuildingId },
                        "建造",
                        e,
                      );
                    }
                  }}
                  className={isSel ? "btn-primary" : "btn-ghost"}
                  style={{
                    padding: "4px 2px",
                    fontSize: 11,
                    minHeight: 40,
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "center",
                    justifyContent: "center",
                    border: t?.morale_penalty_pct ? "1px solid var(--rose-600)" : undefined,
                  }}
                  title={
                    t
                      ? `${t.name} Lv.${t.level} | 地价×${t.land_value_mult.toFixed(2)} | 点击选中升级/拆除`
                      : `空地 (${x},${y}) · 点击立即建造所选蓝图`
                  }
                >
                  <span>{t ? t.name.slice(0, 4) : `${x},${y}`}</span>
                  {t && (
                    <span style={{ fontSize: 10, opacity: 0.85 }}>
                      ×{t.land_value_mult.toFixed(1)}{t.park_isolated ? " 🌳" : ""}
                    </span>
                  )}
                </button>
              );
            })}
          </div>

          <div className="row-wrap" style={{ marginTop: 10 }}>
            {[0, 1, 2].map((slot) => (
              <div key={slot} className="row-wrap">
                <button
                  className="btn-ghost"
                  onClick={(e) => onCommand({ cmd: "save_era4_grid_preset", slot, name: `城区方案${slot + 1}` }, undefined, e)}
                >
                  存方案{slot + 1}
                </button>
                <button
                  className="btn-ghost"
                  onClick={(e) => onCommand({ cmd: "apply_era4_grid_preset", slot }, undefined, e)}
                >
                  套用{slot + 1}
                </button>
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (activeTab === "steam_factories") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              煤炭深井与 18 座蒸汽工厂
              <HelpTip text="蒸汽动力不受季节影响。建成【蒸汽化肥厂】后，时代 1 农田基础产率永久 ×10！配备泄压阀与冷却塔后可开启 140%–160% 高压超频。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">煤炭 {Math.floor(steam?.coal_stock ?? 0)}</span>
              <span className="pill">蒸汽 {steam?.steam_bar_supply ?? 60}/{steam?.steam_bar_demand ?? 0} Bar</span>
              <span className="pill">农田反哺 ×{steam?.era1_farm_feedback_mult ?? 1}</span>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "collect_era4_steam_outputs" }, "收取工厂", e)}
              >
                一键收取全部成品
              </button>
            </div>
          </div>
          {renderWorkforce("steam_worker", "蒸汽厂产业工人")}
          <div className="row-wrap" style={{ marginTop: 8 }}>
            {(steam?.boiler_tiers ?? []).map((b) => (
              <button
                key={b.id}
                className={b.active ? "btn-primary" : "btn-ghost"}
                disabled={!b.unlocked}
                onClick={(e) => onCommand({ cmd: "set_era4_boiler_tier", tier_id: b.id }, b.name, e)}
              >
                {b.name} (×{b.speed_mult})
              </button>
            ))}
            {!steam?.auto_relief_valve && (
              <button className="btn-ghost" onClick={(e) => onCommand({ cmd: "build_era4_steam_safety", kind: "relief_valve" }, undefined, e)}>
                建自动泄压阀 (35k)
              </button>
            )}
            {!steam?.cooling_tower && (
              <button className="btn-ghost" onClick={(e) => onCommand({ cmd: "build_era4_steam_safety", kind: "cooling_tower" }, undefined, e)}>
                建冷却塔 (55k)
              </button>
            )}
          </div>
        </div>

        <div className="grid-cards">
          {(steam?.factories ?? []).map((f) => (
            <div key={f.id} className="panel-card">
              <div className="panel-head">
                <strong>{f.name}</strong>
                <span className="badge">{f.built ? `${f.queues}/${f.max_queues}队列` : "未建"}</span>
              </div>
              <div className="muted-line">
                耗汽 {f.steam_bar_demand} Bar · 耗时 {f.cycle_secs}s · 估值 {f.base_value}
              </div>
              <div className="row-wrap" style={{ marginTop: 6 }}>
                {!f.built ? (
                  <button
                    className="btn-primary"
                    onClick={(e) => onCommand({ cmd: "build_era4_steam_factory", factory_id: f.id }, "建成", e)}
                  >
                    建造 ({f.build_cost_guild_gold} 金币)
                  </button>
                ) : (
                  <>
                    <span className="pill">待收 {f.pending_output}</span>
                    {f.next_queue_cost != null && (
                      <button
                        className="btn-ghost"
                        onClick={(e) => onCommand({ cmd: "upgrade_era4_steam_factory_queues", factory_id: f.id }, "扩队列", e)}
                      >
                        +1队列 ({Math.round(f.next_queue_cost)})
                      </button>
                    )}
                  </>
                )}
              </div>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (activeTab === "trade_warehouse") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              商埠总仓与八大城邦贸易
              <HelpTip text="总仓一页统管蒸汽件、奢品与特产；饱和度 ≤60% 自动标红跳过抛售。勾选自动锁留可为行会委托保留至少 5 件原料。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">行情刷新 {trade?.quote_refresh_remaining_secs ?? 900}s</span>
              <span className="pill">已开城邦 {trade?.active_city_routes ?? 2}/8</span>
              <span className="pill">套利 {trade?.total_arbitrage_trips ?? 0} 趟</span>
              <button
                className="btn-ghost"
                onClick={(e) =>
                  onCommand({ cmd: "set_era4_warehouse_auto_lock", enabled: !(trade?.auto_lock_orders ?? true) }, undefined, e)
                }
              >
                {trade?.auto_lock_orders ? "🔒 自动锁留:开" : "🔓 自动锁留:关"}
              </button>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "sell_all_era4_overflow" }, "抛售溢出品", e)}
              >
                一键卖非滞销溢出品 (+{Math.round(trade?.overflow_sell_preview_gold ?? 0)})
              </button>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "collect_era4_caravan_profits" }, "收商队", e)}
              >
                收商队利润 (+{Math.round(trade?.pending_caravan_gold ?? 0)})
              </button>
            </div>
          </div>
          {renderWorkforce("caravan_crew", "商队车夫与护卫")}
        </div>

        <div className="panel-card">
          <h4>商埠总仓库存</h4>
          <div className="grid-cards">
            {(trade?.warehouse_items ?? []).length === 0 ? (
              <div className="muted-line">总仓暂无成品，请先建造并收取蒸汽工厂或精密工坊产出。</div>
            ) : (
              (trade?.warehouse_items ?? []).map((item) => (
                <div key={item.item_id} className="panel-card">
                  <div className="panel-head">
                    <strong>{item.name}</strong>
                    <span className="badge">{item.quantity} 件</span>
                  </div>
                  <div className="muted-line">
                    {item.category} · 饱和度 {item.saturation_pct}% {item.sluggish ? "⚠️滞销" : ""} · 可售 {item.sellable_qty}
                  </div>
                </div>
              ))
            )}
          </div>
        </div>

        <div className="panel-card">
          <h4>八大周边城邦行情（15 分钟动态波动）</h4>
          <div className="grid-cards">
            {(trade?.cities ?? []).map((c) => (
              <div key={c.id} className="panel-card">
                <div className="panel-head">
                  <strong>{c.name}</strong>
                  <span className="badge">行情 {c.price_index_pct}% · 好感 {c.affinity}</span>
                </div>
                <div className="muted-line">出口：{c.exports.join(" / ")}</div>
                <div className="muted-line">收购：{c.imports.join(" / ")}</div>
                {!c.unlocked && (
                  <button
                    className="btn-primary"
                    style={{ marginTop: 6 }}
                    onClick={(e) => onCommand({ cmd: "unlock_era4_city_state", city_id: c.id }, "开通商路", e)}
                  >
                    开通商路 ({c.unlock_cost} 金币)
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>

        <div className="panel-card">
          <div className="panel-head">
            <h4>16 支城邦商队调度</h4>
            <div className="row-wrap">
              <select value={caravanOrigin} onChange={(e) => setCaravanOrigin(e.target.value)}>
                {(trade?.cities ?? []).filter((c) => c.unlocked).map((c) => (
                  <option key={c.id} value={c.id}>始发:{c.name}</option>
                ))}
              </select>
              <select value={caravanTarget} onChange={(e) => setCaravanTarget(e.target.value)}>
                {(trade?.cities ?? []).filter((c) => c.unlocked).map((c) => (
                  <option key={c.id} value={c.id}>目标:{c.name}</option>
                ))}
              </select>
              <label className="muted-line">
                <input type="checkbox" checked={caravanInsured} onChange={(e) => setCaravanInsured(e.target.checked)} /> 商业保险
              </label>
            </div>
          </div>
          <div className="grid-cards">
            {(trade?.caravans ?? []).map((cv) => (
              <div key={cv.id} className="panel-card">
                <div className="panel-head">
                  <strong>{cv.name}</strong>
                  <span className="badge">载重 {cv.capacity} · ×{cv.speed_mult}</span>
                </div>
                {!cv.owned ? (
                  <button
                    className="btn-primary"
                    onClick={(e) => onCommand({ cmd: "buy_era4_caravan", caravan_id: cv.id }, "购置", e)}
                  >
                    购置 ({cv.cost_guild_gold} 金币)
                  </button>
                ) : (
                  <div className="row-wrap">
                    <span className="pill">{cv.active ? `航行中 ${cv.progress_pct.toFixed(0)}%` : "待命"}</span>
                    <button
                      className="btn-ghost"
                      onClick={(e) =>
                        onCommand(
                          {
                            cmd: "assign_era4_caravan_route",
                            caravan_id: cv.id,
                            origin_city_id: caravanOrigin,
                            target_city_id: caravanTarget,
                            insured: caravanInsured,
                          },
                          "派发",
                          e,
                        )
                      }
                    >
                      派发当前航线
                    </button>
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (activeTab === "bank_bonds") {
    const amt = Number(bankAmount) || 50000;
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              商会银行、复利金库与城邦债券
              <HelpTip text="活期与 12h/24h/48h 定期复利金库离线同步计息。本金返还不计入解锁门槛，仅真实利息与债券分红计入。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">活期本金 {Math.round(bank?.demand_balance ?? 0)}</span>
              <span className="pill">待领利息 {Math.round(bank?.demand_accrued_interest ?? 0)}</span>
              <span className="pill">定存结算 {bank?.term_settlements_count ?? 0} 次</span>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "era4_bank_claim_matured" }, "领复利", e)}
              >
                一键领取到期定存与债券分红
              </button>
            </div>
          </div>

          <div className="row-wrap" style={{ marginTop: 8 }}>
            <input
              type="number"
              value={bankAmount}
              onChange={(e) => setBankAmount(e.target.value)}
              style={{ width: 120 }}
            />
            <button className="btn-ghost" onClick={(e) => onCommand({ cmd: "era4_bank_deposit_demand", amount: amt }, undefined, e)}>
              存活期
            </button>
            <button className="btn-ghost" onClick={(e) => onCommand({ cmd: "era4_bank_withdraw_demand", amount: amt }, undefined, e)}>
              取活期
            </button>
            <button className="btn-primary" onClick={(e) => onCommand({ cmd: "era4_bank_open_term_deposit", tier_id: "term_12h", amount: amt }, "12h定期", e)}>
              存 12h 定期 (2.2x)
            </button>
            <button className="btn-primary" onClick={(e) => onCommand({ cmd: "era4_bank_open_term_deposit", tier_id: "term_24h", amount: amt }, "24h定期", e)}>
              存 24h 定期 (3.8x)
            </button>
            <button
              className="btn-primary"
              disabled={!bank?.unlocked_48h_and_leverage}
              onClick={(e) => onCommand({ cmd: "era4_bank_open_term_deposit", tier_id: "term_48h", amount: amt }, "48h定期", e)}
            >
              存 48h 定期 (6.5x)
            </button>
          </div>

          <div className="row-wrap" style={{ marginTop: 8 }}>
            {bank?.active_loan ? (
              <button className="btn-primary" onClick={(e) => onCommand({ cmd: "era4_bank_repay_loan" }, "还贷", e)}>
                偿还信用贷款 (余 {Math.round(bank.active_loan.remaining)})
              </button>
            ) : (
              <button
                className="btn-ghost"
                disabled={!bank?.unlocked_48h_and_leverage}
                onClick={(e) => onCommand({ cmd: "era4_bank_take_loan" }, "借贷", e)}
              >
                借入 3× 时薪低息杠杆 (上限 {Math.round(bank?.max_loan_limit ?? 50000)})
              </button>
            )}
          </div>
        </div>

        <div className="grid-cards">
          {(bank?.bonds ?? []).map((b) => (
            <div key={b.city_id} className="panel-card">
              <div className="panel-head">
                <strong>{b.city_name}基建债券</strong>
                <span className="badge">{b.units} 份</span>
              </div>
              <div className="muted-line">待领分红：{Math.round(b.pending_dividend)} 金币</div>
              <button
                className="btn-primary"
                style={{ marginTop: 6 }}
                onClick={(e) => onCommand({ cmd: "era4_bank_buy_city_bond", city_id: b.city_id, units: 1 }, "+1债券", e)}
              >
                认购 1 份 ({b.unit_cost} 金币)
              </button>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (activeTab === "legacy_prestige") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              一层转生：薪火传承与迁都拓荒
              <HelpTip text="重置时代 1–4 建筑网格、人口与基础流通金币；100% 永久保留基因库、血统谱、精通池、全图鉴、36 圣物、24 名士、全部脚本、48 蓝图树与传家宝编年史！" />
            </h3>
            <div className="row-wrap">
              <span className="pill">已转生 {prestige?.reincarnation_count ?? 0} 次</span>
              <span className="pill">可用蓝图点 {Math.round(prestige?.current_legacy_points ?? 0)}</span>
              <span className="pill">本次可结算 +{Math.round(prestige?.preview_legacy_points ?? 0)} 点</span>
              <span className="pill">地形徽章 {prestige?.completed_badges_count ?? 0}/6</span>
            </div>
          </div>

          <div className="grid-cards" style={{ marginTop: 8 }}>
            {(prestige?.terrains ?? []).map((t) => (
              <div key={t.id} className="panel-card">
                <div className="panel-head">
                  <strong>{t.name}</strong>
                  <span className="badge">{t.badge_earned ? "🏅已获徽章" : "未开荒"}</span>
                </div>
                <div className="muted-line">{t.bonus_summary}</div>
                <button
                  className={selectedTerrain === t.id ? "btn-primary" : "btn-ghost"}
                  style={{ marginTop: 6 }}
                  onClick={() => setSelectedTerrain(t.id)}
                >
                  {selectedTerrain === t.id ? "已选为迁都目标" : "选择此地形"}
                </button>
              </div>
            ))}
          </div>

          <div className="row-wrap" style={{ marginTop: 10 }}>
            <ConfirmButton
              className="btn-primary"
              disabled={!prestige?.can_reincarnate}
              confirmText="再次点击确认转生？"
              title={!prestige?.can_reincarnate ? "未满足薪火传承条件（需建造总督府或达到指定条件）" : undefined}
              onConfirm={(e) => onCommand({ cmd: "execute_era4_reincarnation", terrain_id: selectedTerrain }, "薪火传承", e)}
            >
              确认执行【薪火传承 · 迁都拓荒】(+{Math.round(prestige?.preview_legacy_points ?? 0)} 蓝图点)
            </ConfirmButton>
          </div>
        </div>

        <div className="panel-card">
          <h4>48 节点永久传承蓝图树 ({prestige?.unlocked_blueprints_count ?? 0}/48)</h4>
          <div className="grid-cards">
            {(prestige?.blueprints ?? []).map((bp) => (
              <div key={bp.id} className="panel-card">
                <div className="panel-head">
                  <strong>{bp.name}</strong>
                  <span className="badge">{bp.school} T{bp.tier}</span>
                </div>
                <div className="muted-line">{bp.effect_key} +{bp.effect_value}</div>
                {bp.unlocked ? (
                  <span className="pill">已点亮</span>
                ) : (
                  <button
                    className="btn-primary"
                    disabled={!bp.can_unlock}
                    onClick={(e) => onCommand({ cmd: "unlock_era4_blueprint_node", node_id: bp.id }, "点亮", e)}
                  >
                    点亮 ({bp.cost_legacy_points} 点)
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (activeTab === "scripting") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              IF-THEN 极客脚本中心
              <HelpTip text="每 1 秒轮询判定一次并执行冷却节流防死循环；所有脚本在转生后永久保留，支持纯文本脚本码导入导出。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">槽位 {scripting?.unlocked_slots ?? 4}/{scripting?.max_slots ?? 4}</span>
              <span className="pill">累计触发 {scripting?.total_triggers ?? 0} 次</span>
              <button
                className={scripting?.master_enabled ? "btn-primary" : "btn-ghost"}
                onClick={(e) => onCommand({ cmd: "toggle_era4_scripting_master", enabled: !(scripting?.master_enabled ?? true) }, undefined, e)}
              >
                {scripting?.master_enabled ? "脚本总开关：运行中" : "脚本总开关：已暂停"}
              </button>
              {scripting?.next_slot_cost != null && (
                <button
                  className="btn-ghost"
                  onClick={(e) => onCommand({ cmd: "expand_era4_script_slot" }, "+1槽位", e)}
                >
                  扩建槽位 ({scripting.next_slot_cost} 金币)
                </button>
              )}
            </div>
          </div>

          <div className="row-wrap" style={{ marginTop: 8 }}>
            <select value={scriptSlot} onChange={(e) => setScriptSlot(Number(e.target.value))}>
              {Array.from({ length: scripting?.max_slots ?? 4 }).map((_, i) => (
                <option key={i} value={i}>槽位 #{i + 1}</option>
              ))}
            </select>
            <input value={scriptName} onChange={(e) => setScriptName(e.target.value)} placeholder="规则名称" />
            <select value={scriptCondA} onChange={(e) => setScriptCondA(e.target.value)}>
              {(scripting?.conditions ?? []).map((c) => (
                <option key={c.id} value={c.id}>IF {c.name}</option>
              ))}
            </select>
            <input value={scriptThA} onChange={(e) => setScriptThA(e.target.value)} style={{ width: 70 }} />
            <select value={scriptOp} onChange={(e) => setScriptOp(e.target.value)}>
              <option value="">单条件</option>
              <option value="AND">AND</option>
              <option value="OR">OR</option>
            </select>
            {scriptOp && (
              <>
                <select value={scriptCondB} onChange={(e) => setScriptCondB(e.target.value)}>
                  {(scripting?.conditions ?? []).map((c) => (
                    <option key={c.id} value={c.id}>{c.name}</option>
                  ))}
                </select>
                <input value={scriptThB} onChange={(e) => setScriptThB(e.target.value)} style={{ width: 70 }} />
              </>
            )}
            <select value={scriptAction} onChange={(e) => setScriptAction(e.target.value)}>
              {(scripting?.actions ?? []).map((a) => (
                <option key={a.id} value={a.id}>THEN {a.name}</option>
              ))}
            </select>
            <button
              className="btn-primary"
              onClick={(e) =>
                onCommand(
                  {
                    cmd: "set_era4_script_rule",
                    slot_idx: scriptSlot,
                    name: scriptName,
                    enabled: true,
                    cond_a_id: scriptCondA,
                    cond_a_threshold: Number(scriptThA) || 0,
                    logic_op: scriptOp || null,
                    cond_b_id: scriptOp ? scriptCondB : null,
                    cond_b_threshold: Number(scriptThB) || 0,
                    action_id: scriptAction,
                  },
                  "保存脚本",
                  e,
                )
              }
            >
              保存并启用规则
            </button>
          </div>

          <div className="row-wrap" style={{ marginTop: 8 }}>
            <input
              value={scriptCodeInput}
              onChange={(e) => setScriptCodeInput(e.target.value)}
              placeholder={scripting?.exported_code || "粘贴 G1E4S:... 脚本码导入"}
              style={{ flex: 1, minWidth: 260 }}
            />
            <button
              className="btn-ghost"
              onClick={() => setScriptCodeInput(scripting?.exported_code ?? "")}
            >
              复制当前脚本码到输入框
            </button>
            <button
              className="btn-primary"
              onClick={(e) => onCommand({ cmd: "import_era4_script_code", code: scriptCodeInput }, "导入脚本", e)}
            >
              导入脚本码
            </button>
          </div>
        </div>

        <div className="grid-cards">
          {(scripting?.slots ?? []).map((s) => (
            <div key={s.slot_idx} className="panel-card">
              <div className="panel-head">
                <strong>#{s.slot_idx + 1} {s.name}</strong>
                <span className="badge">已触发 {s.trigger_count} 次</span>
              </div>
              <div className="muted-line">
                IF {s.cond_a_id}({s.cond_a_threshold}) {s.logic_op ? `${s.logic_op} ${s.cond_b_id}(${s.cond_b_threshold})` : ""} → {s.action_id}
              </div>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (activeTab === "guilds_notables") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              六大行业行会与 24 位历史名士
              <HelpTip text="交付行会委托晋升声望可兑换 36 张跨时代大师秘方；24 位名士不占市民名额（workforce_cost: 0），凑齐同组驻扎触发 16 种羁绊。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">行会均级 {guilds?.average_guild_level.toFixed(1) ?? "1.0"}</span>
              <span className="pill">名士 {notables?.hired_count ?? 0}/24</span>
              <span className="pill">羁绊 {notables?.active_synergies_count ?? 0}/16 (×{notables?.output_multiplier.toFixed(2) ?? "1.00"})</span>
              <button className="btn-ghost" onClick={(e) => onCommand({ cmd: "refresh_era4_guild_orders" }, "刷新委托", e)}>
                刷新行会委托
              </button>
            </div>
          </div>

          <div className="grid-cards" style={{ marginTop: 8 }}>
            {(guilds?.active_orders ?? []).map((ord) => (
              <div key={ord.order_id} className="panel-card">
                <div className="panel-head">
                  <strong>{ord.title}</strong>
                  <span className="badge">{ord.completed ? "已完成" : `需 ${ord.required_qty} ${ord.item_id}`}</span>
                </div>
                <div className="muted-line">奖励：{Math.round(ord.reward_guild_gold)} 金币 · +{ord.reward_rep} 声望</div>
                {!ord.completed && (
                  <button
                    className="btn-primary"
                    style={{ marginTop: 6 }}
                    onClick={(e) => onCommand({ cmd: "fulfill_era4_guild_order", order_id: ord.order_id }, "交付", e)}
                  >
                    交付委托
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>

        <div className="panel-card">
          <h4>24 位历史名士（workforce_cost: 0）</h4>
          <div className="grid-cards">
            {(notables?.notables ?? []).map((n) => (
              <div key={n.id} className="panel-card">
                <div className="panel-head">
                  <strong>{n.name}</strong>
                  <span className="badge">{n.hired ? `Lv.${n.level} · 天赋${n.talents_unlocked}/3` : "未礼聘"}</span>
                </div>
                <div className="muted-line">羁绊组：{n.synergy_group} · 加成 +{Math.round(n.base_bonus * 100)}%</div>
                <div className="row-wrap" style={{ marginTop: 6 }}>
                  {!n.hired ? (
                    <button className="btn-primary" onClick={(e) => onCommand({ cmd: "hire_era4_notable", notable_id: n.id }, "礼聘", e)}>
                      礼聘 ({n.hire_cost_guild_gold})
                    </button>
                  ) : (
                    <>
                      <button
                        className={n.stationed ? "btn-primary" : "btn-ghost"}
                        onClick={(e) => onCommand({ cmd: "station_era4_notable", notable_id: n.id, stationed: !n.stationed }, undefined, e)}
                      >
                        {n.stationed ? "驻扎中" : "上岗驻扎"}
                      </button>
                      <button
                        className="btn-ghost"
                        onClick={(e) => onCommand({ cmd: "era4_focus_notable_epiphany", notable_id: n.id }, "顿悟", e)}
                      >
                        超频顿悟 (25能量)
                      </button>
                    </>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (activeTab === "print_luxury") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              活字印刷、报社舆论与 60+ 精密奢品
              <HelpTip text="切换报社头版舆论完全免费。向市民供应 4 级奢侈品并配合市政达标，可将全城士气上限突破至 300%！" />
            </h3>
            <div className="row-wrap">
              <span className="pill">文化 {Math.round(overview?.culture_points ?? 0)}</span>
              <span className="pill">已出版 {printLuxury?.published_count ?? 0}/24</span>
              <span className="pill">士气 {printLuxury?.effective_morale_pct.toFixed(0) ?? 120}% / 上限 {printLuxury?.morale_cap_pct.toFixed(0) ?? 200}%</span>
              <button className="btn-primary" onClick={(e) => onCommand({ cmd: "collect_era4_luxury_outputs" }, "收奢品", e)}>
                收取精密奢品
              </button>
              <button className="btn-primary" onClick={(e) => onCommand({ cmd: "supply_era4_tier4_luxury" }, "供奢品", e)}>
                供应 4 级奢品破界士气
              </button>
            </div>
          </div>
          {renderWorkforce("printer", "印刷工与文员")}
          {renderWorkforce("precision_artisan", "精密奢品技师")}

          <div className="row-wrap" style={{ marginTop: 8 }}>
            {(printLuxury?.opinions ?? []).map((op) => (
              <button
                key={op.id}
                className={op.active ? "btn-primary" : "btn-ghost"}
                onClick={(e) => onCommand({ cmd: "set_era4_public_opinion", opinion_id: op.id }, op.name, e)}
              >
                {op.name} ({op.effect_key} +{op.effect_value})
              </button>
            ))}
          </div>
        </div>

        <div className="grid-cards">
          {(printLuxury?.publications ?? []).map((p) => (
            <div key={p.id} className="panel-card">
              <div className="panel-head">
                <strong>《{p.name}》</strong>
                <span className="badge">{p.published ? "已出版" : `${p.culture_cost} 文化`}</span>
              </div>
              {!p.published && (
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "publish_era4_edition", pub_id: p.id }, "出版", e)}
                >
                  出版发行
                </button>
              )}
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (activeTab === "army_council") {
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              正规军团 60 关远征、市政工程与城镇议会
              <HelpTip text="3×3 九宫格同排适性 +25%，三排齐备 +30%；战败无损回总医院瞬回。污染归零且卫生治安均达 100% 激活【模范生态商埠】+60%！" />
            </h3>
            <div className="row-wrap">
              <span className="pill">军力 {Math.round(militaryCouncil?.army_power ?? 0)} vs {Math.round(militaryCouncil?.target_enemy_power ?? 0)}</span>
              <span className="pill">远征 {militaryCouncil?.max_stage_cleared ?? 0}/60 关</span>
              <span className="pill">{militaryCouncil?.model_eco_port_active ? "🌿模范生态商埠 +60%" : `污染${militaryCouncil?.net_pollution ?? 0} 卫${militaryCouncil?.hygiene_pct ?? 20}% 治${militaryCouncil?.order_pct ?? 20}%`}</span>
              <button
                className={militaryCouncil?.auto_expedition ? "btn-primary" : "btn-ghost"}
                onClick={(e) => onCommand({ cmd: "toggle_era4_auto_expedition", enabled: !(militaryCouncil?.auto_expedition ?? false) }, undefined, e)}
              >
                {militaryCouncil?.auto_expedition ? "远征推进中" : "开启自动远征"}
              </button>
              <button className="btn-primary" onClick={(e) => onCommand({ cmd: "claim_era4_battle_loot" }, "领战利", e)}>
                领战利品 (+{Math.round(militaryCouncil?.pending_loot_gold ?? 0)})
              </button>
            </div>
          </div>
          {renderWorkforce("soldier", "正规军团士兵")}
          {renderWorkforce("municipal_worker", "市政公共工人")}

          <div className="row-wrap" style={{ marginTop: 8 }}>
            <select value={selectedFormationUnit} onChange={(e) => setSelectedFormationUnit(e.target.value)}>
              {(militaryCouncil?.army_units ?? []).map((u) => (
                <option key={u.id} value={u.id}>
                  {u.name} [{u.row_pref}] (已募 {u.recruited_count})
                </option>
              ))}
            </select>
            <button
              className="btn-primary"
              onClick={(e) => onCommand({ cmd: "recruit_era4_army_unit", unit_id: selectedFormationUnit }, "招募", e)}
            >
              招募兵种
            </button>
          </div>

          <div style={{ display: "grid", gridTemplateColumns: "repeat(3, minmax(0, 1fr))", gap: 6, marginTop: 8 }}>
            {(militaryCouncil?.formation ?? Array(9).fill(null)).map((uid, slot) => (
              <button
                key={slot}
                className={uid ? "btn-primary" : "btn-ghost"}
                onClick={(e) =>
                  onCommand(
                    { cmd: "set_era4_formation_slot", slot, unit_id: uid ? null : selectedFormationUnit },
                    undefined,
                    e,
                  )
                }
              >
                {slot < 3 ? "前排" : slot < 6 ? "中排" : "后排"} #{slot + 1}: {uid ?? "空位(点此布阵)"}
              </button>
            ))}
          </div>
        </div>

        <div className="panel-card">
          <h4>10 大市政公共设施</h4>
          <div className="grid-cards">
            {(militaryCouncil?.civic_facilities ?? []).map((c) => (
              <div key={c.id} className="panel-card">
                <div className="panel-head">
                  <strong>{c.name}</strong>
                  <span className="badge">{c.built ? "已建成" : `${c.cost_guild_gold} 金币`}</span>
                </div>
                <div className="muted-line">减污 {c.pollution_reduce} · 卫生 +{c.hygiene_gain} · 治安 +{c.order_gain}</div>
                {!c.built && (
                  <button className="btn-primary" style={{ marginTop: 6 }} onClick={(e) => onCommand({ cmd: "build_era4_civic_facility", facility_id: c.id }, "建成", e)}>
                    修建
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>

        <div className="panel-card">
          <h4>城镇议会（已开放 {militaryCouncil?.unlocked_council_slots ?? 3}/6 槽位）</h4>
          <div className="row-wrap" style={{ marginBottom: 8 }}>
            {(militaryCouncil?.factions ?? []).map((f) => (
              <span key={f.id} className="pill">
                {f.name}: {f.satisfaction}/100 {f.bonus_active ? "✨红利生效" : ""}
              </span>
            ))}
          </div>
          {(militaryCouncil?.laws ?? []).length > 12 && (
            <div style={{ marginBottom: 8 }}>
              <button
                type="button"
                className="btn-secondary"
                onClick={() => setShowAllLaws((v) => !v)}
              >
                {showAllLaws
                  ? "收起法案（仅显示前 12 项）"
                  : `展开全部法案 (${militaryCouncil?.laws.length ?? 0})`}
              </button>
            </div>
          )}
          <div className="grid-cards">
            {(showAllLaws ? militaryCouncil?.laws ?? [] : (militaryCouncil?.laws ?? []).slice(0, 12)).map((l) => (
              <div key={l.id} className="panel-card">
                <div className="panel-head">
                  <strong>{l.name}</strong>
                  <span className="badge">{l.culture_cost} 文化</span>
                </div>
                <button
                  className={l.active ? "btn-primary" : "btn-ghost"}
                  onClick={(e) => onCommand({ cmd: "set_era4_council_law", slot: 0, law_id: l.active ? null : l.id }, "法案", e)}
                >
                  {l.active ? "生效中(点击撤下)" : "颁布至 1 号槽"}
                </button>
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (activeTab === "e4_tech") {
    const branchLabels: Record<string, string> = {
      all: "全部分支",
      grid_civic: "城区市政",
      steam_industry: "蒸汽工业",
      bank_trade: "商行金融",
      print_luxury: "印务奢品",
      army_prestige: "军团威望",
    };
    const branches = ["all", "grid_civic", "steam_industry", "bank_trade", "print_luxury", "army_prestige"];
    const shownTechs = (progression?.techs ?? []).filter(
      (t) => (techBranch === "all" || t.branch === techBranch) && (!techHideUnlocked || !t.unlocked),
    );
    return (
      <div className="stack-col">
        <div className="panel-card">
          <div className="panel-head">
            <h3>
              城镇科技（200 项 3 阶科技与 180 里程碑）
              <HelpTip text="联合消耗时代 3 科研点数、时代 4 文化点数与商埠金币，按分支前置渐进解锁。每项科技加法叠加永久提升城镇全局产率 +4%。" />
            </h3>
            <div className="row-wrap">
              <span className="pill">科技 {progression?.unlocked_techs_count ?? 0}/{progression?.total_techs_count ?? 200} (×{progression?.tech_mult.toFixed(2) ?? "1.00"})</span>
              <span className="pill">里程碑 {progression?.claimed_milestones_count ?? 0}/{progression?.total_milestones_count ?? 180}</span>
            </div>
          </div>
          <UnifiedTechFilterBar
            branches={branches.map((b) => ({ key: b, label: branchLabels[b] ?? b }))}
            activeBranch={techBranch}
            onChangeBranch={setTechBranch}
            hideUnlocked={techHideUnlocked}
            onToggleHideUnlocked={setTechHideUnlocked}
          />
        </div>

        {shownTechs.length > 40 && (
          <div style={{ margin: "6px 0" }}>
            <button
              type="button"
              className="btn-secondary"
              onClick={() => setShowAllTechs((v) => !v)}
            >
              {showAllTechs ? "收起科技（仅显示前 40 项）" : `展开全部科技 (${shownTechs.length})`}
            </button>
          </div>
        )}
        <div className="grid-cards">
          {(showAllTechs ? shownTechs : shownTechs.slice(0, 40)).map((t) => (
            <div key={t.id} className="panel-card">
              <div className="panel-head">
                <strong>{t.name}</strong>
                <span className="badge">T{t.tier}</span>
              </div>
              <div className="muted-line">
                科研 {t.science_cost} · 文化 {t.culture_cost} · 金币 {t.guild_gold_cost}
              </div>
              {t.unlocked ? (
                <span className="pill">已研发</span>
              ) : (
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "unlock_era4_tech", tech_id: t.id }, "研发", e)}
                >
                  研发科技
                </button>
              )}
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="stack-col">
      <div className="panel-card">
        <div className="panel-head">
          <h3>
            线索图鉴、3 大试炼与立国大考
            <HelpTip text="5 类线索道具 100% 优先揭示未知图鉴条目。集齐 6 项立国条件即可通关【万商云集博览会与立国玉玺】！" />
          </h3>
        </div>
      </div>

      <CompendiumShell
        subView={compSubView}
        onChangeSubView={setCompSubView}
        heirloomPanel={heirloomPanel}
        onRefreshHeirloom={onRefreshHeirloom}
        onCommand={onCommand}
        compendiumLabel="线索图鉴与立国大考"
        readyHeirloomBadge={`${heirloomPanel?.slots.filter((s) => s.status === "sealed").length ?? 0}/24`}
      >
        <>
          <div className="panel-card">
            <div className="panel-head">
              <h4>立国大考【万商云集博览会与立国玉玺】</h4>
              <button
                className="btn-primary"
                disabled={!progression?.founding_expo_ready || progression?.founding_expo_completed}
                onClick={(e) => onCommand({ cmd: "complete_era4_founding_expo" }, "立国大典", e)}
              >
                {progression?.founding_expo_completed ? "已铸就立国玉玺" : "举行立国大典"}
              </button>
            </div>
            <div className="grid-cards" style={{ marginTop: 8 }}>
              {(progression?.founding_checks ?? []).map((ck, idx) => (
                <div key={idx} className="panel-card">
                  <div className="panel-head">
                    <strong>{ck.label}</strong>
                    <span className="badge">{ck.met ? "✅ 达标" : `${ck.current}/${ck.target}`}</span>
                  </div>
                </div>
              ))}
            </div>
          </div>

          <div className="panel-card">
            <h4>时代 4 图鉴 ({progression?.discovered_compendium_count ?? 0}/{progression?.total_compendium_count ?? 608} · ×{progression?.compendium_mult.toFixed(2) ?? "1.00"})</h4>
            <div className="grid-cards">
              {(progression?.compendium_categories ?? []).map((cat) => (
                <div key={cat.category} className="panel-card">
                  <div className="panel-head">
                    <strong>{cat.category}</strong>
                    <span className="badge">{cat.discovered}/{cat.total} (提示 {cat.hinted})</span>
                  </div>
                </div>
              ))}
            </div>
          </div>

          <div className="panel-card">
            <h4>3 大专属试炼</h4>
            <div className="grid-cards">
              {(progression?.trials ?? []).map((tr) => (
                <div key={tr.id} className="panel-card">
                  <div className="panel-head">
                    <strong>{tr.name}</strong>
                    <span className="badge">{tr.completed ? "已通关" : tr.reward_title}</span>
                  </div>
                  {!tr.completed && (
                    <button className="btn-primary" onClick={(e) => onCommand({ cmd: "complete_era4_trial", trial_id: tr.id }, "试炼通关", e)}>
                      挑战试炼
                    </button>
                  )}
                </div>
              ))}
            </div>
          </div>
        </>
      </CompendiumShell>
    </div>
  );
}
