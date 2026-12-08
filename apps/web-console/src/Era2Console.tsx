import { useState } from "react";
import {
  CellarPanelDto,
  CommandResult,
  CommercePanelDto,
  CraftsPanelDto,
  Era2CompendiumPanelDto,
  Era2OverviewPanelDto,
  Era2TechPanelDto,
  Era2WarehousePanelDto,
  GameCommand,
  GreenhousePanelDto,
  HeirloomChroniclePanelDto,
  KitchenPanelDto,
  LivestockPanelDto,
  ManorPanelDto,
  TrusteeshipPanelDto,
  WorkshopsPanelDto,
} from "./tauriBridge";
import { HelpTip } from "./components/hmi/HelpTip";
import { InPlaceWorkforceBar } from "./components/hmi/InPlaceWorkforceBar";
import { MicroGuideStrip } from "./components/hmi/MicroGuideStrip";
import { CompendiumShell } from "./components/hmi/CompendiumShell";
import { UnifiedTechFilterBar } from "./components/hmi/UnifiedTechFilterBar";

export type Era2Tab =
  | "trusteeship"
  | "livestock"
  | "workshops"
  | "cellar"
  | "kitchen"
  | "crafts"
  | "greenhouse"
  | "warehouse"
  | "commerce"
  | "manor"
  | "e2_tech"
  | "e2_compendium";

export function Era2Console({
  activeTab: requestedTab,
  onTabChange,
  overview,
  trusteeship,
  livestock,
  workshops,
  cellar,
  kitchen,
  crafts,
  greenhouse,
  warehouse,
  commerce,
  manor,
  techPanel,
  compendiumPanel,
  heirloomPanel,
  onRefreshHeirloom,
  onCommand,
}: {
  activeTab: Era2Tab;
  onTabChange: (tab: Era2Tab) => void;
  overview: Era2OverviewPanelDto | null;
  trusteeship: TrusteeshipPanelDto | null;
  livestock: LivestockPanelDto | null;
  workshops: WorkshopsPanelDto | null;
  cellar: CellarPanelDto | null;
  kitchen: KitchenPanelDto | null;
  crafts: CraftsPanelDto | null;
  greenhouse: GreenhousePanelDto | null;
  warehouse: Era2WarehousePanelDto | null;
  commerce: CommercePanelDto | null;
  manor: ManorPanelDto | null;
  techPanel: Era2TechPanelDto | null;
  compendiumPanel: Era2CompendiumPanelDto | null;
  heirloomPanel?: HeirloomChroniclePanelDto | null;
  onRefreshHeirloom?: () => void;
  onCommand: (cmd: GameCommand) => Promise<CommandResult | null>;
}) {
  const [e2CompSubView, setE2CompSubView] = useState<"compendium" | "heirloom">("compendium");
  const [breedSpecies, setBreedSpecies] = useState<string>("free_range_chicken");
  const [useCatalyst, setUseCatalyst] = useState<boolean>(false);
  const [cellarRecipeId, setCellarRecipeId] = useState<string>("cellar_01");
  const [cellarBarrelId, setCellarBarrelId] = useState<string>("oak");
  const [cellarTargetTier, setCellarTargetTier] = useState<number>(3);
  const [techBranchFilter, setTechBranchFilter] = useState<string>("all");
  const [techHideUnlocked, setTechHideUnlocked] = useState<boolean>(false);
  const [manorRoomFilter, setManorRoomFilter] = useState<string>("all");
  const [ruleMasterFilter, setRuleMasterFilter] = useState<string>("all");
  const [warehouseCatFilter, setWarehouseCatFilter] = useState<string>("all");
  const [showAllMilestones, setShowAllMilestones] = useState<boolean>(false);

  const exec = async (cmd: GameCommand) => {
    await onCommand(cmd);
  };

  if (!overview) {
    return <div className="empty-hint">时代 2 庄园引擎加载中...</div>;
  }

  const silver = overview.silver_raw;
  const rep = overview.reputation;
  const energy = overview.craftsmanship_energy;
  const wf = overview.workforce;
  const pastureNode = wf.allocations.find((a) => a.node_id === "pasture");
  const breedNode = wf.allocations.find((a) => a.node_id === "livestock_breeding");
  const workshopsNode = wf.allocations.find((a) => a.node_id === "workshops");
  const cellarNode = wf.allocations.find((a) => a.node_id === "cellar");
  const kitchenNode = wf.allocations.find((a) => a.node_id === "kitchen");
  const craftsNode = wf.allocations.find((a) => a.node_id === "crafts");
  const greenhouseNode = wf.allocations.find((a) => a.node_id === "greenhouse");
  const unlockedTabs = overview.unlocked_tabs?.length
    ? overview.unlocked_tabs
    : ["trusteeship", "livestock", "warehouse"];
  const activeTab: Era2Tab =
    requestedTab === "e2_tech" || requestedTab === "e2_compendium" || unlockedTabs.includes(requestedTab)
      ? requestedTab
      : "trusteeship";

  return (
    <div className="era2-wrap">

      {activeTab === "trusteeship" && trusteeship && (
        <>
          <MicroGuideStrip
            guideKey="e2_trusteeship"
            steps={[
              { label: "农田管家已接管时代 1 地块", done: trusteeship.era1_plots_count > 0 },
              { label: "调整饲料/酒窖/集市配比", done: trusteeship.feed_ratio_pct !== 34 || trusteeship.market_sell_ratio_pct !== 33 },
              { label: "解锁任意庄园进阶产线", done: unlockedTabs.length > 3 },
            ]}
          />
          <div className="panel-grid">
          <div className="panel-card">
            <h3>
              农田托管中枢
              <HelpTip text="时代 1 的农田、垂钓与采集由农田管家 0 雇工占用接管，按以下比例向时代 2 牧场、酒窖灶台与集市输血。" />
            </h3>
            <p className="muted-line">
              托管地块数：{trusteeship.era1_plots_count} · 农田管家占用：0 雇工 · 集市折算产率：
              {trusteeship.silver_from_trusteeship_rate.toFixed(2)} 银币/s
            </p>
            <p className="muted-line">
              当前流向配比：牧场饲料 <strong>{trusteeship.feed_ratio_pct}%</strong> / 酒窖与灶台{" "}
              <strong>{trusteeship.cellar_kitchen_ratio_pct}%</strong> / 集市变现{" "}
              <strong>{trusteeship.market_sell_ratio_pct}%</strong>
              <span className="wf-delta-preview pos" style={{ marginLeft: 8 }}>
                实时试算：集市直卖约 +
                {(
                  ((trusteeship.silver_from_trusteeship_rate * trusteeship.market_sell_ratio_pct) / 100)
                ).toFixed(2)}{" "}
                银/s（每 +5% 集市配比约多变现 5% 产速）
              </span>
            </p>
            <div className="ratio-slider-row">
              <span>牧场饲料 ({trusteeship.feed_ratio_pct}%)</span>
              <input
                type="range"
                min={0}
                max={100}
                step={5}
                value={trusteeship.feed_ratio_pct}
                onChange={(e) => {
                  const feed = Number(e.target.value);
                  const cellarPct = Math.min(trusteeship.cellar_kitchen_ratio_pct, 100 - feed);
                  const marketPct = Math.max(0, 100 - feed - cellarPct);
                  void exec({
                    cmd: "set_trusteeship_ratios",
                    feed_pct: feed,
                    cellar_pct: cellarPct,
                    market_pct: marketPct,
                  });
                }}
              />
            </div>
            <div className="ratio-slider-row">
              <span>酒窖灶台 ({trusteeship.cellar_kitchen_ratio_pct}%)</span>
              <input
                type="range"
                min={0}
                max={100 - trusteeship.feed_ratio_pct}
                step={5}
                value={trusteeship.cellar_kitchen_ratio_pct}
                onChange={(e) => {
                  const cellarPct = Number(e.target.value);
                  const marketPct = Math.max(0, 100 - trusteeship.feed_ratio_pct - cellarPct);
                  void exec({
                    cmd: "set_trusteeship_ratios",
                    feed_pct: trusteeship.feed_ratio_pct,
                    cellar_pct: cellarPct,
                    market_pct: marketPct,
                  });
                }}
              />
            </div>
            <div className="action-row" style={{ marginTop: 8 }}>
              <button
                className={`btn-tiny ${trusteeship.feed_ratio_pct === 50 && trusteeship.cellar_kitchen_ratio_pct === 30 ? "active" : ""}`}
                onClick={() =>
                  void exec({
                    cmd: "set_trusteeship_ratios",
                    feed_pct: 50,
                    cellar_pct: 30,
                    market_pct: 20,
                  })
                }
              >
                均衡供料 (50/30/20)
              </button>
              <button
                className={`btn-tiny ${trusteeship.feed_ratio_pct === 70 && trusteeship.cellar_kitchen_ratio_pct === 20 ? "active" : ""}`}
                onClick={() =>
                  void exec({
                    cmd: "set_trusteeship_ratios",
                    feed_pct: 70,
                    cellar_pct: 20,
                    market_pct: 10,
                  })
                }
              >
                牧场优先 (70/20/10)
              </button>
              <button
                className={`btn-tiny ${trusteeship.feed_ratio_pct === 30 && trusteeship.cellar_kitchen_ratio_pct === 50 ? "active" : ""}`}
                onClick={() =>
                  void exec({
                    cmd: "set_trusteeship_ratios",
                    feed_pct: 30,
                    cellar_pct: 50,
                    market_pct: 20,
                  })
                }
              >
                工坊优先 (30/50/20)
              </button>
            </div>
            <div className="action-row" style={{ marginTop: 8 }}>
              <span>安全库存底线：{trusteeship.safety_stock_floor}</span>
              {[10, 20, 50].map((fl) => (
                <button
                  key={fl}
                  className={`btn-tiny ${trusteeship.safety_stock_floor === fl ? "active" : ""}`}
                  onClick={() => void exec({ cmd: "set_trusteeship_safety_floor", floor: fl })}
                >
                  设为 {fl}
                </button>
              ))}
            </div>
          </div>

          <div className="panel-card">
            <h3>
              原料缓冲池与厩肥反哺
              <HelpTip text="牧场每 10 分钟自动回流厩肥至农田托管中枢，永久锁定时代 1 地块肥力 100% 且基础产率 +30%。" />
            </h3>
            <p className="muted-line">
              牧场饲料原料池：<strong>{trusteeship.raw_feed_supply_pool}</strong> · 工坊酒窖原料池：
              <strong>{trusteeship.raw_craft_supply_pool}</strong>
            </p>
            <p className="muted-line">
              厩肥反哺状态：
              <strong>{trusteeship.manure_buff_active ? "已激活（肥力锁定 100% · 产率 +30%）" : "蓄积中"}</strong>
            </p>
            <p className="muted-line">
              下次厩肥回流倒计时：{trusteeship.manure_countdown_secs}s · 累计回流次数：
              {trusteeship.total_manure_cycles}
            </p>
          </div>
        </div>
        </>
      )}

      {activeTab === "livestock" && livestock && (
        <div className="panel-grid">
          <div style={{ gridColumn: "1 / -1" }}>
            <MicroGuideStrip
              guideKey="e2_livestock"
              steps={[
                { label: "派驻 ≥1 名牧场雇工", done: (overview.workforce.allocations.find((a) => a.node_id === "livestock")?.allocated ?? 0) > 0 || livestock.total_animal_harvests > 0 },
                { label: "收获首批畜牧物产", done: livestock.total_animal_harvests > 0 },
                { label: "扩建至 ≥2 座牧舍", done: livestock.barns.length >= 2 },
              ]}
            />
          </div>
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                牧场照料与大师帮工
                <HelpTip text="每名牧场雇工可照料 4 座牧舍并自动收牧；未照料牧舍产满 1 轮后暂停等待手动收获。聘请【牧童阿牛】不占雇工名额即可全牧场托管。" />
              </h3>
              <div className="action-row">
                {!livestock.master_aniu_unlocked ? (
                  <button
                    className="btn-tiny"
                    onClick={() => onCommand({ cmd: "unlock_master_aniu" })}
                  >
                    聘请【牧童阿牛】({livestock.master_aniu_cost} 银币 · 0占用)
                  </button>
                ) : (
                  <button
                    className="btn-tiny"
                    onClick={() => onCommand({ cmd: "toggle_master_aniu" })}
                  >
                    牧童阿牛：{livestock.master_aniu_enabled ? "托管中" : "已暂停"}
                  </button>
                )}
              </div>
            </div>
            <div className="action-row" style={{ flexWrap: "wrap", marginTop: 8 }}>
              <InPlaceWorkforceBar
                nodeId="pasture"
                label={`牧场雇工（照料 ${livestock.tended_barns_count}/${livestock.barns.length}）`}
                era="era2"
                workforce={wf}
                masterName={livestock.master_aniu_unlocked ? "牧童阿牛" : null}
                onCommand={(cmd) => exec(cmd as GameCommand)}
              />
              {livestock.can_build_new_barn && (
                <button
                  className="btn-tiny"
                  onClick={() => onCommand({ cmd: "build_or_upgrade_barn", barn_id: null, target_tier: 1 })}
                >
                  + 新建木栅栏 ({livestock.new_barn_cost} 银币)
                </button>
              )}
              {livestock.active_build_desc && (
                <span className="muted-line">
                  施工中：{livestock.active_build_desc} ({livestock.active_build_pct}%)
                </span>
              )}
            </div>
          </div>

          {livestock.barns.map((barn) => (
            <div key={barn.barn_id} className="panel-card">
              <div className="card-head-row">
                <strong>
                  牧舍 #{barn.barn_id} · {barn.tier_name} {barn.pureblood ? "🏅纯血" : ""}
                </strong>
                <span>{barn.tended ? "自动照料" : "需手动收"}</span>
              </div>
              <p className="muted-line">
                进度 {barn.progress_pct}% · 待收 {barn.ready_count} · 产出：{barn.product_name}
              </p>
              <div className="action-row" style={{ marginTop: 6 }}>
                <select
                  value={barn.species_id}
                  onChange={(e) =>
                    onCommand({
                      cmd: "assign_barn_species",
                      barn_id: barn.barn_id,
                      species_id: e.target.value,
                    })
                  }
                >
                  {livestock.species_catalog
                    .filter((s) => s.tier <= barn.tier)
                    .map((s) => (
                      <option key={s.id} value={s.id}>
                        {s.name} (Lv.{livestock.species_mastery[s.id] ?? 0})
                      </option>
                    ))}
                </select>
                <select
                  value={barn.feed_id}
                  onChange={(e) =>
                    onCommand({
                      cmd: "assign_barn_feed",
                      barn_id: barn.barn_id,
                      feed_id: e.target.value,
                    })
                  }
                >
                  {livestock.feed_catalog.map((f) => (
                    <option key={f.id} value={f.id}>
                      {f.name}
                    </option>
                  ))}
                </select>
              </div>
              <div className="action-row" style={{ marginTop: 6 }}>
                <button
                  className="btn-tiny"
                  disabled={barn.ready_count === 0}
                  title={barn.ready_count === 0 ? "暂无可收获畜牧产出" : undefined}
                  onClick={() => onCommand({ cmd: "harvest_barn", barn_id: barn.barn_id })}
                >
                  收获 ({barn.ready_count})
                </button>
                {barn.next_tier_cost != null && (
                  <button
                    className="btn-tiny"
                    onClick={() =>
                      onCommand({
                        cmd: "build_or_upgrade_barn",
                        barn_id: barn.barn_id,
                        target_tier: barn.tier + 1,
                      })
                    }
                  >
                    升级 {barn.next_tier_name} ({barn.next_tier_cost} 银币)
                  </button>
                )}
              </div>
            </div>
          ))}

          <div className="panel-card">
            <h3>
              《百兽血统谱》双亲育种
              <HelpTip text="物种熟练度达 Lv.10 后可开启双亲育种，概率突变 48 种血统词条与 48 种闪光亚种；连续 3 代紫/金词条获纯血认证（该物种永久 x2）。" />
            </h3>
            <p className="muted-line">
              词条图鉴：{livestock.traits_discovered_count}/{livestock.traits_total} · 闪光亚种：
              {livestock.shinies_discovered_count}/{livestock.shinies_total} · 纯血认证：
              {livestock.pureblood_certified.length}
            </p>
            <div className="inplace-workforce-bar" style={{ marginTop: 6 }}>
              <span>
                育种雇工：<strong>{breedNode?.allocated ?? 0}/{breedNode?.cap ?? 4}</strong>
              </span>
              <button
                className="btn-tiny"
                onClick={() =>
                  onCommand({ cmd: "allocate_era2_workforce", node_id: "livestock_breeding", delta: -1 })
                }
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() =>
                  onCommand({ cmd: "allocate_era2_workforce", node_id: "livestock_breeding", delta: 1 })
                }
              >
                +
              </button>
            </div>
            {livestock.active_breeding_species ? (
              <div className="action-row" style={{ marginTop: 8 }}>
                <span>
                  育种中：{livestock.active_breeding_species} ({livestock.active_breeding_pct}%)
                </span>
                <button
                  className="btn-tiny"
                  disabled={livestock.active_breeding_pct < 100}
                  title={livestock.active_breeding_pct < 100 ? `育种进度 ${livestock.active_breeding_pct}%，尚未完成` : undefined}
                  onClick={() => onCommand({ cmd: "claim_animal_breeding" })}
                >
                  领取幼崽
                </button>
              </div>
            ) : (
              <div className="action-row" style={{ marginTop: 8 }}>
                <select value={breedSpecies} onChange={(e) => setBreedSpecies(e.target.value)}>
                  {livestock.species_catalog.map((s) => (
                    <option key={s.id} value={s.id}>
                      {s.name} (Lv.{livestock.species_mastery[s.id] ?? 0})
                    </option>
                  ))}
                </select>
                <label style={{ fontSize: 12 }}>
                  <input
                    type="checkbox"
                    checked={useCatalyst}
                    onChange={(e) => setUseCatalyst(e.target.checked)}
                  />{" "}
                  异色催化(-30)
                </label>
                <button
                  className="btn-tiny"
                  onClick={() =>
                    onCommand({
                      cmd: "start_animal_breeding",
                      species_id: breedSpecies,
                      use_catalyst: useCatalyst,
                    })
                  }
                >
                  开启育种 (250 银币)
                </button>
              </div>
            )}
          </div>

          <div className="panel-card">
            <div className="card-head-row">
              <h3>
                牧场库存已收口至总仓
                <HelpTip text="牧场、加工坊、工艺品与温室库存已统一收口至「庄园总仓与自由市集」，支持饱和度滞销标红、自动锁留与一键卖溢出品。" />
              </h3>
              <button className="btn-tiny active" onClick={() => onTabChange("warehouse")}>
                查看庄园总仓 →
              </button>
            </div>
            <p className="muted-line">
              当前牧场/加工品共 {livestock.goods.reduce((s, g) => s + g.quantity, 0)} 件，可在总仓统一管理与变现。
            </p>
          </div>
        </div>
      )}

      {activeTab === "workshops" && workshops && (
        <div className="panel-grid">
          <div style={{ gridColumn: "1 / -1" }}>
            <MicroGuideStrip
              guideKey="e2_workshops"
              steps={[
                { label: "派驻 ≥1 名工坊雇工", done: (overview.workforce.allocations.find((a) => a.node_id === "workshops")?.allocated ?? 0) > 0 || workshops.total_batches > 0 },
                { label: "启动任意工坊队列", done: workshops.total_batches > 0 || workshops.buildings.some((b) => b.queues.some((q) => q.recipe_id)) },
                { label: "累计产出 ≥5 批初加工品", done: workshops.total_batches >= 5 },
              ]}
            />
          </div>
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                四系农副初加工坊
                <HelpTip text="石磨/榨油/乳品/腌熏 4 座作坊共 84 种配方，每条活跃队列需派驻 1 名雇工；榨油副产物油饼 100% 自动回流牧场饲料池。专注槽与熟练度可触发优良(×2)与完美(×3)暴击！" />
              </h3>
              <span className="muted-line">
                累计加工 {workshops.total_batches} 批（优良 {workshops.fine_batches} / 完美{" "}
                {workshops.perfect_batches}）· 回流油饼 {workshops.total_oil_cake_returned}
              </span>
            </div>
            <div className="inplace-workforce-bar">
              <span>
                👥 工坊雇工：<strong>{workshopsNode?.allocated ?? 0}/{workshopsNode?.cap ?? 12}</strong> · 已驱动队列{" "}
                {workshops.active_powered_queues}/{workshops.total_unlocked_queues}
              </span>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "workshops", delta: -1 })}
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "workshops", delta: 1 })}
              >
                +
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "fill_era2_workforce", node_id: "workshops" })}
              >
                满编
              </button>
            </div>
          </div>

          {workshops.buildings.map((b) => (
            <div key={b.workshop_id} className="panel-card">
              <div className="card-head-row">
                <strong>
                  {b.name} · 精通 Lv.{b.mastery_level}
                </strong>
                {b.next_queue_cost != null && (
                  <button
                    className="btn-tiny"
                    onClick={() => onCommand({ cmd: "upgrade_workshop_queues", workshop_id: b.workshop_id })}
                  >
                    +1 队列 ({b.next_queue_cost} 银币)
                  </button>
                )}
              </div>
              {b.queues.map((q) => (
                <div key={q.queue_idx} style={{ marginTop: 8, paddingTop: 6, borderTop: "1px dashed var(--border-strong)" }}>
                  <div className="action-row" style={{ justifyContent: "space-between" }}>
                    <span>
                      队列 #{q.queue_idx} · {q.progress_pct}% · {q.powered ? "运转中" : "缺雇工"}
                    </span>
                    <button
                      className="btn-tiny"
                      onClick={() =>
                        onCommand({
                          cmd: "toggle_workshop_loop",
                          workshop_id: b.workshop_id,
                          queue_idx: q.queue_idx,
                        })
                      }
                    >
                      {q.loop_enabled ? "循环中" : "已暂停"}
                    </button>
                  </div>
                  <select
                    style={{ marginTop: 4, width: "100%" }}
                    value={q.recipe_id}
                    onChange={(e) =>
                      onCommand({
                        cmd: "set_workshop_recipe",
                        workshop_id: b.workshop_id,
                        queue_idx: q.queue_idx,
                        recipe_id: e.target.value,
                      })
                    }
                  >
                    {workshops.recipes
                      .filter((r) => r.workshop === b.workshop_id)
                      .map((r) => (
                        <option key={r.id} value={r.id}>
                          {r.name} ({Math.round(r.cycle_secs)}s · {r.base_silver_price}银币)
                        </option>
                      ))}
                  </select>
                </div>
              ))}
            </div>
          ))}
        </div>
      )}

      {activeTab === "cellar" && cellar && (
        <div className="panel-grid">
          <div style={{ gridColumn: "1 / -1" }}>
            <MicroGuideStrip
              guideKey="e2_cellar"
              steps={[
                { label: "派驻 ≥1 名酒窖雇工", done: (overview.workforce.allocations.find((a) => a.node_id === "cellar")?.allocated ?? 0) > 0 || cellar.total_uncorked > 0 },
                { label: "放入 1 桶佳酿陈酿", done: cellar.slots.some((s) => s.recipe_id) || cellar.total_uncorked > 0 },
                { label: "出窖 ≥1 桶陈酿", done: cellar.total_uncorked > 0 },
              ]}
            />
          </div>
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                地下陈酿酒窖（7 阶真实时间指数复利）
                <HelpTip text="每 6 个酒桶需 1 名雇工控温，离线与挂机时间完全同步计入：0.5h(1x) → 3h(3x) → 12h(10x) → 24h(30x) → 48h(100x) → 96h(350x) → 168h(1200x)。聘请【老酿酒师】免占名额且自动分轨出窖。" />
              </h3>
              <div className="action-row">
                {!cellar.master_brewer_unlocked ? (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "unlock_master_brewer" })}>
                    聘请【老酿酒师】({cellar.master_brewer_cost} 银币 · 0占用)
                  </button>
                ) : (
                  <>
                    <button className="btn-tiny" onClick={() => onCommand({ cmd: "toggle_master_brewer" })}>
                      老酿酒师：{cellar.master_brewer_enabled ? "托管中" : "已暂停"}
                    </button>
                    <select
                      value={cellar.master_brewer_target_tier}
                      onChange={(e) =>
                        onCommand({
                          cmd: "set_master_brewer_target_tier",
                          target_tier: Number(e.target.value),
                        })
                      }
                    >
                      {[1, 2, 3, 4, 5, 6, 7].map((t) => (
                        <option key={t} value={t}>
                          自动出窖目标：{t} 阶
                        </option>
                      ))}
                    </select>
                  </>
                )}
              </div>
            </div>
            <div className="inplace-workforce-bar">
              <span>
                👥 酒窖雇工：<strong>{cellarNode?.allocated ?? 0}/{cellarNode?.cap ?? 6}</strong> · 控温上限{" "}
                {cellar.powered_slots_cap}/{cellar.slot_capacity} 槽 · 累计出窖 {cellar.total_uncorked}（孤品{" "}
                {cellar.legendary_uncorked}）
              </span>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "cellar", delta: -1 })}
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "cellar", delta: 1 })}
              >
                +
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "fill_era2_workforce", node_id: "cellar" })}
              >
                满编
              </button>
              <button className="btn-tiny" onClick={() => onCommand({ cmd: "uncork_all_ready_cellar" })}>
                一键出窖达标桶
              </button>
              {cellar.next_expand_cost != null && (
                <button
                  className="btn-tiny"
                  disabled={silver < cellar.next_expand_cost || rep < (cellar.next_expand_rep ?? 0)}
                  title={
                    silver < cellar.next_expand_cost || rep < (cellar.next_expand_rep ?? 0)
                      ? `需要银币 ${cellar.next_expand_cost} 与口碑 ≥ ${cellar.next_expand_rep ?? 0}`
                      : undefined
                  }
                  onClick={() => void exec({ cmd: "expand_cellar_slots" })}
                >
                  扩建 +6 槽 ({cellar.next_expand_cost} 银币 · 口碑≥{cellar.next_expand_rep})
                </button>
              )}
            </div>
            <div className="action-row" style={{ marginTop: 8, flexWrap: "wrap" }}>
              <select value={cellarRecipeId} onChange={(e) => setCellarRecipeId(e.target.value)}>
                {cellar.recipes.map((r) => (
                  <option key={r.id} value={r.id}>
                    {r.name} (基价 {r.base_silver_value})
                  </option>
                ))}
              </select>
              <select value={cellarBarrelId} onChange={(e) => setCellarBarrelId(e.target.value)}>
                {cellar.barrels
                  .filter((b) => cellar.unlocked_barrels.includes(b.id))
                  .map((b) => (
                    <option key={b.id} value={b.id}>
                      {b.name}
                    </option>
                  ))}
              </select>
              <select
                value={cellarTargetTier}
                onChange={(e) => setCellarTargetTier(Number(e.target.value))}
              >
                {[1, 2, 3, 4, 5, 6, 7].map((t) => (
                  <option key={t} value={t}>
                    目标 {t} 阶
                  </option>
                ))}
              </select>
              {cellar.barrels
                .filter((b) => !cellar.unlocked_barrels.includes(b.id))
                .map((b) => (
                  <button
                    key={b.id}
                    className="btn-tiny"
                    onClick={() => onCommand({ cmd: "unlock_barrel_type", barrel_id: b.id })}
                  >
                    购置 {b.name} ({b.silver_cost} 银币)
                  </button>
                ))}
            </div>
          </div>

          {cellar.slots.map((slot) => (
            <div key={slot.slot_id} className="panel-card">
              <div className="card-head-row">
                <strong>
                  槽位 #{slot.slot_id} · {slot.barrel_name}
                </strong>
                <span>{slot.powered ? "控温中" : "缺雇工"}</span>
              </div>
              {slot.recipe_name ? (
                <>
                  <p className="muted-line">
                    {slot.recipe_name} · {slot.current_tier_name}（{slot.elapsed_hours}h · {slot.value_mult}x）
                  </p>
                  <p className="muted-line">
                    预估出窖价值：<strong>{slot.estimated_silver} 银币</strong>（目标 {slot.target_tier} 阶）
                  </p>
                  <button
                    className="btn-tiny"
                    style={{ marginTop: 6 }}
                    onClick={() => onCommand({ cmd: "uncork_cellar_slot", slot_id: slot.slot_id })}
                  >
                    {slot.ready_to_uncork ? "达标出窖！" : "提前出窖"}
                  </button>
                </>
              ) : (
                <button
                  className="btn-tiny"
                  style={{ marginTop: 8 }}
                  onClick={() =>
                    onCommand({
                      cmd: "load_cellar_slot",
                      slot_id: slot.slot_id,
                      recipe_id: cellarRecipeId,
                      barrel_id: cellarBarrelId,
                      target_tier: cellarTargetTier,
                    })
                  }
                >
                  装桶入窖
                </button>
              )}
            </div>
          ))}
        </div>
      )}

      {activeTab === "kitchen" && kitchen && (
        <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                家庭灶台与料理羁绊套餐（68 道料理 · 12 套羁绊）
                <HelpTip text="可同时激活 1 杯时代 1 茶饮 + 2 道时代 2 料理；命中 12 套预设羁绊组合（如【冬日暖胃宴】）额外触发 1.6x–2.5x 隐藏乘区。聘请【灶台大厨】免占雇工且自动续餐。" />
              </h3>
              <div className="action-row">
                {!kitchen.master_chef_unlocked ? (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "unlock_master_chef" })}>
                    聘请【灶台大厨】({kitchen.master_chef_cost} 银币 · 0占用)
                  </button>
                ) : (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "toggle_master_chef" })}>
                    灶台大厨：{kitchen.master_chef_enabled ? "自动续餐中" : "已暂停"}
                  </button>
                )}
              </div>
            </div>
            <div className="inplace-workforce-bar">
              <span>
                👥 灶台雇工：<strong>{kitchenNode?.allocated ?? 0}/{kitchenNode?.cap ?? 4}</strong> · 已研发图鉴{" "}
                {kitchen.discovered_count}/68 · 当前产速加成 ×{kitchen.combined_speed_mult}
                {kitchen.active_combo_name && (
                  <strong style={{ marginLeft: 8, color: "var(--amber-600)" }}>
                    🔥 羁绊【{kitchen.active_combo_name}】×{kitchen.active_combo_mult}
                  </strong>
                )}
              </span>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "kitchen", delta: -1 })}
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "kitchen", delta: 1 })}
              >
                +
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "fill_era2_workforce", node_id: "kitchen" })}
              >
                满编
              </button>
            </div>
            <div className="action-row" style={{ marginTop: 8 }}>
              <select
                value={kitchen.selected_recipe_id}
                onChange={(e) => onCommand({ cmd: "select_kitchen_dish", dish_id: e.target.value })}
              >
                {kitchen.dishes.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name} ({Math.round(d.cook_secs)}s · 产速+{Math.round(d.speed_bonus * 100)}%)
                  </option>
                ))}
              </select>
              <span>烹饪进度：{kitchen.cook_progress_pct}%</span>
              <button className="btn-tiny" onClick={() => onCommand({ cmd: "toggle_kitchen_loop" })}>
                {kitchen.loop_cook ? "循环烹饪中" : "已暂停"}
              </button>
            </div>
          </div>

          <div className="panel-card">
            <h3>当前生效料理槽与库存</h3>
            {kitchen.active_buffs.length === 0 ? (
              <p className="muted-line">尚未享用料理（最多同时激活 2 道料理）</p>
            ) : (
              kitchen.active_buffs.map((b) => (
                <p key={b.slot} className="muted-line">
                  槽位 #{b.slot}：<strong>{b.dish_name}</strong> · 剩余 {Math.ceil(b.remaining_secs / 60)}m
                </p>
              ))
            )}
            <div style={{ marginTop: 8 }}>
              {kitchen.cooked_stock.length === 0 ? (
                <p className="muted-line">暂无成品料理库存</p>
              ) : (
                kitchen.cooked_stock.map((s) => (
                  <div key={s.dish_id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                    <span>
                      {s.name} ×{s.quantity}
                    </span>
                    <div className="action-row">
                      <button
                        className="btn-tiny"
                        onClick={() => onCommand({ cmd: "eat_kitchen_dish", slot: 1, dish_id: s.dish_id })}
                      >
                        上槽1
                      </button>
                      <button
                        className="btn-tiny"
                        onClick={() => onCommand({ cmd: "eat_kitchen_dish", slot: 2, dish_id: s.dish_id })}
                      >
                        上槽2
                      </button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>

          <div className="panel-card">
            <h3>12 套料理羁绊套餐</h3>
            {kitchen.combo_sets.map((c) => (
              <div key={c.id} className="muted-line" style={{ marginTop: 3 }}>
                <strong>{c.name}</strong>：{c.desc}
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "crafts" && crafts && (
        <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                纺织印染与木工皮具手工艺坊（非食品暴利线）
                <HelpTip text="3 条独立工艺线产出 48 种高附加值工艺品，完全绕开食品市场降价！可使用匠心催化储备的「铭刻次数」为工艺品铭刻稀有词条（售价 ×1.8）。" />
              </h3>
              <div className="action-row">
                {!crafts.master_embroiderer_unlocked ? (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "unlock_master_embroiderer" })}>
                    聘请【巧手绣娘】({crafts.master_embroiderer_cost} 银币 · 0占用)
                  </button>
                ) : (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "toggle_master_embroiderer" })}>
                    巧手绣娘：{crafts.master_embroiderer_enabled ? "托管中" : "已暂停"}
                  </button>
                )}
              </div>
            </div>
            <div className="inplace-workforce-bar">
              <span>
                👥 工艺雇工：<strong>{craftsNode?.allocated ?? 0}/{craftsNode?.cap ?? 6}</strong> · 染料加成 +
                {crafts.dye_bonus_pct}% · 铭刻次数 {crafts.engrave_charges}
              </span>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "crafts", delta: -1 })}
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "crafts", delta: 1 })}
              >
                +
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "fill_era2_workforce", node_id: "crafts" })}
              >
                满编
              </button>
              <button className="btn-tiny active" onClick={() => onTabChange("warehouse")}>
                查看庄园总仓 →
              </button>
            </div>
          </div>

          {crafts.queues.map((q) => (
            <div key={q.line_id} className="panel-card">
              <div className="card-head-row">
                <strong>{q.line_name}</strong>
                <span>{q.powered ? "制作中" : "缺雇工"}</span>
              </div>
              <p className="muted-line">
                进度 {q.progress_pct}% · 当前：{q.recipe_name}
              </p>
              <select
                style={{ marginTop: 6, width: "100%" }}
                value={q.recipe_id}
                onChange={(e) =>
                  onCommand({ cmd: "set_craft_recipe", line: q.line_id, recipe_id: e.target.value })
                }
              >
                {crafts.recipes
                  .filter((r) => r.line === q.line_id)
                  .map((r) => (
                    <option key={r.id} value={r.id}>
                      {r.name} ({Math.round(r.craft_secs)}s · {r.base_silver_price}银币)
                    </option>
                  ))}
              </select>
              <button
                className="btn-tiny"
                style={{ marginTop: 6 }}
                onClick={() => onCommand({ cmd: "toggle_craft_loop", line: q.line_id })}
              >
                {q.loop_enabled ? "循环中" : "已暂停"}
              </button>
            </div>
          ))}

          <div className="panel-card">
            <h3>16 种天然染料 ({crafts.unlocked_dyes.length}/16)</h3>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4 }}>
              {crafts.dyes.map((d) => {
                const unlocked = crafts.unlocked_dyes.includes(d.id);
                return (
                  <button
                    key={d.id}
                    className="btn-tiny"
                    disabled={unlocked}
                    title={unlocked ? "该天然染料已解锁" : undefined}
                    onClick={() => onCommand({ cmd: "unlock_natural_dye", dye_id: d.id })}
                  >
                    {d.name} {unlocked ? "✓" : `(${d.silver_cost})`}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-card">
            <div className="card-head-row">
              <h3>工艺品库存与双词条铭刻</h3>
              <button className="btn-tiny" onClick={() => onTabChange("warehouse")}>
                总仓库存 →
              </button>
            </div>
            {crafts.stock.length === 0 ? (
              <p className="muted-line">暂无工艺品成品</p>
            ) : (
              crafts.stock.map((s) => (
                <div key={s.item_id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                  <span>
                    {s.name} · 普通×{s.normal_qty} / 铭刻×{s.engraved_qty} ({s.unit_silver_price}银币)
                  </span>
                  <div className="action-row">
                    {s.normal_qty > 0 && (
                      <button
                        className="btn-tiny"
                        disabled={crafts.engrave_charges === 0}
                        title={crafts.engrave_charges === 0 ? "匠心铭刻次数为 0" : undefined}
                        onClick={() => onCommand({ cmd: "engrave_craft_good", item_id: s.item_id })}
                      >
                        铭刻
                      </button>
                    )}
                  </div>
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {activeTab === "greenhouse" && greenhouse && (
        <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                恒温玻璃温室、养蜂香氛与内部物流
                <HelpTip text="3 大温控分区种植 38 种珍品（无视四季霜冻）；养蜂每 10 分钟产出 14 种蜂品，香氛坊蒸馏 26 种精油/香水；配置最多 4 个相邻网格光环并建造内部物流（冰窖冷链升级已归位至「庄园总仓与自由市集」）。" />
              </h3>
              <div className="action-row">
                {!greenhouse.master_florist_unlocked ? (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "unlock_master_florist" })}>
                    聘请【温室花匠】({greenhouse.master_florist_cost} 银币 · 0占用)
                  </button>
                ) : (
                  <button className="btn-tiny" onClick={() => onCommand({ cmd: "toggle_master_florist" })}>
                    温室花匠：{greenhouse.master_florist_enabled ? "控温中" : "已暂停"}
                  </button>
                )}
              </div>
            </div>
            <div className="inplace-workforce-bar">
              <span>
                👥 温室雇工：<strong>{greenhouseNode?.allocated ?? 0}/{greenhouseNode?.cap ?? 6}</strong> · 库存{" "}
                {greenhouse.total_stock_count} · 物流提速 +{greenhouse.logistics_speed_pct}%
              </span>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "greenhouse", delta: -1 })}
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "greenhouse", delta: 1 })}
              >
                +
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "fill_era2_workforce", node_id: "greenhouse" })}
              >
                满编
              </button>
              <button
                className="btn-tiny"
                disabled={greenhouse.coffee_bean_count === 0}
                title={greenhouse.coffee_bean_count === 0 ? "手冲咖啡豆库存为 0" : undefined}
                onClick={() => void exec({ cmd: "drink_greenhouse_coffee" })}
              >
                ☕ 饮用手冲咖啡 (豆×{greenhouse.coffee_bean_count})
              </button>
              <button className="btn-tiny active" onClick={() => onTabChange("warehouse")}>
                查看庄园总仓 →
              </button>
            </div>
          </div>

          {greenhouse.zones.map((z) => (
            <div key={z.zone_id} className="panel-card">
              <div className="card-head-row">
                <strong>{z.zone_name}</strong>
                <span>{z.unlocked ? (z.powered ? "恒温生长中" : "缺雇工") : "未建造"}</span>
              </div>
              {!z.unlocked ? (
                <button
                  className="btn-tiny"
                  style={{ marginTop: 8 }}
                  disabled={silver < z.unlock_cost || rep < z.unlock_rep}
                  title={
                    silver < z.unlock_cost || rep < z.unlock_rep
                      ? `需要银币 ${z.unlock_cost} 与口碑 ≥ ${z.unlock_rep}`
                      : undefined
                  }
                  onClick={() => void exec({ cmd: "unlock_greenhouse_zone", zone_id: z.zone_id })}
                >
                  建造 ({z.unlock_cost} 银币 · 口碑≥{z.unlock_rep})
                </button>
              ) : (
                <>
                  <p className="muted-line">
                    种植中：{z.crop_name} · {z.progress_pct}%
                  </p>
                  <select
                    style={{ marginTop: 6, width: "100%" }}
                    value={z.crop_id}
                    onChange={(e) =>
                      onCommand({
                        cmd: "select_greenhouse_crop",
                        zone_id: z.zone_id,
                        crop_id: e.target.value,
                      })
                    }
                  >
                    {greenhouse.crops
                      .filter((c) => c.zone === z.zone_id)
                      .map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.name} ({Math.round(c.grow_secs / 60)}m · {c.base_silver_price}银币)
                        </option>
                      ))}
                  </select>
                </>
              )}
            </div>
          ))}

          <div className="panel-card">
            <h3>香氛蒸馏坊 (26 配方)</h3>
            <p className="muted-line">
              蒸馏进度 {greenhouse.distill_progress_pct}% · 累计产出 {greenhouse.total_fragrances_distilled}
            </p>
            <div className="action-row" style={{ marginTop: 6 }}>
              <select
                value={greenhouse.distill_recipe_id}
                onChange={(e) => onCommand({ cmd: "select_fragrance_recipe", recipe_id: e.target.value })}
              >
                {greenhouse.fragrances.map((f) => (
                  <option key={f.id} value={f.id}>
                    {f.name} ({Math.round(f.distill_secs / 60)}m · {f.base_silver_price}银币)
                  </option>
                ))}
              </select>
              <button className="btn-tiny" onClick={() => onCommand({ cmd: "toggle_fragrance_loop" })}>
                {greenhouse.distill_loop ? "循环中" : "已暂停"}
              </button>
            </div>
          </div>

          <div className="panel-card">
            <h3>
              庄园相邻网格光环 ({greenhouse.active_auras.length}/{greenhouse.max_active_auras})
            </h3>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4 }}>
              {greenhouse.auras.map((a) => {
                const active = greenhouse.active_auras.includes(a.id);
                return (
                  <button
                    key={a.id}
                    className="btn-tiny"
                    title={a.desc}
                    onClick={() => onCommand({ cmd: "toggle_manor_aura", aura_id: a.id })}
                  >
                    {active ? "✓ " : ""}
                    {a.name}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-card">
            <h3>8 种内部物流设施</h3>
            <p className="muted-line">
              4 阶冰窖冷链已收口至「庄园总仓与自由市集」页头；以下物流设施可降低跨工坊流转耗时至 0s。
            </p>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4, marginTop: 8 }}>
              {greenhouse.logistics.map((l) => {
                const built = greenhouse.unlocked_logistics.includes(l.id);
                return (
                  <button
                    key={l.id}
                    className="btn-tiny"
                    disabled={built || silver < l.silver_cost}
                    title={built ? "该物流设施已建造" : silver < l.silver_cost ? `银币不足（需 ${l.silver_cost} 银币）` : undefined}
                    onClick={() => void exec({ cmd: "build_logistics_facility", facility_id: l.id })}
                  >
                    {l.name} {built ? "✓" : `(${l.silver_cost})`}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>温室珍品、蜂品与香氛库存 ({greenhouse.total_stock_count})</h3>
              <button className="btn-tiny active" onClick={() => onTabChange("warehouse")}>
                前往总仓冷链变现 →
              </button>
            </div>
            <p className="muted-line">
              所有温室珍品、蜂场臻品与香氛精品均已纳入「庄园总仓与自由市集」统一核算冷链溢价与一键出售。
            </p>
          </div>
        </div>
      )}

      {activeTab === "warehouse" && warehouse && (
        <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="hmi-page-header">
              <div className="hmi-page-title">
                <span>庄园总仓与自由市集</span>
                <HelpTip text="统一聚合托管原料、牧场物产、四系加工品、酒窖陈酿、工艺品与温室蜂香；市场饱和度 ≤50% 滞销标红，开启自动锁留后不会误卖贵族单或队列所需原料。" />
              </div>
              <div className="action-row" style={{ flexWrap: "wrap" }}>
                <span className="hmi-env-pill tabular">
                  冰窖冷链：<strong>{warehouse.cold_storage_name}</strong>（生鲜 {warehouse.cold_storage_mult_pct}%）
                </span>
                {warehouse.next_cold_storage_name && warehouse.next_cold_storage_cost != null && (
                  <button
                    className="btn-tiny"
                    disabled={silver < warehouse.next_cold_storage_cost}
                    title={silver < warehouse.next_cold_storage_cost ? `银币不足（需 ${warehouse.next_cold_storage_cost} 银币）` : undefined}
                    onClick={() => void exec({ cmd: "upgrade_cold_storage" })}
                  >
                    升级 {warehouse.next_cold_storage_name} ({warehouse.next_cold_storage_cost} 银币)
                  </button>
                )}
                <label className="action-row" style={{ fontSize: 12, cursor: "pointer" }}>
                  <input
                    type="checkbox"
                    checked={warehouse.auto_lock}
                    onChange={(e) =>
                      void exec({ cmd: "set_era2_warehouse_auto_lock", enabled: e.target.checked })
                    }
                    style={{ accentColor: "var(--sage-600)" }}
                  />
                  自动锁留订单/队列原料
                </label>
                <button
                  className="btn-primary-hmi pressable tabular"
                  disabled={warehouse.overflow_sell_silver <= 0}
                  title={warehouse.overflow_sell_silver <= 0 ? "当前无非滞销溢出品可出售" : undefined}
                  onClick={() => void exec({ cmd: "sell_all_era2_overflow" })}
                >
                  一键出售非滞销溢出品（约 +{warehouse.overflow_sell_silver} 银）
                </button>
              </div>
            </div>

            <div className="filter-bar">
              {["all", "托管原料", "牧场物产", "四系加工", "酒窖陈酿", "工艺品", "温室蜂香"].map((cat) => (
                <button
                  key={cat}
                  className={`btn-tiny ${warehouseCatFilter === cat ? "active" : ""}`}
                  onClick={() => setWarehouseCatFilter(cat)}
                >
                  {cat === "all" ? `全部 (${warehouse.items.length})` : cat}
                </button>
              ))}
            </div>
          </div>

          {warehouse.items.filter((i) => warehouseCatFilter === "all" || i.category === warehouseCatFilter).length === 0 ? (
            <div className="empty-hint" style={{ gridColumn: "1 / -1" }}>
              当前分类暂无库存物品
            </div>
          ) : (
            warehouse.items
              .filter((i) => warehouseCatFilter === "all" || i.category === warehouseCatFilter)
              .map((it) => {
                const isSluggish = it.saturation_pct <= 50;
                return (
                  <div key={`${it.sell_kind}-${it.item_id}`} className="panel-card tabular">
                    <div className="card-head-row">
                      <strong>{it.name}</strong>
                      <span
                        className="btn-tiny"
                        style={{
                          background: isSluggish ? "var(--rose-50)" : "var(--bg-subtle)",
                          color: isSluggish ? "var(--rose-600)" : "var(--ink-secondary)",
                          borderColor: isSluggish ? "var(--rose-border)" : "var(--border-hairline)",
                        }}
                      >
                        {it.category}
                      </span>
                    </div>
                    <p className="muted-line">
                      库存 <strong>×{it.quantity}</strong> · 单价 {it.unit_silver_price} 银币 · 市场饱和度{" "}
                      <strong style={{ color: isSluggish ? "var(--rose-600)" : "var(--sage-600)" }}>
                        {it.saturation_pct}%
                      </strong>
                      {it.cold_chain_applied ? " · ❄ 冰鲜溢价" : ""}
                    </p>
                    <div className="card-head-row" style={{ marginTop: 4 }}>
                      <span className="muted-line" style={{ color: it.locked_for_orders ? "var(--amber-600)" : undefined }}>
                        {it.recommend_tag ?? "可随时变现"}
                      </span>
                      {(it.sell_kind === "era2_good" || it.sell_kind === "craft_normal") && (
                        <button
                          className="btn-tiny"
                          onClick={() =>
                            void exec(
                              it.sell_kind === "craft_normal"
                                ? { cmd: "sell_craft_good", item_id: it.item_id, amount: it.quantity }
                                : { cmd: "sell_era2_good", good_id: it.item_id, amount: it.quantity },
                            )
                          }
                        >
                          单品出售
                        </button>
                      )}
                    </div>
                  </div>
                );
              })
          )}
        </div>
      )}

      {activeTab === "commerce" && commerce && (
        <div className="panel-grid">
          <div style={{ gridColumn: "1 / -1" }}>
            <MicroGuideStrip
              guideKey="e2_commerce"
              steps={[
                { label: "交付 1 张日常订单", done: commerce.total_orders_completed > 0 },
                { label: "筹备贵族定制大单", done: commerce.total_noble_orders_completed > 0 },
                { label: "开启品鉴沙龙或拍卖", done: commerce.salons_completed > 0 || commerce.auctions_completed > 0 },
              ]}
            />
          </div>
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                私家订单板、品鉴沙龙与私密拍卖
                <HelpTip text="日常/加急订单每 30 分钟刷新，贵族大单提升 10 级爵位与 12 位 VIP 好感；品鉴沙龙与私密拍卖每 4 小时刷新 1 场可随时手动开启。" />
              </h3>
              <div className="action-row">
                {!commerce.master_accountant_unlocked ? (
                  <button
                    className="btn-tiny"
                    disabled={silver < commerce.master_accountant_cost}
                    title={silver < commerce.master_accountant_cost ? `银币不足（需 ${commerce.master_accountant_cost} 银币）` : undefined}
                    onClick={() => void exec({ cmd: "unlock_master_accountant" })}
                  >
                    聘请【账房先生】({commerce.master_accountant_cost} 银币 · 0占用)
                  </button>
                ) : (
                  <button className="btn-tiny" onClick={() => void exec({ cmd: "toggle_master_accountant" })}>
                    账房先生：{commerce.master_accountant_enabled ? "自动交单中" : "已暂停"}
                  </button>
                )}
              </div>
            </div>
            <p className="muted-line">
              工坊酒窖原料池：<strong>{trusteeship ? trusteeship.raw_craft_supply_pool : "-"}</strong> · 已完成日常单{" "}
              {commerce.total_orders_completed} · 贵族大单 {commerce.total_noble_orders_completed} · VIP 满好感{" "}
              {commerce.vip_maxed_count}/12
              {commerce.fame_buff_secs > 0 && (
                <strong style={{ marginLeft: 8, color: "var(--sage-600)" }}>
                  🌟 名声大噪中（订单银币 ×2 · 剩 {Math.ceil(commerce.fame_buff_secs / 60)}m）
                </strong>
              )}
            </p>
          </div>

          <div className="panel-card">
            <h3>日常与加急订单 (120+ 模板)</h3>
            {commerce.active_orders.map((o) => (
              <div key={o.order_id} className="action-row" style={{ justifyContent: "space-between", marginTop: 6 }}>
                <span>
                  {o.title} · 需 {o.req_qty} 原料 → {o.silver_reward} 银币 / +{o.rep_reward} 口碑
                </span>
                <button
                  className="btn-tiny"
                  onClick={() => void exec({ cmd: "complete_era2_order", order_id: o.order_id })}
                >
                  交付
                </button>
              </div>
            ))}
          </div>

          <div className="panel-card">
            <h3>贵族定制大单 (36 套)</h3>
            {commerce.active_noble_orders.length === 0 ? (
              <p className="muted-line">等待下轮贵族大单刷新（每 4 小时）</p>
            ) : (
              commerce.active_noble_orders.map((n) => (
                <div key={n.order_id} className="action-row" style={{ justifyContent: "space-between", marginTop: 6 }}>
                  <span>
                    [{n.tier_label}] {n.title} → {n.silver_reward} 银币 / +{n.rep_reward} 口碑
                  </span>
                  <button
                    className="btn-tiny"
                    onClick={() => void exec({ cmd: "complete_noble_order", order_id: n.order_id })}
                  >
                    交付大单
                  </button>
                </div>
              ))
            )}
          </div>

          <div className="panel-card">
            <h3>8 大主题品鉴沙龙</h3>
            <p className="muted-line">当期主题：{commerce.salon_theme_name}</p>
            <button
              className="btn-tiny"
              disabled={!commerce.salon_ready}
              title={!commerce.salon_ready ? "品鉴沙龙冷却中或条件未满足" : undefined}
              onClick={() => void exec({ cmd: "start_tasting_salon" })}
            >
              {commerce.salon_ready
                ? "开启品鉴沙龙"
                : `筹备中 (${Math.ceil(commerce.salon_countdown_secs / 60)}m)`}
            </button>
            {commerce.last_salon_result && (
              <p className="muted-line" style={{ marginTop: 6 }}>
                {commerce.last_salon_result}
              </p>
            )}
          </div>

          <div className="panel-card">
            <h3>12 类私密藏品拍卖</h3>
            <p className="muted-line">当期专场：{commerce.auction_theme_name}</p>
            <button
              className="btn-tiny"
              disabled={!commerce.auction_ready}
              title={!commerce.auction_ready ? "私人拍卖冷却中或条件未满足" : undefined}
              onClick={() => void exec({ cmd: "start_private_auction" })}
            >
              {commerce.auction_ready
                ? "开启 30 秒 AI 竞价拍卖"
                : `筹备中 (${Math.ceil(commerce.auction_countdown_secs / 60)}m)`}
            </button>
            {commerce.last_auction_log.map((line, i) => (
              <div key={i} className="muted-line" style={{ marginTop: 3 }}>
                · {line}
              </div>
            ))}
          </div>

          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <h3>12 位 VIP 常客好感 ({commerce.vip_maxed_count}/12 满级)</h3>
            <div className="seed-grid" style={{ marginTop: 6 }}>
              {commerce.vips.map((v) => (
                <div key={v.id} className="seed-chip">
                  <span>
                    {v.name}（{v.role}）
                  </span>
                  <strong>
                    Lv.{v.affinity}/10 (+{v.bonus_pct}%)
                  </strong>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {activeTab === "manor" && manor && (
        <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <h3>
              宅院 8 大房间、52 件家具与 6 位大师总管
              <HelpTip text="每 100 点居家舒适度永久提供：全雇工效率 +5%、夜间离线沙漏 +8%；凑齐 4 件同风格家具激活对应风格定向加成；6 位大师可晋升至大师总管并配置 48 条自动化规则。" />
            </h3>
            <p className="muted-line">
              居家舒适度：<strong>{manor.comfort_total}</strong>（雇工效率 +{manor.worker_bonus_pct}% · 离线沙漏 +
              {manor.flux_bonus_pct}%）· 激活风格羁绊：{manor.active_style_sets.length}/8 · 激活搭档羁绊：
              {manor.active_synergies.length}/9
            </p>
          </div>

          <div className="panel-card">
            <h3>8 大主题房间 ({manor.unlocked_rooms.length}/8)</h3>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4 }}>
              {manor.rooms.map((r) => {
                const unlocked = manor.unlocked_rooms.includes(r.id);
                return (
                  <button
                    key={r.id}
                    className="btn-tiny"
                    disabled={unlocked || silver < r.silver_cost}
                    title={unlocked ? "该庄园房间已解锁" : silver < r.silver_cost ? `银币不足（需 ${r.silver_cost} 银币）` : undefined}
                    onClick={() => void exec({ cmd: "unlock_manor_room", room_id: r.id })}
                  >
                    {r.name} {unlocked ? "✓" : `(${r.silver_cost})`}
                  </button>
                );
              })}
            </div>
            <h4 style={{ marginTop: 10 }}>功能家具陈设 ({manor.owned_furniture.length}/52)</h4>
            <div className="filter-bar">
              <button
                className={`btn-tiny ${manorRoomFilter === "all" ? "active" : ""}`}
                onClick={() => setManorRoomFilter("all")}
              >
                全部房间
              </button>
              {manor.rooms.map((r) => (
                <button
                  key={r.id}
                  className={`btn-tiny ${manorRoomFilter === r.id ? "active" : ""}`}
                  onClick={() => setManorRoomFilter(r.id)}
                >
                  {r.name}
                </button>
              ))}
            </div>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4, maxHeight: 200, overflowY: "auto" }}>
              {manor.furniture
                .filter((f) => manorRoomFilter === "all" || f.room_id === manorRoomFilter)
                .map((f) => {
                  const owned = manor.owned_furniture.includes(f.id);
                  const roomUnlocked = manor.unlocked_rooms.includes(f.room_id);
                  return (
                    <button
                      key={f.id}
                      className="btn-tiny"
                      disabled={owned || !roomUnlocked || silver < f.silver_cost}
                      title={
                        owned
                          ? "该家具已购置"
                          : !roomUnlocked
                            ? "需先解锁对应庄园房间"
                            : silver < f.silver_cost
                              ? `银币不足（需 ${f.silver_cost} 银币）`
                              : undefined
                      }
                      onClick={() => void exec({ cmd: "buy_furniture", furniture_id: f.id })}
                    >
                      {f.name} {owned ? "✓" : `(${f.silver_cost})`}
                    </button>
                  );
                })}
            </div>
          </div>

          <div className="panel-card">
            <h3>6 位大师总管晋升 & 48 条自动化规则</h3>
            {manor.masters.map((m) => (
              <div key={m.master_id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                <span>
                  {m.name} · <strong>{m.rank_label}</strong>
                </span>
                {m.next_promote_cost != null && (
                  <button
                    className="btn-tiny"
                    disabled={silver < m.next_promote_cost}
                    title={silver < m.next_promote_cost ? `银币不足（需 ${m.next_promote_cost} 银币）` : undefined}
                    onClick={() => void exec({ cmd: "promote_master", master_id: m.master_id })}
                  >
                    晋升 ({m.next_promote_cost} 银币)
                  </button>
                )}
              </div>
            ))}
            <h4 style={{ marginTop: 10 }}>自动化规则勾选 ({manor.enabled_rules.length}/48)</h4>
            <div className="filter-bar">
              <button
                className={`btn-tiny ${ruleMasterFilter === "all" ? "active" : ""}`}
                onClick={() => setRuleMasterFilter("all")}
              >
                全部大师
              </button>
              {manor.masters.map((m) => (
                <button
                  key={m.master_id}
                  className={`btn-tiny ${ruleMasterFilter === m.master_id ? "active" : ""}`}
                  onClick={() => setRuleMasterFilter(m.master_id)}
                >
                  {m.name}
                </button>
              ))}
            </div>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4, maxHeight: 180, overflowY: "auto" }}>
              {manor.rules
                .filter((r) => ruleMasterFilter === "all" || r.master_id === ruleMasterFilter)
                .map((r) => {
                  const on = manor.enabled_rules.includes(r.id);
                  return (
                    <button
                      key={r.id}
                      className={`btn-tiny ${on ? "active" : ""}`}
                      onClick={() => void exec({ cmd: "toggle_master_rule", rule_id: r.id })}
                    >
                      {on ? "✓ " : ""}
                      {r.label}
                    </button>
                  );
                })}
            </div>
          </div>

          <div className="panel-card">
            <h3>8 套风格羁绊 ({manor.active_style_sets.length}/8)</h3>
            {manor.style_sets.map((s) => {
              const active = manor.active_style_sets.includes(s.id);
              return (
                <div key={s.id} className="muted-line" style={{ marginTop: 3 }}>
                  {active ? "✅" : "○"} <strong>{s.name}</strong>：{s.bonus_desc}
                </div>
              );
            })}
          </div>

          <div className="panel-card">
            <h3>9 种大师搭档羁绊 ({manor.active_synergies.length}/9)</h3>
            {manor.partner_synergies.map((s) => {
              const active = manor.active_synergies.includes(s.id);
              return (
                <div key={s.id} className="muted-line" style={{ marginTop: 3 }}>
                  {active ? "✅" : "○"} <strong>{s.name}</strong>：{s.desc}
                </div>
              );
            })}
          </div>
        </div>
      )}

      {activeTab === "e2_tech" && techPanel && (
        <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                工艺科技与里程碑（180 科技 · 40 隐藏灵感 · 160 里程碑）
                <HelpTip text="5 大分支共 180 项工艺科技按分支前置渐进解锁，同乘区产速加法叠加，消耗庄园银币；160 项时代里程碑每条分支仅显示当前阶段，领取后自动揭示下一阶。" />
              </h3>
              <button
                className="btn-tiny"
                onClick={() => void exec({ cmd: "claim_all_era2_milestones" })}
              >
                一键领取达标里程碑 ({techPanel.claimed_milestone_count}/{techPanel.total_milestone_count})
              </button>
            </div>
            <p className="muted-line">
              已研发科技：<strong>{techPanel.unlocked_tech_count}/{techPanel.total_tech_count}</strong>（科技产速{" "}
              {techPanel.tech_speed_mult_pct}%）· 隐藏灵感：
              <strong>{techPanel.unlocked_inspirations.length}/{techPanel.inspirations.length}</strong>
            </p>
          </div>

          <div className="panel-card">
            <h3>工艺科技研发 (5 大分支 · 共 180 项)</h3>
            <UnifiedTechFilterBar
              branches={[
                { key: "all", label: "全部分支" },
                { key: "livestock", label: "畜牧育种" },
                { key: "workshops", label: "加工陈酿" },
                { key: "crafts", label: "料理工艺" },
                { key: "logistics", label: "温室冷链" },
                { key: "commerce", label: "订单拍卖" },
              ]}
              activeBranch={techBranchFilter}
              onChangeBranch={setTechBranchFilter}
              hideUnlocked={techHideUnlocked}
              onToggleHideUnlocked={setTechHideUnlocked}
            />
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4, maxHeight: 260, overflowY: "auto" }}>
              {techPanel.techs
                .filter((t) => techBranchFilter === "all" || t.branch === techBranchFilter)
                .filter((t) => !techHideUnlocked || !t.unlocked)
                .map((t) => (
                  <button
                    key={t.id}
                    className="btn-tiny"
                    disabled={t.unlocked || silver < t.silver_cost}
                    title={t.unlocked ? "该庄园科技已研发" : silver < t.silver_cost ? `银币不足（需 ${t.silver_cost} 银币）` : undefined}
                    onClick={() => void exec({ cmd: "unlock_era2_tech", tech_id: t.id })}
                  >
                    {t.name} {t.unlocked ? "✓" : `(${t.silver_cost})`}
                  </button>
                ))}
            </div>
          </div>

          <div className="panel-card">
            <div className="panel-head">
              <h3>可领取里程碑 (未领取)</h3>
              {techPanel.milestones.filter((m) => !m.claimed).length > 20 && (
                <button
                  type="button"
                  className="btn-tiny"
                  onClick={() => setShowAllMilestones((v) => !v)}
                >
                  {showAllMilestones
                    ? "收起（仅显示前 20 项）"
                    : `展开全部 (${techPanel.milestones.filter((m) => !m.claimed).length})`}
                </button>
              )}
            </div>
            <div style={{ maxHeight: 260, overflowY: "auto" }}>
              {techPanel.milestones
                .filter((m) => !m.claimed)
                .slice(0, showAllMilestones ? techPanel.milestones.length : 20)
                .map((m) => (
                  <div key={m.id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                    <span>
                      {m.title} ({m.progress}/{m.target})
                    </span>
                    <button
                      className="btn-tiny"
                      disabled={!m.claimable}
                      title={!m.claimable ? `尚未达成条件（${m.progress}/${m.target}）` : undefined}
                      onClick={() => void exec({ cmd: "claim_era2_milestone", milestone_id: m.id })}
                    >
                      领 {m.reward_silver}银币
                    </button>
                  </div>
                ))}
            </div>
          </div>

          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <h3>40 条隐藏灵感 ({techPanel.unlocked_inspirations.length}/40)</h3>
            <div className="seed-grid" style={{ maxHeight: 220, overflowY: "auto", marginTop: 6 }}>
              {techPanel.inspirations.map((ins) => {
                const got = techPanel.unlocked_inspirations.includes(ins.id);
                return (
                  <div key={ins.id} className="seed-chip" title={ins.condition_desc}>
                    <span>
                      {got ? "✅" : "○"} {ins.name}
                    </span>
                    <span className="muted-line">{got ? ins.bonus_desc : ins.condition_desc}</span>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {activeTab === "e2_compendium" && compendiumPanel && (
        <div>
          <CompendiumShell
            subView={e2CompSubView}
            onChangeSubView={setE2CompSubView}
            heirloomPanel={heirloomPanel}
            onRefreshHeirloom={onRefreshHeirloom}
            onCommand={(cmd) => exec(cmd as GameCommand)}
            compendiumLabel="线索图鉴与博览会"
            readyHeirloomBadge={heirloomPanel?.ready_to_seal_count ? `待封存 ${heirloomPanel.ready_to_seal_count}` : null}
          >
            <div className="panel-grid">
          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <div className="card-head-row">
              <h3>
                时代 2 线索图鉴、3 大试炼与【金秋庄园博览会】
                <HelpTip text="收录 508 项时代 2 图鉴（迷雾→提示→点亮）；使用 5 类时代 2 线索道具优先揭示未知条目；通关 3 大试炼并达成考核门槛即可举办【金秋庄园博览会】迈向时代 3。" />
              </h3>
              <button
                className="btn-tiny"
                disabled={!compendiumPanel.can_complete_expo || compendiumPanel.expo_completed}
                title={
                  compendiumPanel.expo_completed
                    ? "已获颁「大领主」· 时代 3 已就绪"
                    : !compendiumPanel.can_complete_expo
                      ? "尚未满足庄园博览会全部前置条件"
                      : undefined
                }
                onClick={() => void exec({ cmd: "complete_manor_expo" })}
              >
                {compendiumPanel.expo_completed
                  ? "✓ 已获颁「大领主」· 时代 3 已就绪"
                  : `举办【金秋庄园博览会】(${compendiumPanel.expo_silver_cost} 银币)`}
              </button>
            </div>
            <p className="muted-line">
              已点亮图鉴：<strong>{compendiumPanel.discovered_total}/{compendiumPanel.total_entries}</strong> · 提示中：
              {compendiumPanel.hinted_total} · 图鉴加成：{compendiumPanel.bonus_pct}%
            </p>
          </div>

          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <h3>12 类图鉴分类进度</h3>
            <div className="seed-grid" style={{ marginTop: 6 }}>
              {compendiumPanel.categories.map((cat) => (
                <div key={cat.id} className="seed-chip">
                  <span>{cat.name}</span>
                  <strong>
                    {cat.discovered}/{cat.total}
                  </strong>
                </div>
              ))}
            </div>
          </div>

          <div className="panel-card">
            <h3>5 类时代 2 线索道具</h3>
            {compendiumPanel.clues.map((c) => (
              <div key={c.id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                <span>
                  {c.name} ×{c.count}
                </span>
                <button
                  className="btn-tiny"
                  disabled={c.count === 0}
                  title={c.count === 0 ? "线索库存为 0" : undefined}
                  onClick={() => void exec({ cmd: "use_era2_clue", clue_id: c.id })}
                >
                  揭示线索
                </button>
              </div>
            ))}
          </div>

          <div className="panel-card">
            <h3>3 大时代专属试炼 & 博览会考核</h3>
            {compendiumPanel.trials.map((tr) => (
              <div key={tr.id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                <span>
                  {tr.name}（{tr.desc} · 奖励：{tr.reward_desc}）
                </span>
                <button
                  className="btn-tiny"
                  disabled={tr.completed || !tr.can_complete}
                  title={
                    tr.completed
                      ? "该试炼已通关"
                      : !tr.can_complete
                        ? "尚未满足该试炼的挑战条件"
                        : undefined
                  }
                  onClick={() => void exec({ cmd: "complete_era2_trial", trial_id: tr.id })}
                >
                  {tr.completed ? "✓ 已通关" : "挑战"}
                </button>
              </div>
            ))}
            <div style={{ marginTop: 8, paddingTop: 6, borderTop: "1px dashed var(--border-strong)" }}>
              {compendiumPanel.requirements.map((r) => (
                <div key={r.label} className="muted-line">
                  {r.met ? "✓" : "○"} {r.label}：{r.current} / {r.target}
                </div>
              ))}
            </div>
          </div>
        </div>
          </CompendiumShell>
        </div>
      )}
    </div>
  );
}
