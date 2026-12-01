import { useEffect, useRef, useState } from "react";
import {
  CellarPanelDto,
  CommandResult,
  CommercePanelDto,
  CraftsPanelDto,
  Era2CompendiumPanelDto,
  Era2OverviewPanelDto,
  Era2TechPanelDto,
  GameCommand,
  GreenhousePanelDto,
  KitchenPanelDto,
  LivestockPanelDto,
  ManorPanelDto,
  TrusteeshipPanelDto,
  WorkshopsPanelDto,
} from "./tauriBridge";

function HelpTip({ text }: { text: string }) {
  return (
    <span className="help-tip" tabIndex={0} aria-label="功能说明">
      ?
      <span className="help-tip-pop" role="tooltip">
        {text}
      </span>
    </span>
  );
}

export type Era2Tab =
  | "trusteeship"
  | "livestock"
  | "workshops"
  | "cellar"
  | "kitchen"
  | "crafts"
  | "greenhouse"
  | "commerce"
  | "manor"
  | "e2_tech"
  | "e2_compendium";

const ERA2_TAB_LABELS: { id: Era2Tab; label: string }[] = [
  { id: "trusteeship", label: "农田托管" },
  { id: "livestock", label: "牧场与百兽血统" },
  { id: "workshops", label: "四系加工坊" },
  { id: "cellar", label: "地下陈酿酒窖" },
  { id: "kitchen", label: "灶台料理与套餐" },
  { id: "crafts", label: "纺织印染与手工艺" },
  { id: "greenhouse", label: "温室蜂场与冷链物流" },
  { id: "commerce", label: "订单沙龙与拍卖" },
  { id: "manor", label: "宅院装潢" },
  { id: "e2_tech", label: "工艺科技" },
  { id: "e2_compendium", label: "线索图鉴" },
];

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
  commerce,
  manor,
  techPanel,
  compendiumPanel,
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
  commerce: CommercePanelDto | null;
  manor: ManorPanelDto | null;
  techPanel: Era2TechPanelDto | null;
  compendiumPanel: Era2CompendiumPanelDto | null;
  onCommand: (cmd: GameCommand) => Promise<CommandResult | null>;
}) {
  const [breedSpecies, setBreedSpecies] = useState<string>("free_range_chicken");
  const [useCatalyst, setUseCatalyst] = useState<boolean>(false);
  const [cellarRecipeId, setCellarRecipeId] = useState<string>("cellar_01");
  const [cellarBarrelId, setCellarBarrelId] = useState<string>("oak");
  const [cellarTargetTier, setCellarTargetTier] = useState<number>(3);
  const [techBranchFilter, setTechBranchFilter] = useState<string>("all");
  const [techHideUnlocked, setTechHideUnlocked] = useState<boolean>(false);
  const [manorRoomFilter, setManorRoomFilter] = useState<string>("all");
  const [ruleMasterFilter, setRuleMasterFilter] = useState<string>("all");
  const [toast, setToast] = useState<{ ok: boolean; text: string } | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (toastTimerRef.current !== null) {
        window.clearTimeout(toastTimerRef.current);
      }
    };
  }, []);

  const exec = async (cmd: GameCommand) => {
    const res = await onCommand(cmd);
    if (res && res.message) {
      setToast({ ok: res.ok, text: res.message });
      if (toastTimerRef.current !== null) {
        window.clearTimeout(toastTimerRef.current);
      }
      toastTimerRef.current = window.setTimeout(() => setToast(null), 3200);
    }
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
    : ["trusteeship", "livestock"];
  const activeTab: Era2Tab = unlockedTabs.includes(requestedTab) ? requestedTab : "trusteeship";
  const nextTabHint = !unlockedTabs.includes("workshops")
    ? "收获 1 次牧场物产或积累 200 银币解锁「四系加工坊」"
    : !unlockedTabs.includes("cellar")
      ? "完成 1 批次加工或拥有 2 座牧舍解锁「地下陈酿酒窖」"
      : !unlockedTabs.includes("kitchen")
        ? "出窖 1 桶陈酿或口碑达 40 解锁「灶台料理与套餐」"
        : !unlockedTabs.includes("crafts")
          ? "烹饪 1 道料理或口碑达 60 解锁「纺织印染与手工艺」"
          : !unlockedTabs.includes("greenhouse")
            ? "制作 1 件工艺品或口碑达 80 解锁「温室蜂场与冷链物流」"
            : !unlockedTabs.includes("commerce")
              ? "收获 1 次牧场物产或积累 500 银币解锁「订单沙龙与拍卖」"
              : !unlockedTabs.includes("manor")
                ? "完成 1 笔订单或 1 场拍卖解锁「宅院装潢」"
                : null;

  return (
    <div className="era2-wrap">
      {toast && (
        <div className={toast.ok ? "toast-banner" : "toast-banner err"}>
          {toast.ok ? "✓ " : "⚠ "}
          {toast.text}
        </div>
      )}
      <div className="workforce-top-strip">
        <span>
          🪙 庄园银币 <strong>{overview.silver_display}</strong> · 👑 {overview.nobility_title}（口碑 {overview.reputation}）
          <HelpTip text="时代 2 唯一通用货币为庄园银币，建造、扩建、雇工与科技均统一消耗银币；口碑由交付贵族单、品鉴与育种获得。" />
        </span>
        <span>
          👥 庄园雇工 <strong>{wf.allocated_total}/{wf.total_capacity}</strong> · 空闲 {wf.idle_count}（{wf.housing_name}）
          <HelpTip text="时代 1 农田管家 0 占用接管旧产线，原劳动力全部释放为时代 2 雇工，可扩建宿舍至 36 人。" />
        </span>
        {wf.next_housing_cost != null && (
          <button
            className="btn-tiny"
            disabled={silver < wf.next_housing_cost}
            onClick={() => void exec({ cmd: "upgrade_era2_dorm" })}
          >
            扩建宿舍 → {wf.next_housing_capacity}人 ({wf.next_housing_cost} 银币)
          </button>
        )}
        <button
          className="btn-tiny"
          disabled={wf.allocated_total === 0}
          onClick={() => void exec({ cmd: "reclaim_era2_idle_workforce" })}
        >
          一键召回
        </button>
      </div>

      <div className="workforce-top-strip">
        <span>
          ✨ 匠心催化 <strong>{overview.craftsmanship_energy}/{overview.craftsmanship_energy_max}</strong>
          {overview.workshop_overdrive_secs > 0 && (
            <strong style={{ marginLeft: 6, color: "#0a7" }}>
              超频中 {Math.ceil(overview.workshop_overdrive_secs / 60)}m
            </strong>
          )}
          <HelpTip text="专注槽 ≥80% 时每分钟凝结 2 点匠心催化（上限 150），可触发工坊超频、酒窖折跃、异色催化与工艺铭刻。" />
        </span>
        <button
          className="btn-tiny"
          disabled={energy < 25}
          onClick={() => void exec({ cmd: "era2_focus_overdrive" })}
        >
          工坊超频 (-25)
        </button>
        <button
          className="btn-tiny"
          disabled={energy < 30}
          onClick={() => void exec({ cmd: "era2_focus_cellar_warp" })}
        >
          时间折跃 (-30)
        </button>
        <button
          className="btn-tiny"
          disabled={energy < 30 || overview.breeding_shiny_catalyst_active}
          onClick={() => void exec({ cmd: "era2_focus_shiny_catalyst" })}
        >
          异色催化 (-30){overview.breeding_shiny_catalyst_active ? " ✓" : ""}
        </button>
        <button
          className="btn-tiny"
          disabled={energy < 20}
          onClick={() => void exec({ cmd: "era2_focus_craft_engrave" })}
        >
          工艺铭刻 (-20) [{overview.craft_engrave_charges}]
        </button>
      </div>

      <div className="l3-tabs">
        {ERA2_TAB_LABELS.filter((t) => unlockedTabs.includes(t.id)).map((t) => (
          <button
            key={t.id}
            className={`btn-tab ${activeTab === t.id ? "active" : ""}`}
            onClick={() => onTabChange(t.id)}
          >
            {t.label}
          </button>
        ))}
        {nextTabHint && (
          <span className="muted" style={{ fontSize: 11, alignSelf: "center", marginLeft: 6 }}>
            🔒 下项解锁：{nextTabHint}
          </span>
        )}
      </div>

      {activeTab === "trusteeship" && trusteeship && (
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
      )}

      {activeTab === "livestock" && livestock && (
        <div className="panel-grid">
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
            <div className="inplace-workforce-bar">
              <span>
                👥 牧场雇工：<strong>{pastureNode?.allocated ?? 0}/{pastureNode?.cap ?? 12}</strong> · 已照料{" "}
                {livestock.tended_barns_count}/{livestock.barns.length}（上限 {livestock.tend_capacity}）
              </span>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "pasture", delta: -1 })}
              >
                -
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "allocate_era2_workforce", node_id: "pasture", delta: 1 })}
              >
                +
              </button>
              <button
                className="btn-tiny"
                onClick={() => onCommand({ cmd: "fill_era2_workforce", node_id: "pasture" })}
              >
                满编
              </button>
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
                庄园物产与集市变现
                <HelpTip text="自由集市直接抛售同类产出受单品饱和度阶梯降价（100%→30%），后续加工与订单不受此降价影响。" />
              </h3>
              <button className="btn-tiny" onClick={() => onCommand({ cmd: "sell_all_era2_goods" })}>
                一键出售
              </button>
            </div>
            {livestock.goods.length === 0 ? (
              <p className="muted-line">暂无牧场物产库存</p>
            ) : (
              livestock.goods.map((g) => (
                <div key={g.good_id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                  <span>
                    {g.name} ×{g.quantity} · 单价 {g.unit_silver_price} 银币（市场 {g.saturation_pct}%）
                  </span>
                  <button
                    className="btn-tiny"
                    onClick={() => onCommand({ cmd: "sell_era2_good", good_id: g.good_id, amount: g.quantity })}
                  >
                    出售
                  </button>
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {activeTab === "workshops" && workshops && (
        <div className="panel-grid">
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
                <div key={q.queue_idx} style={{ marginTop: 8, paddingTop: 6, borderTop: "1px dashed #ccc" }}>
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
                  <strong style={{ marginLeft: 8, color: "#c60" }}>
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
              <button className="btn-tiny" onClick={() => onCommand({ cmd: "sell_all_craft_goods" })}>
                一键出售工艺品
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
                    onClick={() => onCommand({ cmd: "unlock_natural_dye", dye_id: d.id })}
                  >
                    {d.name} {unlocked ? "✓" : `(${d.silver_cost})`}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-card">
            <h3>工艺品库存与双词条铭刻</h3>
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
                        onClick={() => onCommand({ cmd: "engrave_craft_good", item_id: s.item_id })}
                      >
                        铭刻
                      </button>
                    )}
                    <button
                      className="btn-tiny"
                      onClick={() =>
                        onCommand({
                          cmd: "sell_craft_good",
                          item_id: s.item_id,
                          amount: s.normal_qty + s.engraved_qty,
                        })
                      }
                    >
                      出售
                    </button>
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
                恒温玻璃温室、养蜂香氛与冷链物流
                <HelpTip text="3 大温控分区种植 38 种珍品（无视四季霜冻）；养蜂每 10 分钟产出 14 种蜂品，香氛坊蒸馏 26 种精油/香水；配置最多 4 个相邻网格光环并升级冰窖冷链与内部物流。" />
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
                onClick={() => void exec({ cmd: "drink_greenhouse_coffee" })}
              >
                ☕ 饮用手冲咖啡 (豆×{greenhouse.coffee_bean_count})
              </button>
              <button
                className="btn-tiny"
                disabled={greenhouse.total_stock_count === 0}
                onClick={() => void exec({ cmd: "sell_all_greenhouse_goods" })}
              >
                冷链直售全部 ({greenhouse.cold_storage_mult_pct}%)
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
            <h3>4 阶冰窖冷链 & 8 种内部物流</h3>
            <p className="muted-line">
              当前冷链：<strong>{greenhouse.cold_storage_name}</strong>（售价 {greenhouse.cold_storage_mult_pct}%）
            </p>
            {greenhouse.next_cold_storage_cost != null && (
              <button
                className="btn-tiny"
                style={{ marginTop: 4 }}
                onClick={() => onCommand({ cmd: "upgrade_cold_storage" })}
              >
                升级 {greenhouse.next_cold_storage_name} ({greenhouse.next_cold_storage_cost} 银币)
              </button>
            )}
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4, marginTop: 8 }}>
              {greenhouse.logistics.map((l) => {
                const built = greenhouse.unlocked_logistics.includes(l.id);
                return (
                  <button
                    key={l.id}
                    className="btn-tiny"
                    disabled={built || silver < l.silver_cost}
                    onClick={() => void exec({ cmd: "build_logistics_facility", facility_id: l.id })}
                  >
                    {l.name} {built ? "✓" : `(${l.silver_cost})`}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-card" style={{ gridColumn: "1 / -1" }}>
            <h3>温室珍品、蜂品与香氛库存 ({greenhouse.total_stock_count})</h3>
            {greenhouse.stock_items.length === 0 ? (
              <p className="muted-line">暂无温室/蜂场/香氛库存</p>
            ) : (
              <div className="seed-grid" style={{ marginTop: 6 }}>
                {greenhouse.stock_items.map((item) => (
                  <div key={item.id} className="seed-chip">
                    <span>
                      [{item.category}] {item.name}
                    </span>
                    <strong>
                      ×{item.quantity} ({item.unit_silver_price}银币)
                    </strong>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      )}

      {activeTab === "commerce" && commerce && (
        <div className="panel-grid">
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
                <strong style={{ marginLeft: 8, color: "#0a7" }}>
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
                <HelpTip text="5 大分支共 180 项常规工艺科技统一消耗庄园银币；另有 40 条由特定经营行为自动触发的隐藏灵感与 160 项时代里程碑。" />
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
            <div className="filter-bar">
              {[
                { id: "all", label: "全部分支" },
                { id: "livestock", label: "畜牧育种" },
                { id: "workshops", label: "加工陈酿" },
                { id: "crafts", label: "料理工艺" },
                { id: "logistics", label: "温室冷链" },
                { id: "commerce", label: "订单拍卖" },
              ].map((b) => (
                <button
                  key={b.id}
                  className={`btn-tiny ${techBranchFilter === b.id ? "active" : ""}`}
                  onClick={() => setTechBranchFilter(b.id)}
                >
                  {b.label}
                </button>
              ))}
              <button
                className={`btn-tiny ${techHideUnlocked ? "active" : ""}`}
                onClick={() => setTechHideUnlocked((v) => !v)}
              >
                {techHideUnlocked ? "仅看未研发" : "显示全部"}
              </button>
            </div>
            <div className="action-row" style={{ flexWrap: "wrap", gap: 4, maxHeight: 260, overflowY: "auto" }}>
              {techPanel.techs
                .filter((t) => techBranchFilter === "all" || t.branch === techBranchFilter)
                .filter((t) => !techHideUnlocked || !t.unlocked)
                .map((t) => (
                  <button
                    key={t.id}
                    className="btn-tiny"
                    disabled={t.unlocked || silver < t.silver_cost}
                    onClick={() => void exec({ cmd: "unlock_era2_tech", tech_id: t.id })}
                  >
                    {t.name} {t.unlocked ? "✓" : `(${t.silver_cost})`}
                  </button>
                ))}
            </div>
          </div>

          <div className="panel-card">
            <h3>可领取里程碑 (未领取)</h3>
            <div style={{ maxHeight: 260, overflowY: "auto" }}>
              {techPanel.milestones
                .filter((m) => !m.claimed)
                .slice(0, 20)
                .map((m) => (
                  <div key={m.id} className="action-row" style={{ justifyContent: "space-between", marginTop: 4 }}>
                    <span>
                      {m.title} ({m.progress}/{m.target})
                    </span>
                    <button
                      className="btn-tiny"
                      disabled={!m.claimable}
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
                  onClick={() => void exec({ cmd: "complete_era2_trial", trial_id: tr.id })}
                >
                  {tr.completed ? "✓ 已通关" : "挑战"}
                </button>
              </div>
            ))}
            <div style={{ marginTop: 8, paddingTop: 6, borderTop: "1px dashed #ccc" }}>
              {compendiumPanel.requirements.map((r) => (
                <div key={r.label} className="muted-line">
                  {r.met ? "✓" : "○"} {r.label}：{r.current} / {r.target}
                </div>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
