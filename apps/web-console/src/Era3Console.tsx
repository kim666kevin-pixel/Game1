import { useState } from "react";
import type {
  Era3CivicPanelDto,
  Era3GovernancePanelDto,
  Era3HydroPanelDto,
  Era3MarketPanelDto,
  Era3MetallurgyPanelDto,
  Era3MilitiaPanelDto,
  Era3OverviewPanelDto,
  Era3ProgressionPanelDto,
  Era3ResearchPanelDto,
  Era3ShippingPanelDto,
  Era3WildernessPanelDto,
  GameCommand,
  HeirloomChroniclePanelDto,
} from "./tauriBridge";
import { HelpTip } from "./components/hmi/HelpTip";
import { InPlaceWorkforceBar } from "./components/hmi/InPlaceWorkforceBar";
import { MicroGuideStrip } from "./components/hmi/MicroGuideStrip";
import { CompendiumShell } from "./components/hmi/CompendiumShell";
import { StarIcon } from "./components/hmi/Icons";

export type Era3Tab =
  | "wilderness"
  | "metallurgy"
  | "hydro"
  | "shipping"
  | "market_warehouse"
  | "civic"
  | "militia"
  | "governance"
  | "research"
  | "e3_tech"
  | "e3_compendium";

interface Era3ConsoleProps {
  activeTab: Era3Tab;
  overview: Era3OverviewPanelDto | null;
  wilderness: Era3WildernessPanelDto | null;
  metallurgy: Era3MetallurgyPanelDto | null;
  shipping: Era3ShippingPanelDto | null;
  market: Era3MarketPanelDto | null;
  hydro: Era3HydroPanelDto | null;
  civic: Era3CivicPanelDto | null;
  research: Era3ResearchPanelDto | null;
  militia: Era3MilitiaPanelDto | null;
  governance: Era3GovernancePanelDto | null;
  progression: Era3ProgressionPanelDto | null;
  heirloomPanel?: HeirloomChroniclePanelDto | null;
  onRefreshHeirloom?: () => void;
  onCommand: (cmd: Record<string, unknown>, floatText?: string, evt?: React.MouseEvent) => Promise<unknown>;
}

const GATE_LABELS: Record<string, string> = {
  start: "初始开放",
  housing_lv3: "需民居达到 3 阶（青砖瓦房）",
  map01_60pct: "需黑松密林探索度 ≥ 60%",
  clinic_tonic_tech: "需医馆成功熬制 ≥ 1 批汤剂",
  iron_tools_cap: "需铁匠铺打造 ≥ 3 阶精铁装备",
  academy_arch_tech: "需村塾学堂达到 1 阶",
  stage20_cold_tech: "需民兵清剿通关第 20 关",
};

const SEASON_LABELS: Record<string, string> = {
  spring: "春",
  summer: "夏",
  autumn: "秋",
  winter: "冬",
};

const TONIC_EFFECT_LABELS: Record<string, string> = {
  cold_immune: "免疫冻伤",
  injury_immune: "免疫工伤",
  epidemic_immune: "免疫疫情",
  battle_heal: "战后瞬回",
};

const TECH_BRANCHES = [
  { key: "farming_hydro", label: "农林水力" },
  { key: "metallurgy_craft", label: "冶金百炼" },
  { key: "shipping_trade", label: "航运商贸" },
  { key: "civic_medicine", label: "民生医药" },
  { key: "science_militia", label: "格物战备" },
];

export function Era3Console({
  activeTab,
  overview,
  wilderness,
  metallurgy,
  shipping,
  market,
  hydro,
  civic,
  research,
  militia,
  governance,
  progression,
  heirloomPanel,
  onRefreshHeirloom,
  onCommand,
}: Era3ConsoleProps) {
  const [e3CompSubView, setE3CompSubView] = useState<"compendium" | "heirloom">("compendium");
  const [catFilter, setCatFilter] = useState<string>("all");
  const [techBranchIdx, setTechBranchIdx] = useState<number>(0);
  const [ruleGroup, setRuleGroup] = useState<string>("population");
  const [presetNameInput, setPresetNameInput] = useState<string>("默认方案");
  const [showAllMarketItems, setShowAllMarketItems] = useState<boolean>(false);

  if (!overview) {
    return (
      <div className="l3-panel">
        <p className="muted">正在加载时代 3【繁荣村庄】数据…</p>
      </div>
    );
  }

  const wf = overview.workforce;
  const tabElders = overview.elders.filter((e) => e.tab_id === activeTab);
  const gates = overview.secondary_gates;

  const renderElderBar = () => {
    if (tabElders.length === 0) return null;
    return (
      <div className="l3-toolbar" style={{ marginBottom: 8 }}>
        <span className="muted" style={{ fontSize: 12 }}>
          <StarIcon size={12} /> 乡贤驻扎（0 占用 · 羁绊 {overview.active_synergy_count}/4 · 乡贤倍率 ×{overview.elder_mult.toFixed(2)}）：
        </span>
        {tabElders.map((el) => (
          <span key={el.id} style={{ display: "inline-flex", gap: 4, alignItems: "center" }}>
            <button
              type="button"
              className={`btn-plain pressable ${el.stationed ? "btn-primary" : ""}`}
              title={`羁绊组：${el.synergy_group} · 基础加成 +${(el.base_bonus * 100).toFixed(0)}%/阶`}
              onClick={(e) =>
                void onCommand(
                  { cmd: "station_era3_elder", elder_id: el.id, stationed: !el.stationed },
                  el.stationed ? `${el.name}离岗` : `${el.name}驻扎`,
                  e
                )
              }
            >
              {el.name} {el.stationed ? `✓ Lv.${el.rank}/${el.max_rank}` : "· 驻扎"}
            </button>
            {el.promote_cost != null && (
              <button
                type="button"
                className="btn-tiny pressable"
                title={`晋升至 Lv.${el.rank + 1}（消耗 ${el.promote_cost} 通宝）`}
                onClick={(e) =>
                  void onCommand({ cmd: "promote_era3_elder", elder_id: el.id }, `${el.name}晋升`, e)
                }
              >
                晋升({el.promote_cost >= 1000 ? `${(el.promote_cost / 1000).toFixed(0)}k` : el.promote_cost})
              </button>
            )}
          </span>
        ))}
      </div>
    );
  };

  return (
    <div className="l3-panel">
      {renderElderBar()}

      {activeTab === "wilderness" && wilderness && (
        <div>
          <MicroGuideStrip
            guideKey="e3_wilderness"
            steps={[
              { label: "派驻 ≥1 名矿工/伐木/猎人", done: (overview.workforce.allocations.find((a) => ["miner", "lumberjack", "hunter"].includes(a.node_id) && a.allocated > 0) !== undefined) || wilderness.total_cycles > 0 },
              { label: "完成首轮野外探索", done: wilderness.total_cycles > 0 },
              { label: "收取野外矿木入大仓", done: wilderness.total_pending_goods === 0 && wilderness.total_cycles > 0 },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              8 大野外探索地图 · 累计探索 {wilderness.total_cycles} 轮
              <HelpTip text="每张图每 20% 探索度触发里程碑，100% 永久 +30% 产率；开通内河航线可降低 70% 跨图损耗。" />
            </strong>
            <InPlaceWorkforceBar nodeId="farmer" label="农夫" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="herder" label="牧民" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="miner" label="矿工" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="lumberjack" label="伐木工" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="quarryman" label="采石工" era="era3" workforce={wf} onCommand={onCommand} />
            <button
              type="button"
              className="btn-plain btn-primary pressable"
              disabled={wilderness.total_pending_goods === 0}
              onClick={(e) => void onCommand({ cmd: "collect_era3_all_outputs" }, "一键收矿入仓", e)}
            >
              一键收矿/作坊（{wilderness.total_pending_goods}）
            </button>
          </div>
          {overview.total_trait_holders > 0 && (
            <div className="muted-line" style={{ marginTop: 6 }}>
              村民特质加成：×{overview.trait_mult.toFixed(2)}（{overview.trait_summary.map((t) => `${t.name}×${t.count}`).join(" · ")}）
            </div>
          )}
          <div className="l3-grid" style={{ marginTop: 10 }}>
            {wilderness.maps.map((m) => (
              <div key={m.id} className="l3-card">
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                  <strong>{m.name}</strong>
                  <span className="tabular muted">
                    {m.unlocked
                      ? `探索 ${m.explore_pct.toFixed(1)}% (${m.milestones_reached}/5)`
                      : GATE_LABELS[m.unlock_gate] ?? m.unlock_gate}
                  </span>
                </div>
                <p className="muted-line" style={{ margin: "6px 0" }}>
                  周期 {m.cycle_secs}s · 待收 {m.pending_count} 件 {m.route_protected ? "· 航线减耗 -70%" : ""}
                </p>
                {m.unlocked ? (
                  <div style={{ height: 6, background: "var(--bg-subtle)", borderRadius: 99, overflow: "hidden" }}>
                    <div style={{ width: `${m.explore_pct}%`, height: "100%", background: "var(--sage-600)" }} />
                  </div>
                ) : (
                  <button
                    type="button"
                    className="btn-plain pressable"
                    onClick={(e) => void onCommand({ cmd: "open_era3_map", map_id: m.id }, `开启${m.name}`, e)}
                  >
                    开启地图（{m.open_cost_town_coins} 通宝）
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "metallurgy" && metallurgy && (
        <div>
          <MicroGuideStrip
            guideKey="e3_metallurgy"
            steps={[
              { label: "派驻冶炼/铁匠村民", done: metallurgy.total_batches > 0 || (overview.workforce.allocations.find((a) => (a.node_id === "smelter" || a.node_id === "blacksmith") && a.allocated > 0) !== undefined) },
              { label: "为作坊队列指派配方", done: metallurgy.workshops.some((w) => w.queues.some((q) => q.recipe_id)) || metallurgy.total_batches > 0 },
              { label: "打造 ≥3 阶精铁装备", done: metallurgy.highest_equip_tier >= 3 },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              冶金窑炉与铁匠 · 累计 {metallurgy.total_batches} 批 · 装备 {metallurgy.highest_equip_tier} 阶 · 金装 {metallurgy.gold_gear_count} 件
              <HelpTip text="4 座重作坊各可扩建至 3 条并行队列，派驻双倍人手耗时 ×0.6；铁匠打造 3 阶精铁装备可解锁民兵清剿；窑炉陶坛自动直供时代 2 酒窖。" />
            </strong>
            <InPlaceWorkforceBar nodeId="smelter" label="炉工" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="blacksmith" label="铁匠" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="potter" label="窑工" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="carpenter" label="木匠" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="mason" label="石匠" era="era3" workforce={wf} onCommand={onCommand} />
            <span className="muted">直供时代2陶坛：{metallurgy.ceramic_jars_fed_to_era2}</span>
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            {metallurgy.workshops.map((ws) => {
              const wsRecipes = metallurgy.recipes.filter((r) => r.workshop_id === ws.id);
              return (
                <div key={ws.id} className="l3-card">
                  <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                    <strong>{ws.name}</strong>
                    <span className="tabular muted">
                      队列 {ws.unlocked_queues}/3 · {ws.total_batches} 批
                    </span>
                  </div>
                  <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
                    {Array.from({ length: ws.unlocked_queues }, (_, qIdx) => {
                      const q = ws.queues[qIdx] ?? { recipe_id: null, progress_secs: 0, looping: true };
                      const curRec = wsRecipes.find((r) => r.id === q.recipe_id);
                      const pct = curRec
                        ? Math.min(100, Math.round((q.progress_secs / Math.max(1, curRec.cycle_secs)) * 100))
                        : 0;
                      return (
                        <div
                          key={qIdx}
                          style={{
                            padding: 6,
                            borderRadius: 8,
                            background: "var(--bg-elevated)",
                            border: "1px solid var(--border-hairline)",
                          }}
                        >
                          <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                            <span className="muted" style={{ fontSize: 12 }}>#{qIdx + 1}</span>
                            <select
                              style={{ flex: 1, fontSize: 12, padding: "3px 6px" }}
                              value={q.recipe_id ?? ""}
                              onChange={(e) => {
                                const rid = e.target.value;
                                if (!rid) return;
                                void onCommand(
                                  { cmd: "set_era3_workshop_recipe", workshop_id: ws.id, queue_idx: qIdx, recipe_id: rid },
                                  "切换配方"
                                );
                              }}
                            >
                              <option value="">— 选择配方 —</option>
                              {wsRecipes.map((r) => (
                                <option key={r.id} value={r.id}>
                                  {r.name} ({r.cycle_secs}s · 价{r.base_value}
                                  {r.equip_tier > 0 ? ` · ${r.equip_tier}阶装备` : ""}
                                  {r.feeds_era2_cellar ? " · 供酒窖" : ""})
                                </option>
                              ))}
                            </select>
                            <button
                              type="button"
                              className={`btn-tiny pressable ${q.looping ? "active" : ""}`}
                              onClick={(e) =>
                                void onCommand(
                                  { cmd: "toggle_era3_workshop_loop", workshop_id: ws.id, queue_idx: qIdx },
                                  undefined,
                                  e
                                )
                              }
                            >
                              {q.looping ? "循环" : "单次"}
                            </button>
                          </div>
                          {curRec && (
                            <div style={{ height: 4, background: "var(--bg-subtle)", borderRadius: 99, marginTop: 4, overflow: "hidden" }}>
                              <div style={{ width: `${pct}%`, height: "100%", background: "var(--amber-600)" }} />
                            </div>
                          )}
                        </div>
                      );
                    })}
                    {ws.next_queue_cost != null && (
                      <button
                        type="button"
                        className="btn-plain pressable"
                        onClick={(e) =>
                          void onCommand(
                            { cmd: "upgrade_era3_workshop_queues", workshop_id: ws.id },
                            "扩建并行队列",
                            e
                          )
                        }
                      >
                        扩建队列 #{ws.unlocked_queues + 1}（{ws.next_queue_cost} 通宝）
                      </button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {activeTab === "hydro" && hydro && (
        <div>
          <MicroGuideStrip
            guideKey="e3_hydro"
            steps={[
              { label: "建造首座水力设施", done: hydro.facilities.some((f) => f.count > 0) },
              { label: "保持水力供给 ≥ 需求", done: hydro.effective_output_kw >= hydro.total_demand_kw },
              { label: "调配水电优先度", done: hydro.facilities.some((f) => f.count > 0) },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              水力动能网 · 季节 {SEASON_LABELS[hydro.current_season] ?? hydro.current_season} · 有效 {hydro.effective_output_kw} kW / 需求 {hydro.total_demand_kw} kW
              <HelpTip text="春夏丰水 +50%，冬季枯水 -40%（蓄水坝与飞轮蓄能池平抑波动）；动能不足时按 1–5 级优先级自动降载。" />
            </strong>
            <InPlaceWorkforceBar nodeId="brewer_weaver" label="维护工" era="era3" workforce={wf} onCommand={onCommand} />
            <span className="tabular muted">
              飞轮储能：{hydro.flywheel_stored_kwh.toFixed(1)}/{hydro.flywheel_max_kwh.toFixed(0)} kWh
            </span>
          </div>
          <div className="muted-line" style={{ marginTop: 6 }}>
            蓄水坝与飞轮门控：
            {gates.dam_flywheel_unlocked
              ? "已解锁 ✓（可建造上游蓄水坝与巨型飞轮）"
              : "未解锁（需水力输出 ≥300 kW · 科技 ≥15 · 新增通宝 ≥180k）"}
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            {hydro.facilities.map((f) => (
              <div key={f.id} className="l3-card">
                <div style={{ display: "flex", justifyContent: "space-between" }}>
                  <strong>{f.name}</strong>
                  <span className="tabular muted">
                    ×{f.count} · 负载 {f.load_pct}%
                  </span>
                </div>
                <p className="muted-line" style={{ margin: "6px 0" }}>
                  {f.kw_output > 0 ? `+${f.kw_output} kW` : `-${f.kw_demand} kW`} · 优先级 P{f.priority}
                </p>
                <div style={{ display: "flex", gap: 6 }}>
                  <button
                    type="button"
                    className="btn-plain pressable"
                    disabled={(f.is_dam || f.is_flywheel) && !gates.dam_flywheel_unlocked}
                    onClick={(e) => void onCommand({ cmd: "build_era3_hydro", facility_id: f.id }, `建造${f.name}`, e)}
                  >
                    建造（{f.next_cost_town_coins} 通宝）
                  </button>
                  {f.count > 0 && f.kw_demand > 0 && (
                    <button
                      type="button"
                      className="btn-tiny pressable"
                      onClick={(e) =>
                        void onCommand(
                          {
                            cmd: "set_era3_hydro_priority",
                            facility_id: f.id,
                            priority: (f.priority % 5) + 1,
                          },
                          undefined,
                          e
                        )
                      }
                    >
                      切优先级
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "shipping" && shipping && (
        <div>
          <div className="l3-toolbar">
            <strong>
              内河造船与 8 条航线 · 已造船 {shipping.owned_ships.length}/10 · 渔获 {shipping.total_catches} · 古董 {shipping.antiques_salvaged}
              <HelpTip text="开通水运航线可降低对应野外地图 70% 跨图损耗；派驻内河渔夫每 3 分钟打捞大河巨鱼与沉船古董；画舫提供全村士气加成。" />
            </strong>
            <InPlaceWorkforceBar nodeId="river_fisher" label="内河渔夫" era="era3" workforce={wf} onCommand={onCommand} />
            <span className="muted">画舫士气加成：+{(shipping.pleasure_boat_morale_bonus * 100).toFixed(0)}%</span>
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            <div className="l3-card">
              <strong>造船坞（10 种内河船只）</strong>
              <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
                {shipping.ships.map((s) => (
                  <div key={s.id} style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                    <span style={{ fontSize: 12 }}>
                      <strong>{s.name}</strong>
                      <span className="muted">
                        {" "}· 需船员 {s.crew_needed}
                        {s.morale_bonus > 0 ? ` · 士气+${(s.morale_bonus * 100).toFixed(0)}%` : ""}
                      </span>
                    </span>
                    <button
                      type="button"
                      className={`btn-tiny pressable ${s.owned ? "active" : ""}`}
                      disabled={s.owned}
                      onClick={(e) => void onCommand({ cmd: "build_era3_ship", ship_id: s.id }, `建造${s.name}`, e)}
                    >
                      {s.owned ? "已拥有 ✓" : `建造(${s.cost_town_coins})`}
                    </button>
                  </div>
                ))}
              </div>
            </div>
            <div className="l3-card">
              <strong>8 条内河水运航线（减耗 70%）</strong>
              <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
                {shipping.routes.map((r) => (
                  <div key={r.id} style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                    <span style={{ fontSize: 12 }}>
                      <strong>{r.name}</strong>
                      <span className="muted"> · 需船员 {r.crew_needed}</span>
                    </span>
                    <button
                      type="button"
                      className={`btn-tiny pressable ${r.active ? "active" : ""}`}
                      onClick={(e) => void onCommand({ cmd: "toggle_era3_route", route_id: r.id }, undefined, e)}
                    >
                      {r.active ? "通航中 ✓" : "开通"}
                    </button>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {activeTab === "market_warehouse" && market && (
        <div>
          <div className="l3-toolbar">
            <strong>
              村落大仓与乡村大集市 · 库存 {market.total_items} 件 · 盲盒 {market.boxes_opened} 次
              <HelpTip text="统一聚合全村资源；饱和度 ≤50% 滞销标红自动跳过，勾选自动锁留原料后可一键出售全部非滞销溢出品。" />
            </strong>
            <label style={{ display: "inline-flex", alignItems: "center", gap: 4, fontSize: 12 }}>
              <input
                type="checkbox"
                checked={market.warehouse_auto_lock}
                onChange={(e) => void onCommand({ cmd: "set_era3_warehouse_auto_lock", enabled: e.target.checked })}
              />
              自动锁留原料
            </label>
            <button
              type="button"
              className="btn-plain btn-primary pressable"
              disabled={market.overflow_sell_town_coins <= 0}
              onClick={(e) => void onCommand({ cmd: "sell_all_era3_overflow" }, "一键售出溢出品", e)}
            >
              一键卖非滞销溢出品（+{market.overflow_sell_town_coins.toFixed(0)} 通宝）
            </button>
          </div>
          <div className="l3-card" style={{ marginTop: 8 }}>
            <div style={{ display: "flex", justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}>
              <span>
                <strong>游商集市（阶位 {gates.merchant_tier}/3 · 解锁 {gates.max_merchants_unlocked}/12 位）</strong>
                <span className="muted" style={{ marginLeft: 8, fontSize: 12 }}>
                  当期游商：{market.active_merchants.length > 0 ? market.active_merchants.map((m) => m.name).join("、") : "尚未开市（解锁冶金且新增通宝≥3k开启）"}
                </span>
              </span>
              <span className="tabular muted" style={{ fontSize: 12 }}>
                轮换倒计时 {Math.floor(market.market_remaining_secs / 60)}m{market.market_remaining_secs % 60}s · 自动抄底阈值 ≤{market.auto_buy_threshold_pct}%
              </span>
            </div>
            <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
              {market.mystery_boxes.map((b) => {
                const locked = b.unlock_tier > gates.merchant_tier;
                return (
                  <button
                    key={b.id}
                    type="button"
                    className="btn-tiny pressable"
                    disabled={locked}
                    title={locked ? `需游商阶位 ${b.unlock_tier}` : `开启必得物资与图鉴线索`}
                    onClick={(e) => void onCommand({ cmd: "open_era3_mystery_box", box_id: b.id }, `开启${b.name}`, e)}
                  >
                    {b.name}（{b.cost_town_coins}）{locked ? `·阶${b.unlock_tier}锁` : ""}
                  </button>
                );
              })}
            </div>
          </div>
          <div style={{ display: "flex", gap: 6, margin: "8px 0", flexWrap: "wrap" }}>
            {["all", "野外矿木", "冶金建材", "大河渔获", "沉船古董"].map((c) => (
              <button
                key={c}
                type="button"
                className={`btn-tiny pressable ${catFilter === c ? "active" : ""}`}
                onClick={() => setCatFilter(c)}
              >
                {c === "all" ? "全部" : c}
              </button>
            ))}
          </div>
          {market.items.filter((it) => catFilter === "all" || it.category === catFilter).length > 36 && (
            <div style={{ margin: "6px 0" }}>
              <button
                type="button"
                className="btn-tiny pressable"
                onClick={() => setShowAllMarketItems((v) => !v)}
              >
                {showAllMarketItems
                  ? "收起（仅显示前 36 项）"
                  : `展开全部货品 (${market.items.filter((it) => catFilter === "all" || it.category === catFilter).length})`}
              </button>
            </div>
          )}
          <div className="l3-grid">
            {market.items
              .filter((it) => catFilter === "all" || it.category === catFilter)
              .slice(0, showAllMarketItems ? market.items.length : 36)
              .map((it) => (
                <div
                  key={it.item_id}
                  className="l3-card"
                  style={it.saturation_pct <= 50 ? { borderColor: "var(--rose-500)" } : undefined}
                >
                  <div style={{ display: "flex", justifyContent: "space-between" }}>
                    <strong>{it.name}</strong>
                    <span className="tabular">×{it.quantity}</span>
                  </div>
                  <p className="muted-line" style={{ marginTop: 4 }}>
                    {it.category} · 单价 {it.unit_price.toFixed(0)} · 饱和 {it.saturation_pct}%
                    {it.locked_reserve ? " · 已锁留" : ""}
                  </p>
                </div>
              ))}
          </div>
        </div>
      )}

      {activeTab === "civic" && civic && (
        <div>
          <div className="l3-toolbar">
            <strong>
              酒馆民生与草药医馆 · 士气 {civic.morale_pct.toFixed(0)}%（乘算 ×{civic.morale_output_multiplier.toFixed(2)}）
              <HelpTip text="三维士气由饮食多样性（联动时代 2 料理）、居住卫生与文娱氛围决定；酒馆消耗时代 2 陈酿吸引高词条流浪者。" />
            </strong>
            <InPlaceWorkforceBar nodeId="public_chef" label="大厨" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="tavern_server" label="侍者" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="herbalist" label="医师" era="era3" workforce={wf} onCommand={onCommand} />
          </div>
          <div className="muted-line" style={{ marginTop: 6 }}>
            三维分项：饮食 {civic.diet_score.toFixed(0)} · 卫生 {civic.hygiene_score.toFixed(0)} · 文娱 {civic.entertainment_score.toFixed(0)} ·
            冻伤免疫 {civic.cold_immune_secs}s · 工伤免疫 {civic.injury_immune_secs}s · 疫情免疫 {civic.epidemic_immune_secs}s
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            <div className="l3-card">
              <strong>乡村酒馆（12 种夜场 · 消耗时代 2 陈酿）</strong>
              <p className="muted-line">
                {civic.active_event ? `进行中：${civic.active_event.name}（余 ${Math.ceil(civic.active_event.remaining_secs)}s） · ` : ""}
                吸引流浪者 {civic.wanderers_attracted} 名 · 消耗陈酿 {civic.era2_vintages_consumed} 瓶
              </p>
              <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
                {civic.tavern_events.map((ev) => (
                  <button
                    key={ev.id}
                    type="button"
                    className="btn-tiny pressable"
                    onClick={(e) => void onCommand({ cmd: "start_era3_tavern_event", event_id: ev.id }, `举办${ev.name}`, e)}
                  >
                    {ev.name}（{ev.era2_vintage_cost}酿+{ev.cost_town_coins}币）
                  </button>
                ))}
              </div>
            </div>
            <div className="l3-card">
              <strong>草药医馆（24 种汤剂 · 累计熬制 {civic.total_tonics_brewed} 批）</strong>
              <p className="muted-line">战后瞬间回血储备：{civic.battle_heal_charges} 次</p>
              <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
                {civic.tonics.map((tn) => (
                  <button
                    key={tn.id}
                    type="button"
                    className={`btn-tiny pressable ${civic.selected_tonic_id === tn.id ? "active" : ""}`}
                    onClick={(e) => void onCommand({ cmd: "select_era3_tonic", tonic_id: tn.id }, `切换${tn.name}`, e)}
                  >
                    {tn.name}（{TONIC_EFFECT_LABELS[tn.effect_type] ?? tn.effect_type}）
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {activeTab === "research" && research && (
        <div>
          <div className="l3-toolbar">
            <strong>
              学堂科研与考古 · {research.academy_name} (Lv.{research.academy_level}) · 残片 {research.fragments_total} · 圣物 {research.repaired_relics.length}/36
              <HelpTip text="村塾学者稳定产出科研点数；考古队挖出残片拼合 6 大圣物套装，集齐改写底层数值乘区。" />
            </strong>
            <InPlaceWorkforceBar nodeId="scholar" label="学者" era="era3" workforce={wf} onCommand={onCommand} />
            <InPlaceWorkforceBar nodeId="archaeologist" label="考古" era="era3" workforce={wf} onCommand={onCommand} />
            {research.next_academy_name && (
              <button
                type="button"
                className="btn-plain btn-primary pressable"
                onClick={(e) => void onCommand({ cmd: "upgrade_era3_academy" }, "学堂升阶", e)}
              >
                升阶{research.next_academy_name}（{research.next_academy_cost} 通宝 · 需{research.next_academy_min_pop}人）
              </button>
            )}
          </div>
          <div className="muted-line" style={{ marginTop: 6 }}>
            文物修复室门控：
            {gates.archaeology_relic_room_unlocked
              ? "已解锁 ✓（可挖取残片并拼合 36 件远古圣物）"
              : "未解锁（需 2 阶青砖乡学 + 开启「古老遗迹」地图 + 完成 4 项课题）"}
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            <div className="l3-card">
              <strong>16 项格物课题（已完成 {research.completed_topics.length}/16 · 进度 {research.topic_progress_pct}%）</strong>
              <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
                {research.topics.map((tp) => (
                  <button
                    key={tp.id}
                    type="button"
                    className={`btn-tiny pressable ${tp.active ? "active" : ""}`}
                    onClick={(e) => void onCommand({ cmd: "select_era3_research_topic", topic_id: tp.id }, `立项${tp.name}`, e)}
                  >
                    {tp.name} {tp.completed ? "✓" : `(+${tp.science_reward})`}
                  </button>
                ))}
              </div>
            </div>
            {research.relic_sets.map((set) => (
              <div key={set.id} className="l3-card">
                <div style={{ display: "flex", justifyContent: "space-between" }}>
                  <strong>{set.name}</strong>
                  <span className="muted" style={{ fontSize: 12 }}>
                    {set.completed ? "套装已激活 ✓" : `集齐加成 +${(set.set_bonus * 100).toFixed(0)}%`}
                  </span>
                </div>
                {research.repairing_relic_id && set.relics.some((r) => r.repairing) && (
                  <p className="muted-line">修复进度：{research.repair_progress_pct}%</p>
                )}
                <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
                  {set.relics.map((rl) => (
                    <button
                      key={rl.id}
                      type="button"
                      className={`btn-tiny pressable ${rl.repaired || rl.repairing ? "active" : ""}`}
                      disabled={rl.repaired || rl.repairing || !gates.archaeology_relic_room_unlocked}
                      onClick={(e) => void onCommand({ cmd: "start_era3_relic_repair", relic_id: rl.id }, `修复${rl.name}`, e)}
                    >
                      {rl.name} {rl.repaired ? "✓" : rl.repairing ? `${research.repair_progress_pct}%` : `(${rl.fragments_needed}片)`}
                    </button>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "militia" && militia && (
        <div>
          <div className="l3-toolbar">
            <strong>
              民兵清剿与村规庆典 · 通关 {militia.max_stage_cleared}/40 关 · 战力 {militia.squad_power.toFixed(0)} · {militia.defense_name}
              <HelpTip text="激活 Process 自动战斗推进 40 关，战败自动撤回医馆回血（零死亡、零损毁）；40 关首通掉落建镇勋章。" />
            </strong>
            <InPlaceWorkforceBar nodeId="militia" label="巡逻民兵" era="era3" workforce={wf} onCommand={onCommand} />
            <button
              type="button"
              className={`btn-plain pressable ${militia.auto_battle_enabled ? "btn-primary" : ""}`}
              onClick={(e) =>
                void onCommand({ cmd: "toggle_era3_auto_battle", enabled: !militia.auto_battle_enabled }, undefined, e)
              }
            >
              {militia.auto_battle_enabled ? "自动推进中" : "已暂休"}
            </button>
            <button
              type="button"
              className="btn-plain btn-primary pressable"
              disabled={militia.pending_loot_coins <= 0 && militia.pending_loot_fragments === 0}
              onClick={(e) => void onCommand({ cmd: "claim_era3_battle_loot" }, "领取战利品", e)}
            >
              领战利（{militia.pending_loot_coins.toFixed(0)} 通宝 · {militia.pending_loot_fragments} 残片）
            </button>
            {militia.next_defense_cost != null && (
              <button
                type="button"
                className="btn-plain pressable"
                onClick={(e) => void onCommand({ cmd: "upgrade_era3_defense" }, "升级城防", e)}
              >
                升级城防（{militia.next_defense_cost} 通宝）
              </button>
            )}
          </div>
          <div className="l3-card" style={{ marginTop: 8 }}>
            <div style={{ display: "flex", justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}>
              <strong>
                当前目标：{militia.current_stage_name}（敌方战力 {militia.current_stage_enemy_power.toFixed(0)}）
              </strong>
              <span className="tabular muted">
                小队 HP {militia.squad_hp_pct.toFixed(0)}% {militia.recovering_in_clinic ? "· 医馆回血中(零损毁)" : ""} · 已击退袭村 {militia.raids_repelled} 次
                {militia.town_medal_owned ? " · 【建镇勋章 ✓】" : ""}
              </span>
            </div>
            <div style={{ height: 6, background: "var(--bg-subtle)", borderRadius: 99, marginTop: 6, overflow: "hidden" }}>
              <div style={{ width: `${militia.battle_progress_pct}%`, height: "100%", background: "var(--amber-600)" }} />
            </div>
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            <div className="l3-card">
              <strong>3 槽位村规法典（24 项政策）</strong>
              <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
                {[0, 1, 2].map((slot) => (
                  <div key={slot} style={{ display: "flex", alignItems: "center", gap: 6 }}>
                    <span className="muted" style={{ fontSize: 12 }}>槽位 {slot + 1}</span>
                    <select
                      style={{ flex: 1, fontSize: 12, padding: "3px 6px" }}
                      value={militia.active_policies[slot] ?? ""}
                      onChange={(e) => {
                        const val = e.target.value || null;
                        void onCommand(
                          { cmd: "set_era3_policy_slot", slot, policy_id: val },
                          `更新槽位#${slot + 1}`
                        );
                      }}
                    >
                      <option value="">— 空置 —</option>
                      {militia.policies.map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.name}（+{Math.round(p.positive_val * 100)}% / -{Math.round(p.negative_val * 100)}%）
                        </option>
                      ))}
                    </select>
                  </div>
                ))}
                <div style={{ display: "flex", gap: 6, marginTop: 4, flexWrap: "wrap" }}>
                  <input
                    type="text"
                    value={presetNameInput}
                    onChange={(e) => setPresetNameInput(e.target.value)}
                    placeholder="预设名称"
                    style={{ width: 110, fontSize: 12, padding: "3px 6px" }}
                  />
                  <button
                    type="button"
                    className="btn-tiny pressable"
                    onClick={(e) =>
                      void onCommand({ cmd: "save_era3_policy_preset", name: presetNameInput || "默认方案" }, "保存预设", e)
                    }
                  >
                    保存预设
                  </button>
                  {militia.policy_presets.map((pn) => (
                    <button
                      key={pn}
                      type="button"
                      className="btn-tiny pressable"
                      onClick={(e) => void onCommand({ cmd: "apply_era3_policy_preset", name: pn }, `套用${pn}`, e)}
                    >
                      套用「{pn}」
                    </button>
                  ))}
                </div>
              </div>
            </div>
            <div className="l3-card">
              <strong>四季民俗庆典（16 项 · 已办 {militia.festivals_held} 场）</strong>
              <p className="muted-line">
                {gates.festivals_unlocked
                  ? militia.active_festival
                    ? `进行中：${militia.active_festival.name}（×${militia.active_festival.multiplier.toFixed(1)}）`
                    : "已解锁 ✓ · 可随时举办庆典"
                  : "未解锁（需峰值士气 ≥150% · 激活 3 槽村规 · 新增通宝 ≥300k）"}
              </p>
              <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
                {militia.festivals.map((f) => (
                  <button
                    key={f.id}
                    type="button"
                    className="btn-tiny pressable"
                    disabled={!gates.festivals_unlocked}
                    onClick={(e) => void onCommand({ cmd: "start_era3_festival", festival_id: f.id }, `举办${f.name}`, e)}
                  >
                    {f.name}（{SEASON_LABELS[f.season] ?? f.season}·{f.cost_town_coins}）
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {activeTab === "governance" && governance && (
        <div>
          <MicroGuideStrip
            guideKey="e3_governance"
            steps={[
              { label: "启用 ≥1 条村长政务规则", done: governance.enabled_rules.length > 0 },
              { label: "启用村长自动总控开关", done: governance.master_enabled },
              { label: "累计执行 ≥1 次自动政务", done: governance.total_auto_actions > 0 },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              村长政务台自动化 3.0 · 启用 {governance.enabled_rules.length}/{governance.total_rules_count} 条 · 累计执行 {governance.total_auto_actions} 次
              <HelpTip text="承接时代 2 账房先生，提供 60 条全村 14 子系统联动规则。" />
            </strong>
            <button
              type="button"
              className={`btn-plain pressable ${governance.master_enabled ? "btn-primary" : ""}`}
              onClick={(e) =>
                void onCommand({ cmd: "toggle_era3_governance_master", enabled: !governance.master_enabled }, undefined, e)
              }
            >
              总开关：{governance.master_enabled ? "开启" : "暂停"}
            </button>
          </div>
          <div style={{ display: "flex", gap: 6, margin: "8px 0", flexWrap: "wrap" }}>
            {[
              ["population", "人口与特质 (1-15)"],
              ["hydro_prod", "水力与产线 (16-30)"],
              ["civic_clinic", "民生与医疗 (31-45)"],
              ["combat_market", "战斗与集市 (46-60)"],
            ].map(([gid, label]) => (
              <button
                key={gid}
                type="button"
                className={`btn-tiny pressable ${ruleGroup === gid ? "active" : ""}`}
                onClick={() => setRuleGroup(gid)}
              >
                {label}
              </button>
            ))}
          </div>
          <div className="l3-grid">
            {governance.rules
              .filter((r) => r.group === ruleGroup)
              .map((r) => (
                <button
                  key={r.id}
                  type="button"
                  className={`btn-plain pressable ${r.enabled ? "btn-primary" : ""}`}
                  onClick={(e) => void onCommand({ cmd: "toggle_era3_governance_rule", rule_id: r.id }, undefined, e)}
                >
                  {r.name} {r.enabled ? "✓ 启用" : "· 关闭"}
                </button>
              ))}
          </div>
        </div>
      )}

      {activeTab === "e3_tech" && progression && (
        <div>
          <div className="l3-toolbar">
            <strong>
              村落科技 · 已研 {progression.unlocked_techs_count}/{progression.total_techs_count}（×{progression.tech_output_multiplier.toFixed(2)}）· 灵感 {progression.unlocked_inspirations_count}/{progression.total_inspirations_count} · 里程碑 {progression.claimed_milestones_count}/{progression.total_milestones_count}
              <HelpTip text="180 项 2 阶村落科技按分支前置渐进解锁，消耗科研点数与村镇通宝，每项加法叠加永久提升全村产率 +6%。" />
            </strong>
            <button
              type="button"
              className="btn-plain btn-primary pressable"
              onClick={(e) => void onCommand({ cmd: "claim_all_era3_milestones" }, "领取里程碑", e)}
            >
              一键领里程碑
            </button>
          </div>
          <div style={{ display: "flex", gap: 6, margin: "8px 0", flexWrap: "wrap" }}>
            {TECH_BRANCHES.map((b, idx) => (
              <button
                key={b.key}
                type="button"
                className={`btn-tiny pressable ${techBranchIdx === idx ? "active" : ""}`}
                onClick={() => setTechBranchIdx(idx)}
              >
                {b.label}（36项）
              </button>
            ))}
          </div>
          <div className="l3-grid">
            {progression.techs
              .filter((t) => t.branch === TECH_BRANCHES[techBranchIdx].key)
              .map((t) => (
                <button
                  key={t.id}
                  type="button"
                  className={`btn-plain pressable ${t.unlocked ? "btn-primary" : ""}`}
                  disabled={t.unlocked}
                  onClick={(e) => void onCommand({ cmd: "unlock_era3_tech", tech_id: t.id }, `研发 ${t.name}`, e)}
                >
                  {t.name} {t.unlocked ? "✓" : `(${t.science_cost}研/${t.town_coins_cost}币)`}
                </button>
              ))}
          </div>
        </div>
      )}

      {activeTab === "e3_compendium" && progression && (
        <div>
          <CompendiumShell
            subView={e3CompSubView}
            onChangeSubView={setE3CompSubView}
            heirloomPanel={heirloomPanel}
            onRefreshHeirloom={onRefreshHeirloom}
            onCommand={(cmd) => onCommand(cmd as Record<string, unknown>)}
            compendiumLabel="线索图鉴与建镇大考"
            readyHeirloomBadge={heirloomPanel?.ready_to_seal_count ? `待封存 ${heirloomPanel.ready_to_seal_count}` : null}
          >
            <>
          <div className="l3-toolbar">
            <strong>
              线索图鉴与建镇大考 · 点亮 {progression.discovered_compendium_count}/{progression.total_compendium_count}（提示 {progression.hinted_compendium_count}）
              <HelpTip text="520+ 三态图鉴（迷雾→提示→点亮），采集/锻造/捕捞/清剿/考古自动点亮；使用线索道具 100% 优先揭示未知条目；通过 3 大试炼并达成 6 项硬性条件可开启时代 4 大门。" />
            </strong>
          </div>
          <div className="l3-grid" style={{ marginTop: 10 }}>
            <div className="l3-card">
              <strong>7 大图鉴分类与全局乘区</strong>
              <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
                {progression.compendium_categories.map((c) => (
                  <div key={c.category}>
                    <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12 }}>
                      <span>{c.label}</span>
                      <span className="tabular muted">
                        {c.discovered}/{c.total}（提示 {c.hinted}）· ×{c.multiplier.toFixed(2)}
                      </span>
                    </div>
                    <div style={{ height: 4, background: "var(--bg-subtle)", borderRadius: 99, marginTop: 2, overflow: "hidden" }}>
                      <div
                        style={{
                          width: `${c.total > 0 ? (c.discovered / c.total) * 100 : 0}%`,
                          height: "100%",
                          background: "var(--sage-600)",
                        }}
                      />
                    </div>
                  </div>
                ))}
              </div>
            </div>
            <div className="l3-card">
              <strong>6 类线索道具（优先揭示未知条目）</strong>
              <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
                {progression.clues.map((c) => (
                  <button
                    key={c.id}
                    type="button"
                    className="btn-tiny pressable"
                    disabled={c.count === 0}
                    onClick={(e) => void onCommand({ cmd: "use_era3_clue", clue_id: c.id }, `使用${c.name}`, e)}
                  >
                    {c.name} ×{c.count}
                  </button>
                ))}
              </div>
            </div>
            <div className="l3-card">
              <strong>3 大专属试炼（已通关 {progression.completed_trials.length}/3）</strong>
              <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
                {progression.trials.map((tr) => (
                  <div key={tr.id} style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                    <span style={{ fontSize: 12 }}>
                      <strong>{tr.name}</strong>
                      <span className="muted"> · {tr.requirement_text}</span>
                    </span>
                    <button
                      type="button"
                      className={`btn-tiny pressable ${tr.completed ? "active" : ""}`}
                      disabled={tr.completed || !tr.ready}
                      onClick={(e) => void onCommand({ cmd: "complete_era3_trial", trial_id: tr.id }, `通关${tr.name}`, e)}
                    >
                      {tr.completed ? "已通关 ✓" : tr.ready ? "挑战" : "未达标"}
                    </button>
                  </div>
                ))}
              </div>
            </div>
            <div className="l3-card">
              <strong>终局大考【石砌市政厅与建镇特许】</strong>
              <div style={{ display: "flex", flexDirection: "column", gap: 4, margin: "8px 0", fontSize: 12 }}>
                {progression.town_charter_checks.map((chk) => (
                  <div key={chk.label} style={{ display: "flex", justifyContent: "space-between" }}>
                    <span>
                      {chk.met ? "✓" : "○"} {chk.label}
                    </span>
                    <span className="tabular" style={{ color: chk.met ? "var(--sage-600)" : "var(--ink-muted)" }}>
                      {chk.current_text} / {chk.target_text}
                    </span>
                  </div>
                ))}
              </div>
              <button
                type="button"
                className="btn-plain btn-primary pressable"
                disabled={progression.town_charter_completed || !gates.town_charter_ready}
                onClick={(e) => void onCommand({ cmd: "complete_era3_town_charter" }, "建镇特许达成！", e)}
              >
                {progression.town_charter_completed
                  ? "已获颁建镇特许 ✓（时代 4 大门已点亮）"
                  : gates.town_charter_ready
                    ? "提交建镇大考申请（缴纳 5M 通宝）"
                    : "需完成以上 6 项硬性条件"}
              </button>
            </div>
          </div>
            </>
          </CompendiumShell>
        </div>
      )}
    </div>
  );
}
