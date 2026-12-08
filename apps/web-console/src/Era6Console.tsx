import { useState } from "react";
import type {
  Era6CentralBankWarehousePanelDto,
  Era6CompendiumPanelDto,
  Era6CouncilExpeditionPanelDto,
  Era6FarmUniversityPanelDto,
  Era6GridComputePanelDto,
  Era6OverviewPanelDto,
  Era6PrestigeTimelinesPanelDto,
  Era6TechPanelDto,
  Era6WondersSparkPanelDto,
  HeirloomChroniclePanelDto,
} from "./tauriBridge";
import { HelpTip } from "./components/hmi/HelpTip";
import { InPlaceWorkforceBar } from "./components/hmi/InPlaceWorkforceBar";
import { MicroGuideStrip } from "./components/hmi/MicroGuideStrip";
import { ConfirmButton } from "./components/hmi/ConfirmButton";
import { CompendiumShell } from "./components/hmi/CompendiumShell";
import { UnifiedTechFilterBar } from "./components/hmi/UnifiedTechFilterBar";

const E6_WH_CAT_LABELS: Record<string, string> = {
  all: "全部",
  food: "粮食",
  energy: "能源",
  material: "材料",
  luxury: "奇物",
};

const E6_UNIT_DOMAIN_LABELS: Record<string, string> = {
  all: "全部兵种",
  land: "陆军",
  sea: "海军",
  air: "空军",
  orbit: "轨道",
};

const E6_COVENANT_CAT_LABELS: Record<string, string> = {
  all: "全部",
  economy: "经济",
  science: "科研",
  ecology: "生态",
  military: "军备",
};

const E6_GENE_BRANCH_LABELS: Record<string, string> = {
  all: "全部分支",
  energy_compute: "能源与算力",
  bio_ecology: "生命与生态",
  finance_council: "金融与议会",
  wonders_multiverse: "奇观与多元",
};

const E6_TECH_BRANCH_LABELS: Record<string, string> = {
  all: "全部分支",
  energy_grid: "能源电网",
  compute_ai: "算力智能",
  bio_vertical: "垂直生科",
  finance_council: "金融治理",
  wonders_astro: "奇观宇航",
};

const E6_MILESTONE_CAT_LABELS: Record<string, string> = {
  all: "全部",
  credits: "信用点",
  grid: "电网",
  compute: "算力",
  farm: "农场",
  expedition: "远征",
  wonders: "奇观",
};

const E6_CLUE_LABELS: Record<string, string> = {
  clue_quantum_chip: "《量子芯片蓝图》",
  clue_gene_scroll: "《基因图谱残卷》",
  clue_central_bank: "《央行宏观密档》",
  clue_expedition_log: "《禁区科考日志》",
  clue_deep_space_cipher: "《深空异界译码》",
};

export type Era6TabId =
  | "grid_fusion"
  | "compute_scripts"
  | "vertical_farm_genetics"
  | "university_frontier"
  | "central_bank"
  | "wonders_spark"
  | "council_expedition"
  | "reincarnation_challenges"
  | "e6_tech"
  | "e6_compendium"
  | "timelines_multiverse";

interface Era6ConsoleProps {
  activeTab: Era6TabId;
  overview: Era6OverviewPanelDto | null;
  gridCompute: Era6GridComputePanelDto | null;
  bankWarehouse: Era6CentralBankWarehousePanelDto | null;
  farmUniversity: Era6FarmUniversityPanelDto | null;
  prestigeTimelines: Era6PrestigeTimelinesPanelDto | null;
  councilExpedition: Era6CouncilExpeditionPanelDto | null;
  wondersSpark: Era6WondersSparkPanelDto | null;
  tech: Era6TechPanelDto | null;
  compendium: Era6CompendiumPanelDto | null;
  heirloomPanel: HeirloomChroniclePanelDto | null;
  onRefreshHeirloom: () => void;
  onCommand: (
    cmd: Record<string, unknown>,
    floatText?: string,
    evt?: React.MouseEvent,
  ) => Promise<unknown> | void;
}

const DOCTRINES = [
  { id: "agri_utopia", name: "超级农耕乌托邦", desc: "垂直农场与碳汇加成 ×2.5" },
  { id: "commerce_federation", name: "全球商业联邦", desc: "央行复利与衍生品收益 ×2.5" },
  { id: "compute_polis", name: "极客算力城邦", desc: "全球算力 FLOPS 与脚本效率 ×2.5" },
  { id: "industrial_behemoth", name: "钢铁工业巨兽", desc: "电网出力与超导制造产率 ×2.5" },
  { id: "oceanic_civilization", name: "大航海海洋文明", desc: "自由贸易港与跨洋远征收益 ×2.5" },
  { id: "cultural_sanctuary", name: "哲学文化圣地", desc: "文化软实力与全球理事会公约效果 ×2.5" },
  { id: "iron_empire", name: "铁血军事帝国", desc: "16 大立体兵种全攻防 ×2.5" },
  { id: "science_singularity", name: "全知科研奇点", desc: "前沿矩阵与 260 项科技研发速度 ×2.5" },
];

const SUPER_CROP_CANDIDATES = [
  { id: "sc_01", name: "永生黄金麦" },
  { id: "sc_02", name: "高能光合藻" },
  { id: "sc_03", name: "零碳巨杉" },
  { id: "sc_04", name: "合成蛋白果" },
  { id: "sc_05", name: "量子兰花" },
  { id: "sc_06", name: "反重力水稻" },
];

const GENE_AFFIXES = [
  { id: "affix_golden_yield", name: "黄金丰产 (金色)" },
  { id: "affix_zero_carbon", name: "负碳固氮 (金色)" },
  { id: "affix_quantum_growth", name: "量子速熟 (金色)" },
  { id: "affix_hydroponic_max", name: "气雾极萃 (史诗)" },
  { id: "affix_full_spectrum", name: "全光谱光敏 (史诗)" },
  { id: "affix_era2_synergy", name: "佳酿料理反哺 (金色)" },
];

const SCRIPT_CONDITIONS = [
  { id: "always", label: "始终执行" },
  { id: "grid_redundancy_below:120", label: "电力冗余 < 120%" },
  { id: "net_carbon_positive", label: "净碳排 > 0" },
  { id: "cycle_is_expansion", label: "经济处于扩张期" },
  { id: "wonder_in_progress", label: "奇观/火种塔施工中" },
];

const SCRIPT_ACTIONS = [
  { id: "rebalance_grid", label: "自动调配电网负载" },
  { id: "set_rate_low_for_build", label: "降息促建" },
  { id: "set_rate_high_for_yield", label: "加息增收" },
  { id: "auto_trade_derivative", label: "自动交易衍生品" },
  { id: "boost_wonder_construction", label: "加速奇观/火种塔施工" },
  { id: "boost_sub_timelines", label: "增幅并行子时间线" },
];

const TAB_NOTABLES: Record<Era6TabId, string[]> = {
  grid_fusion: ["伏特·改 (Lv.100+)", "法拉第·改 (Lv.100+)", "特斯拉·改 (Lv.100+)", "焦耳·改 (Lv.100+)"],
  compute_scripts: ["图灵·改 (Lv.100+)", "冯诺依曼·改 (Lv.100+)", "香农·改 (Lv.100+)", "洛芙莱斯·改 (Lv.100+)"],
  vertical_farm_genetics: ["神农·改 (Lv.100+)", "贾思勰·改 (Lv.100+)", "孟德尔·改 (Lv.100+)", "袁隆平·改 (Lv.100+)"],
  university_frontier: ["亚里士多德·改 (Lv.100+)", "牛顿·改 (Lv.100+)", "爱因斯坦·改 (Lv.100+)", "居里夫人·改 (Lv.100+)"],
  central_bank: ["亚当斯密·改 (Lv.100+)", "凯恩斯·改 (Lv.100+)", "范蠡·改 (Lv.100+)", "桑弘羊·改 (Lv.100+)"],
  wonders_spark: ["鲁班·改 (Lv.100+)", "李冰·改 (Lv.100+)", "达芬奇·改 (Lv.100+)", "布鲁内莱斯基·改 (Lv.100+)"],
  council_expedition: ["张骞·改 (Lv.100+)", "郑和·改 (Lv.100+)", "孙武·改 (Lv.100+)", "蒙恬·改 (Lv.100+)"],
  reincarnation_challenges: ["司马迁·改 (Lv.100+)", "老子·改 (Lv.100+)", "柏拉图·改 (Lv.100+)", "王阳明·改 (Lv.100+)"],
  e6_tech: ["墨子·改 (Lv.100+)", "沈括·改 (Lv.100+)", "宋应星·改 (Lv.100+)", "伽利略·改 (Lv.100+)"],
  e6_compendium: ["蔡伦·改 (Lv.100+)", "毕昇·改 (Lv.100+)", "徐光启·改 (Lv.100+)", "林奈·改 (Lv.100+)"],
  timelines_multiverse: ["霍金·改 (Lv.100+)", "玻尔·改 (Lv.100+)", "麦克斯韦·改 (Lv.100+)", "拉普拉斯·改 (Lv.100+)"],
};

function NotableSlotBanner({
  tabId,
  levelCap,
}: {
  tabId: Era6TabId;
  levelCap: number;
}) {
  const notables = TAB_NOTABLES[tabId] ?? [];
  return (
    <div className="sub-card" style={{ marginBottom: 10, padding: "8px 12px" }}>
      <div className="panel-header-row" style={{ marginBottom: 4 }}>
        <strong style={{ fontSize: 12 }}>
          名士驻扎槽位（48 位名士直驻 · 线程消耗 0 · 当前等级上限 Lv.{levelCap}）
        </strong>
        <span className="pill">不占线程编制</span>
      </div>
      <div className="row-actions" style={{ flexWrap: "wrap", gap: 6 }}>
        {notables.map((n) => (
          <span key={n} className="pill" style={{ fontSize: 11 }}>
            ★ {n}
          </span>
        ))}
      </div>
    </div>
  );
}

export function Era6Console({
  activeTab,
  overview,
  gridCompute,
  bankWarehouse,
  farmUniversity,
  prestigeTimelines,
  councilExpedition,
  wondersSpark,
  tech,
  compendium,
  heirloomPanel,
  onRefreshHeirloom,
  onCommand,
}: Era6ConsoleProps) {
  const [whCategory, setWhCategory] = useState("all");
  const [derivLeverage, setDerivLeverage] = useState(2);
  const [derivMargin, setDerivMargin] = useState("500");
  const [quantDerivId, setQuantDerivId] = useState("deriv_nasdaq_tech");
  const [quantBuyPct, setQuantBuyPct] = useState("94");
  const [quantSellPct, setQuantSellPct] = useState("108");
  const [quantMarginPct, setQuantMarginPct] = useState("0");

  const [selectedCrop, setSelectedCrop] = useState(SUPER_CROP_CANDIDATES[0].id);
  const [selectedAffixes, setSelectedAffixes] = useState<string[]>([
    "affix_golden_yield",
    "affix_zero_carbon",
    "affix_quantum_growth",
    "affix_era2_synergy",
  ]);
  const [matrixFilter, setMatrixFilter] = useState("all");

  const [covenantCat, setCovenantCat] = useState("all");
  const [unitDomain, setUnitDomain] = useState("all");

  const [selectedDoctrine, setSelectedDoctrine] = useState(DOCTRINES[0].id);
  const [geneBranch, setGeneBranch] = useState("all");

  const [techBranch, setTechBranch] = useState("all");
  const [techHideUnlocked, setTechHideUnlocked] = useState(false);
  const [milestoneCat, setMilestoneCat] = useState("all");
  const [compSubView, setCompSubView] = useState<"compendium" | "heirloom">("compendium");
  const [showAllWarehouse, setShowAllWarehouse] = useState(false);
  const [showAllCovenants, setShowAllCovenants] = useState(false);
  const [showAllTechs, setShowAllTechs] = useState(false);
  const [showAllMilestones, setShowAllMilestones] = useState(false);

  const [slotConfigs, setSlotConfigs] = useState<
    Record<number, { enabled: boolean; condition: string; action: string; subroutine: string }>
  >({});

  const [timelineDoctrines, setTimelineDoctrines] = useState<Record<number, string>>({
    1: "agri_utopia",
    2: "compute_polis",
    3: "commerce_federation",
    4: "science_singularity",
  });

  if (!overview?.unlocked) {
    return (
      <div className="panel-card">
        <h3>时代 6：人类文明（未解锁）</h3>
        <p className="muted">
          需先完成时代 5【万国工业博览会与电气化跃迁】，即可按 1000:1 兑换启动全球信用点（封顶 10,000）迈入人类文明纪元。
        </p>
      </div>
    );
  }

  const wf = overview.workforce;
  const notableCap = farmUniversity?.notable_level_cap ?? 100;

  const toggleAffix = (affixId: string) => {
    setSelectedAffixes((prev) => {
      if (prev.includes(affixId)) {
        return prev.filter((id) => id !== affixId);
      }
      if (prev.length >= 6) return prev;
      return [...prev, affixId];
    });
  };

  return (
    <div className="era-console-stack">
      {/* 1. 全球电网与核聚变 */}
      {activeTab === "grid_fusion" && gridCompute && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_grid_fusion"
            steps={[
              { label: "分配全球电网线程", done: gridCompute.grid_workforce > 0 },
              { label: "建造首批清洁能源或聚变电站", done: gridCompute.total_mw > 0 },
              { label: "保持净碳排 <= 0 达成【零碳乌托邦】", done: gridCompute.zero_carbon_utopia_active },
            ]}
          />
          <NotableSlotBanner tabId="grid_fusion" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              全球电网与零碳乌托邦
              <HelpTip text="电力冗余超过 120% 触发超导加速 +50%；净碳排 <= 0 持续 10 分钟激活永久 ×2【零碳乌托邦】。时代 1 果园经济林也计入全球碳汇！" />
            </h3>
            <div className="row-actions">
              <span className="pill">
                供电 {gridCompute.total_mw.toFixed(0)} / 需求 {gridCompute.demand_mw.toFixed(0)} MW
              </span>
              <span className="pill">
                冗余 {gridCompute.redundancy_pct.toFixed(0)}%
                {gridCompute.superconduct_active ? " · 超导+50%" : ""}
              </span>
              <span className="pill">
                {gridCompute.zero_carbon_utopia_active
                  ? "零碳乌托邦 ×2 已激活"
                  : `净碳排 ${gridCompute.net_carbon_emission.toFixed(1)} (${Math.floor(
                      gridCompute.zero_carbon_streak_secs,
                    )}/${Math.floor(gridCompute.zero_carbon_target_secs)}s)`}
              </span>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_grid_energy"
            label="全球电网工程线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="grid-3" style={{ marginTop: 10 }}>
            <div className="sub-card">
              <strong>碳捕捉塔与果园碳汇</strong>
              <p className="muted">
                已建碳捕捉塔：{gridCompute.carbon_capture_towers} 座 · 时代1果园碳汇：
                {gridCompute.era1_orchard_carbon_sink.toFixed(1)}
              </p>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "build_era6_carbon_capture_tower" }, "-碳排", e)}
              >
                建造碳捕捉塔（{gridCompute.next_capture_tower_cost.toFixed(0)} 信用点）
              </button>
            </div>
            <div className="sub-card">
              <strong>传统高碳工厂电气化改造</strong>
              <p className="muted">
                已改造：{gridCompute.electrified_legacy_factories} 座 · 清洁能源占比{" "}
                {gridCompute.clean_energy_pct.toFixed(1)}%
              </p>
              <button
                className="btn-secondary"
                onClick={(e) => onCommand({ cmd: "electrify_era6_legacy_factory" }, "清洁化", e)}
              >
                电气化改造（{gridCompute.next_electrify_cost.toFixed(0)} 信用点）
              </button>
            </div>
            <div className="sub-card">
              <strong>碳排总览</strong>
              <p className="muted">
                总排放：{gridCompute.gross_carbon_emission.toFixed(1)} · 净排放：
                {gridCompute.net_carbon_emission.toFixed(1)}
              </p>
            </div>
          </div>

          <div className="grid-2" style={{ marginTop: 12 }}>
            {gridCompute.power_plants.map((plant) => (
              <div key={plant.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {plant.name} ×{plant.count}
                  </strong>
                  <span className="pill">{plant.stage}</span>
                </div>
                <p className="muted" style={{ fontSize: 12 }}>
                  +{plant.mw_per_unit} MW · 碳排 {plant.carbon_per_unit}/座 · {plant.desc}
                </p>
                <div className="row-actions">
                  {plant.unlocked ? (
                    <button
                      className="btn-primary"
                      onClick={(e) =>
                        onCommand({ cmd: "build_era6_power_plant", plant_id: plant.id }, "+MW", e)
                      }
                    >
                      建造（{plant.next_cost_credits.toFixed(0)} 信用点）
                    </button>
                  ) : (
                    <span className="muted">
                      需前置科技：{plant.requires_tech ?? "电网阶段推进"}
                    </span>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* 2. 算力中心与嵌套脚本 */}
      {activeTab === "compute_scripts" && gridCompute && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_compute_scripts"
            steps={[
              { label: "分配算力中枢线程产出 FLOPS", done: gridCompute.compute_workforce > 0 },
              { label: "至少启用 1 个 IF-THEN 脚本槽位", done: gridCompute.active_script_slots > 0 },
              { label: "升级计算中心至 2 阶以上", done: gridCompute.compute_tier >= 2 },
            ]}
          />
          <NotableSlotBanner tabId="compute_scripts" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              算力中心与 36 槽嵌套脚本台
              <HelpTip text="全球算力 FLOPS 驱动 36 槽高频脚本（最高 0.5s 轮询）、子程序嵌套与 AI 自动优化器。专注槽 >=80% 凝结的奇点脉冲可启动 20 分钟算力 ×3 量子超频。" />
            </h3>
            <div className="row-actions">
              <span className="pill">
                {gridCompute.compute_center_name} (T{gridCompute.compute_tier})
              </span>
              <span className="pill">
                FLOPS: {gridCompute.flops_display} ({gridCompute.flops_rate_display})
              </span>
              <button
                className="btn-secondary"
                onClick={(e) => onCommand({ cmd: "era6_focus_quantum_overclock" }, "超频×3", e)}
              >
                {gridCompute.quantum_overclock_remaining_secs > 0
                  ? `量子超频中 ${gridCompute.quantum_overclock_remaining_secs}s`
                  : "量子算力超频 ×3 (45 脉冲)"}
              </button>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_compute_flops"
            label="算力与脚本集群线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="sub-card" style={{ marginTop: 10 }}>
            <div className="panel-header-row">
              <div>
                <strong>计算中心扩建与 AI 优化器</strong>
                <p className="muted">
                  已解锁脚本槽位：{gridCompute.unlocked_script_slots}/36 · 活跃{" "}
                  {gridCompute.active_script_slots} · 轮询间隔{" "}
                  {gridCompute.script_poll_interval_secs.toFixed(1)}s · 累计执行{" "}
                  {gridCompute.script_total_executions} 次
                </p>
              </div>
              <div className="row-actions">
                {gridCompute.next_compute_name && gridCompute.next_compute_cost !== null && (
                  <button
                    className="btn-primary"
                    onClick={(e) => onCommand({ cmd: "upgrade_era6_compute_center" }, "算力跃迁", e)}
                  >
                    升级至 {gridCompute.next_compute_name} ({gridCompute.next_compute_cost.toFixed(0)} 信用点)
                  </button>
                )}
                {gridCompute.ai_optimizer_unlocked && (
                  <button
                    className={gridCompute.ai_optimizer_enabled ? "btn-primary" : "btn-secondary"}
                    onClick={(e) =>
                      onCommand(
                        {
                          cmd: "toggle_era6_ai_optimizer",
                          enabled: !gridCompute.ai_optimizer_enabled,
                        },
                        undefined,
                        e,
                      )
                    }
                  >
                    AI 自动优化器：{gridCompute.ai_optimizer_enabled ? "已开启" : "已关闭"}
                  </button>
                )}
              </div>
            </div>
          </div>

          <div className="grid-2" style={{ marginTop: 12 }}>
            {Array.from({ length: gridCompute.unlocked_script_slots }, (_, idx) => {
              const serverSlot = gridCompute.script_slots?.find((s) => s.slot_idx === idx);
              const cfg = slotConfigs[idx] ?? {
                enabled: serverSlot ? serverSlot.enabled : idx === 0,
                condition: serverSlot?.condition || "always",
                action: serverSlot?.action || "rebalance_grid",
                subroutine: serverSlot?.subroutine_id ?? "",
              };
              const execCount = serverSlot?.execution_count ?? 0;
              return (
                <div key={idx} className="sub-card">
                  <div className="panel-header-row">
                    <strong>脚本槽位 #{idx + 1}</strong>
                    <div className="row-actions" style={{ gap: 6 }}>
                      <span className="pill tabular" style={{ fontSize: 11 }}>
                        执行 {execCount} 次
                      </span>
                      <label style={{ fontSize: 12 }}>
                        <input
                          type="checkbox"
                          checked={cfg.enabled}
                          onChange={(e) =>
                            setSlotConfigs((prev) => ({
                              ...prev,
                              [idx]: { ...cfg, enabled: e.target.checked },
                            }))
                          }
                        />{" "}
                        启用
                      </label>
                    </div>
                  </div>
                  <div className="row-actions" style={{ flexWrap: "wrap", gap: 6, marginTop: 6 }}>
                    <select
                      value={cfg.condition}
                      onChange={(e) =>
                        setSlotConfigs((prev) => ({
                          ...prev,
                          [idx]: { ...cfg, condition: e.target.value },
                        }))
                      }
                    >
                      {SCRIPT_CONDITIONS.map((c) => (
                        <option key={c.id} value={c.id}>
                          IF {c.label}
                        </option>
                      ))}
                    </select>
                    <select
                      value={cfg.action}
                      onChange={(e) =>
                        setSlotConfigs((prev) => ({
                          ...prev,
                          [idx]: { ...cfg, action: e.target.value },
                        }))
                      }
                    >
                      {SCRIPT_ACTIONS.map((a) => (
                        <option key={a.id} value={a.id}>
                          THEN {a.label}
                        </option>
                      ))}
                    </select>
                    <select
                      value={cfg.subroutine}
                      style={{ width: 118 }}
                      onChange={(e) =>
                        setSlotConfigs((prev) => ({
                          ...prev,
                          [idx]: { ...cfg, subroutine: e.target.value },
                        }))
                      }
                    >
                      <option value="">无子程序</option>
                      {Array.from({ length: 36 }, (_, sIdx) => (
                        <option key={sIdx} value={`slot_${sIdx}`}>
                          槽位 #{sIdx}
                        </option>
                      ))}
                    </select>
                    <button
                      className="btn-secondary"
                      onClick={(e) =>
                        onCommand(
                          {
                            cmd: "configure_era6_script_slot",
                            slot_idx: idx,
                            enabled: cfg.enabled,
                            condition: cfg.condition,
                            action: cfg.action,
                            subroutine_id: cfg.subroutine.trim() || null,
                          },
                          "保存脚本",
                          e,
                        )
                      }
                    >
                      应用
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {/* 3. 基因编辑与垂直农场 */}
      {activeTab === "vertical_farm_genetics" && farmUniversity && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_vertical_farm"
            steps={[
              { label: "分配垂直生态塔线程", done: farmUniversity.farm_workforce > 0 },
              { label: "扩建垂直农场至 10 层以上", done: farmUniversity.vertical_farm_layers >= 10 },
              { label: "融合培育 1 种未来基因超级作物", done: farmUniversity.fused_super_crops_count > 0 },
            ]}
          />
          <NotableSlotBanner tabId="vertical_farm_genetics" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              100 层垂直农场与基因融合器
              <HelpTip text="每 10 层垂直生态塔触发指数跃迁并提供线程容量 +20；培育 30 种未来基因超级作物同步反哺时代 2 料理与酒窖产率 ×5。" />
            </h3>
            <div className="row-actions">
              <span className="pill">
                生态塔 {farmUniversity.vertical_farm_layers}/{farmUniversity.max_layers} 层 (T
                {farmUniversity.layer_milestone_tier})
              </span>
              <span className="pill">
                超级作物 {farmUniversity.fused_super_crops_count}/{farmUniversity.total_super_crops_count} · Era2反哺 ×
                {farmUniversity.era2_culinary_cellar_mult.toFixed(1)}
              </span>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_vertical_farm"
            label="生态塔与基因工程线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="grid-2" style={{ marginTop: 12 }}>
            <div className="sub-card">
              <strong>摩天垂直生态塔扩建</strong>
              <p className="muted">
                当前产率：{farmUniversity.vertical_farm_rate_per_sec.toFixed(1)} 信用点/s ·
                超级作物固碳：{farmUniversity.super_crop_carbon_sink.toFixed(1)}
              </p>
              {farmUniversity.next_layer_cost_credits !== null ? (
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "expand_era6_vertical_farm" }, "+1层", e)}
                >
                  扩建第 {farmUniversity.vertical_farm_layers + 1} 层（
                  {farmUniversity.next_layer_cost_credits.toFixed(0)} 信用点）
                </button>
              ) : (
                <span className="pill">已达满级 100 层</span>
              )}
            </div>

            <div className="sub-card">
              <div className="panel-header-row">
                <strong>基因编辑实验室（4–6 词条融合）</strong>
                <button
                  className="btn-secondary"
                  onClick={(e) => onCommand({ cmd: "era6_focus_gene_lossless_fusion" }, "无损融合", e)}
                >
                  无损融合保护 (40 脉冲)
                </button>
              </div>
              {farmUniversity.active_fusion ? (
                <div style={{ marginTop: 8 }}>
                  <p>
                    正在融合：<strong>{farmUniversity.active_fusion.crop_name}</strong>（
                    {Math.floor(farmUniversity.active_fusion.elapsed_secs)}/
                    {Math.floor(farmUniversity.active_fusion.duration_secs)}s）
                    {farmUniversity.active_fusion.lossless_guaranteed ? " · 100% 无损" : ""}
                  </p>
                  {farmUniversity.active_fusion.elapsed_secs >=
                    farmUniversity.active_fusion.duration_secs && (
                    <button
                      className="btn-primary"
                      onClick={(e) => onCommand({ cmd: "claim_era6_gene_fusion" }, "+超级作物", e)}
                    >
                      领取基因超级作物
                    </button>
                  )}
                </div>
              ) : (
                <div style={{ marginTop: 8 }}>
                  <div className="row-actions" style={{ marginBottom: 6 }}>
                    <select value={selectedCrop} onChange={(e) => setSelectedCrop(e.target.value)}>
                      {SUPER_CROP_CANDIDATES.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.name}
                        </option>
                      ))}
                    </select>
                    <span className="muted">已选 {selectedAffixes.length}/6 词条（需 4–6 条）</span>
                  </div>
                  <div className="row-actions" style={{ flexWrap: "wrap", gap: 6, marginBottom: 8 }}>
                    {GENE_AFFIXES.map((a) => {
                      const active = selectedAffixes.includes(a.id);
                      return (
                        <button
                          key={a.id}
                          className={active ? "btn-primary" : "btn-secondary"}
                          style={{ fontSize: 11, padding: "2px 8px" }}
                          onClick={() => toggleAffix(a.id)}
                        >
                          {a.name}
                        </button>
                      );
                    })}
                  </div>
                  <button
                    className="btn-primary"
                    disabled={selectedAffixes.length < 4}
                    title={selectedAffixes.length < 4 ? "需至少勾选 4 个基因词条后才可育种合成" : undefined}
                    onClick={(e) =>
                      onCommand(
                        {
                          cmd: "start_era6_gene_fusion",
                          crop_id: selectedCrop,
                          affix_ids: selectedAffixes,
                        },
                        "开始融合",
                        e,
                      )
                    }
                  >
                    启动基因融合
                  </button>
                </div>
              )}
            </div>
          </div>
        </div>
      )}

      {/* 4. 大学城与前沿矩阵 */}
      {activeTab === "university_frontier" && farmUniversity && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_university"
            steps={[
              { label: "分配跨学科科研线程", done: farmUniversity.research_workforce > 0 },
              { label: "启动任意前沿矩阵课题", done: farmUniversity.active_topics.length > 0 || farmUniversity.completed_topics_count > 0 },
              { label: "完成信息AI课题解锁 36 槽脚本", done: farmUniversity.info_ai_topics_completed > 0 },
            ]}
          />
          <NotableSlotBanner tabId="university_frontier" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              跨学科大学城 4 大前沿科学矩阵
              <HelpTip text="完成能源物理、生物生态、信息AI、社会宇航课题可解锁 36 槽脚本、AI 优化器，并突破 48 位名士 Lv.100 等级上限。" />
            </h3>
            <div className="row-actions">
              <span className="pill">已完成课题 {farmUniversity.completed_topics_count}</span>
              <span className="pill">信息AI课题 {farmUniversity.info_ai_topics_completed}</span>
              <span className="pill">名士上限 Lv.{farmUniversity.notable_level_cap}</span>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_frontier_sci"
            label="大学城科研线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="row-actions" style={{ marginTop: 10, gap: 6 }}>
            {[
              { id: "all", label: "全部矩阵" },
              { id: "energy_physics", label: "能源物理" },
              { id: "bio_ecology", label: "生物生态" },
              { id: "info_ai", label: "信息AI" },
              { id: "social_astro", label: "社会宇航" },
            ].map((m) => (
              <button
                key={m.id}
                className={matrixFilter === m.id ? "btn-primary" : "btn-secondary"}
                onClick={() => setMatrixFilter(m.id)}
              >
                {m.label}
              </button>
            ))}
          </div>

          <div className="grid-2" style={{ marginTop: 12 }}>
            {farmUniversity.frontier_topics
              .filter((t) => matrixFilter === "all" || t.matrix_id === matrixFilter)
              .map((t) => (
                <div key={t.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {t.name} (T{t.tier})
                    </strong>
                    <span className="pill">{t.matrix_id}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 12 }}>
                    耗时 {t.duration_secs}s · 费用 {t.cost_credits.toFixed(0)} 信用点 /{" "}
                    {t.cost_research.toFixed(0)} 科研 · 增益 {t.bonus_key} +{t.bonus_val}
                  </p>
                  {t.completed ? (
                    <span className="pill">✓ 已完成</span>
                  ) : t.active ? (
                    <span className="pill">科研中 {t.progress_pct}%</span>
                  ) : (
                    <button
                      className="btn-primary"
                      onClick={(e) =>
                        onCommand({ cmd: "start_era6_frontier_topic", topic_id: t.id }, "立项", e)
                      }
                    >
                      立项研究
                    </button>
                  )}
                </div>
              ))}
          </div>
        </div>
      )}

      {/* 5. 全球大仓与央行衍生品 */}
      {activeTab === "central_bank" && bankWarehouse && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_central_bank"
            steps={[
              { label: "调节全球央行基准利率 (0%–10%)", done: Math.abs(bankWarehouse.base_interest_rate_pct - 2.0) > 0.1 },
              { label: "开启 1 笔金融衍生品多/空头寸", done: bankWarehouse.positions.length > 0 || bankWarehouse.total_closes > 0 },
              { label: "一键卖出全球大仓溢出品", done: bankWarehouse.total_overflow_value_credits === 0 },
            ]}
          />
          <NotableSlotBanner tabId="central_bank" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              全球大仓与央行金融衍生品
              <HelpTip text="低息刺激建造与奇观提速，高息提升信用点复利。12 种经济周期轮动驱动 8 种外汇/股指衍生品波动，支持量化网格自动交易。" />
            </h3>
            <div className="row-actions">
              <span className="pill">
                周期：{bankWarehouse.current_cycle_name} ({bankWarehouse.cycle_remaining_secs}s)
              </span>
              <span className="pill">
                净盈亏：{bankWarehouse.realized_net_profit.toFixed(0)} ({bankWarehouse.profitable_closes}/
                {bankWarehouse.total_closes})
              </span>
            </div>
          </div>

          <div className="grid-2" style={{ marginTop: 10 }}>
            <div className="sub-card">
              <strong>全球央行基准利率（{bankWarehouse.base_interest_rate_pct.toFixed(1)}%）</strong>
              <p className="muted" style={{ fontSize: 12 }}>
                建造速度倍率：×{bankWarehouse.build_speed_multiplier.toFixed(2)} · 存款复利：
                {bankWarehouse.compound_rate_pct_per_min.toFixed(2)}%/min
              </p>
              <div className="row-actions" style={{ gap: 6, flexWrap: "wrap" }}>
                {[0, 1.5, 3, 5, 8, 10].map((rate) => (
                  <button
                    key={rate}
                    className={
                      Math.abs(bankWarehouse.base_interest_rate_pct - rate) < 0.1
                        ? "btn-primary"
                        : "btn-secondary"
                    }
                    onClick={(e) =>
                      onCommand({ cmd: "set_era6_interest_rate", rate_pct: rate }, `${rate}%`, e)
                    }
                  >
                    {rate}%
                  </button>
                ))}
              </div>
            </div>

            <div className="sub-card">
              <div className="panel-header-row">
                <strong>全球大仓（溢出可卖 {bankWarehouse.total_overflow_value_credits.toFixed(0)} 信用点）</strong>
                <button
                  className="btn-secondary"
                  onClick={(e) =>
                    onCommand(
                      {
                        cmd: "set_era6_warehouse_auto_lock",
                        enabled: !bankWarehouse.auto_lock_materials,
                      },
                      undefined,
                      e,
                    )
                  }
                >
                  自动锁留：{bankWarehouse.auto_lock_materials ? "开" : "关"}
                </button>
              </div>
              <div className="row-actions" style={{ marginTop: 8, justifyContent: "space-between" }}>
                <div className="row-actions" style={{ gap: 4 }}>
                  {["all", "food", "energy", "material", "luxury"].map((cat) => (
                    <button
                      key={cat}
                      className={whCategory === cat ? "btn-primary" : "btn-secondary"}
                      style={{ fontSize: 11, padding: "2px 8px" }}
                      onClick={() => setWhCategory(cat)}
                    >
                      {E6_WH_CAT_LABELS[cat] ?? cat}
                    </button>
                  ))}
                </div>
                <button
                  className="btn-primary"
                  disabled={bankWarehouse.commerce_blocked_by_challenge}
                  title={bankWarehouse.commerce_blocked_by_challenge ? "当前挑战限制：禁止商业贸易" : undefined}
                  onClick={(e) => onCommand({ cmd: "sell_all_era6_overflow" }, "+信用点", e)}
                >
                  一键卖溢出品
                </button>
              </div>
            </div>
          </div>

          {bankWarehouse.warehouse_items.filter((it) => whCategory === "all" || it.category === whCategory).length > 12 && (
            <div style={{ marginTop: 8 }}>
              <button
                type="button"
                className="btn-secondary"
                onClick={() => setShowAllWarehouse((v) => !v)}
              >
                {showAllWarehouse
                  ? "收起商品（仅显示前 12 项）"
                  : `展开全部商品 (${bankWarehouse.warehouse_items.filter((it) => whCategory === "all" || it.category === whCategory).length})`}
              </button>
            </div>
          )}
          <div className="grid-3" style={{ marginTop: 10 }}>
            {bankWarehouse.warehouse_items
              .filter((it) => whCategory === "all" || it.category === whCategory)
              .slice(0, showAllWarehouse ? bankWarehouse.warehouse_items.length : 12)
              .map((it) => (
                <div key={it.item_id} className="sub-card" style={{ padding: "6px 10px" }}>
                  <div className="panel-header-row">
                    <strong>{it.name}</strong>
                    <span className="pill">
                      {it.quantity} (可卖 {it.sellable_qty})
                    </span>
                  </div>
                  <p className="muted" style={{ fontSize: 11 }}>
                    单价 {it.unit_price_credits.toFixed(1)} · 饱和度 {it.saturation_pct}%
                    {it.sluggish ? " · 滞销" : ""}
                  </p>
                </div>
              ))}
          </div>

          <h4 style={{ marginTop: 14 }}>外汇与股指衍生品交易台</h4>
          <div className="row-actions" style={{ marginBottom: 8, gap: 8 }}>
            <label>
              保证金：
              <input
                type="number"
                value={derivMargin}
                onChange={(e) => setDerivMargin(e.target.value)}
                style={{ width: 90, marginLeft: 4 }}
              />
            </label>
            <label>
              杠杆：
              <select
                value={derivLeverage}
                onChange={(e) => setDerivLeverage(Number(e.target.value))}
                style={{ marginLeft: 4 }}
              >
                {[1, 2, 3, 5, 10].map((lv) => (
                  <option key={lv} value={lv}>
                    {lv}x
                  </option>
                ))}
              </select>
            </label>
          </div>
          <div className="grid-2">
            {bankWarehouse.derivatives.map((d) => (
              <div key={d.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>{d.name}</strong>
                  <span className="pill">
                    现价 {d.current_price.toFixed(2)} (基准 {d.base_price.toFixed(2)})
                  </span>
                </div>
                <p className="muted" style={{ fontSize: 12 }}>
                  周期亲和：{d.cycle_affinity} · 最大杠杆 {d.max_leverage}x
                </p>
                <div className="row-actions">
                  <button
                    className="btn-primary"
                    disabled={bankWarehouse.commerce_blocked_by_challenge}
                    title={bankWarehouse.commerce_blocked_by_challenge ? "当前挑战限制：禁止衍生品交易" : undefined}
                    onClick={(e) =>
                      onCommand(
                        {
                          cmd: "open_era6_derivative",
                          derivative_id: d.id,
                          is_long: true,
                          leverage: Math.min(derivLeverage, d.max_leverage),
                          margin_credits: Number(derivMargin) || 500,
                          take_profit_pct: 20,
                          stop_loss_pct: 15,
                        },
                        "开多",
                        e,
                      )
                    }
                  >
                    做多
                  </button>
                  <button
                    className="btn-secondary"
                    disabled={bankWarehouse.commerce_blocked_by_challenge}
                    title={bankWarehouse.commerce_blocked_by_challenge ? "当前挑战限制：禁止衍生品交易" : undefined}
                    onClick={(e) =>
                      onCommand(
                        {
                          cmd: "open_era6_derivative",
                          derivative_id: d.id,
                          is_long: false,
                          leverage: Math.min(derivLeverage, d.max_leverage),
                          margin_credits: Number(derivMargin) || 500,
                          take_profit_pct: 20,
                          stop_loss_pct: 15,
                        },
                        "开空",
                        e,
                      )
                    }
                  >
                    做空
                  </button>
                </div>
              </div>
            ))}
          </div>

          {bankWarehouse.positions.length > 0 && (
            <div style={{ marginTop: 10 }}>
              <strong>当前持仓（{bankWarehouse.positions.length}）</strong>
              <div className="grid-2" style={{ marginTop: 6 }}>
                {bankWarehouse.positions.map((pos) => (
                  <div key={pos.id} className="sub-card">
                    <div className="panel-header-row">
                      <span>
                        {pos.derivative_name} · {pos.is_long ? "多" : "空"} {pos.leverage}x
                      </span>
                      <span className="pill">
                        浮盈 {pos.unrealized_pnl >= 0 ? "+" : ""}
                        {pos.unrealized_pnl.toFixed(1)}
                      </span>
                    </div>
                    <ConfirmButton
                      className="btn-secondary"
                      confirmText="再次点击平仓？"
                      onConfirm={(e) =>
                        onCommand({ cmd: "close_era6_derivative", position_id: pos.id }, "平仓", e)
                      }
                    >
                      市价平仓
                    </ConfirmButton>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="sub-card" style={{ marginTop: 10 }}>
            <div className="panel-header-row">
              <strong>量化网格自动交易规则</strong>
              <span className="pill">
                {bankWarehouse.quant_rule.enabled ? "运行中" : "已停用"}
              </span>
            </div>
            <div className="row-actions" style={{ gap: 6, flexWrap: "wrap", marginTop: 6 }}>
              <select value={quantDerivId} onChange={(e) => setQuantDerivId(e.target.value)}>
                {bankWarehouse.derivatives.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name}
                  </option>
                ))}
              </select>
              <label>
                低买%:
                <input
                  type="number"
                  value={quantBuyPct}
                  onChange={(e) => setQuantBuyPct(e.target.value)}
                  style={{ width: 56 }}
                />
              </label>
              <label>
                高卖%:
                <input
                  type="number"
                  value={quantSellPct}
                  onChange={(e) => setQuantSellPct(e.target.value)}
                  style={{ width: 56 }}
                />
              </label>
              <label title="按流动信用点百分比下单（上限 5%，填 0 则使用固定保证金）">
                信用点%(≤5):
                <input
                  type="number"
                  min={0}
                  max={5}
                  step={0.5}
                  value={quantMarginPct}
                  onChange={(e) => setQuantMarginPct(e.target.value)}
                  style={{ width: 56 }}
                />
              </label>
              <button
                className="btn-primary"
                onClick={(e) => {
                  const pctVal = Number(quantMarginPct);
                  onCommand(
                    {
                      cmd: "set_era6_quant_rule",
                      enabled: !bankWarehouse.quant_rule.enabled,
                      derivative_id: quantDerivId,
                      buy_below_pct: Number(quantBuyPct) || 94,
                      sell_above_pct: Number(quantSellPct) || 108,
                      margin_per_trade: Number(derivMargin) || 500,
                      leverage: derivLeverage,
                      margin_pct_of_credits: pctVal > 0 ? Math.min(5, pctVal) : null,
                    },
                    "量化规则",
                    e,
                  );
                }}
              >
                {bankWarehouse.quant_rule.enabled ? "停用量化规则" : "启用量化规则"}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* 6. 全球理事会与禁区远征 */}
      {activeTab === "council_expedition" && councilExpedition && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_council"
            steps={[
              { label: "通过并激活 1 项全球公约", done: councilExpedition.active_covenants_count > 0 },
              { label: "编组立体防卫军并分配线程", done: councilExpedition.total_combat_power > 0 },
              { label: "推进禁区远征突破第 10 关", done: councilExpedition.max_stage_cleared >= 10 },
            ]}
          />
          <NotableSlotBanner tabId="council_expedition" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              联合国全球理事会与 150 关禁区远征
              <HelpTip text="文化软实力与信用点强推 60 项全球公约（10/+2 槽位）；16 种海陆空立体防卫军自动推进 150 关禁区（战败无损返航），第 150 关首通掉落【多元宇宙完整坐标】。" />
            </h3>
            <div className="row-actions">
              <span className="pill">
                公约槽 {councilExpedition.active_covenants_count}/{councilExpedition.covenant_slots_max}
              </span>
              <span className="pill">
                远征 {councilExpedition.max_stage_cleared}/{councilExpedition.total_stages} 关 (
                {councilExpedition.expedition_progress_pct}%)
              </span>
              <span className="pill">
                {councilExpedition.has_multiverse_full_coords
                  ? "✓ 已获多元宇宙完整坐标"
                  : `总战力 ${councilExpedition.total_combat_power}`}
              </span>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_defense_corps"
            label="立体防卫军后勤线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="sub-card" style={{ marginTop: 10 }}>
            <div className="panel-header-row">
              <strong>禁区立体远征指挥台</strong>
              <div className="row-actions">
                <button
                  className={councilExpedition.expedition_push_enabled ? "btn-primary" : "btn-secondary"}
                  onClick={(e) =>
                    onCommand(
                      {
                        cmd: "toggle_era6_expedition_push",
                        enabled: !councilExpedition.expedition_push_enabled,
                      },
                      undefined,
                      e,
                    )
                  }
                >
                  {councilExpedition.expedition_push_enabled ? "自动推关中" : "启动自动推关"}
                </button>
                <button
                  className="btn-secondary"
                  onClick={(e) => onCommand({ cmd: "era6_focus_orbital_strike" }, "轨道打击", e)}
                >
                  {councilExpedition.orbital_strike_active
                    ? "轨道打击 +75% 生效中"
                    : "禁区轨道打击 (40 脉冲)"}
                </button>
                <button
                  className="btn-primary"
                  disabled={councilExpedition.pending_reward_credits <= 0}
                  title={councilExpedition.pending_reward_credits <= 0 ? "暂无可领取的远征战利品" : undefined}
                  onClick={(e) =>
                    onCommand({ cmd: "collect_era6_expedition_rewards" }, "+战利品", e)
                  }
                >
                  领取战利品 ({councilExpedition.pending_reward_credits.toFixed(0)})
                </button>
              </div>
            </div>
            {councilExpedition.next_stage_required_power !== null && (
              <p className="muted" style={{ fontSize: 12, marginTop: 4 }}>
                下一关建议战力：{councilExpedition.next_stage_required_power}
                {councilExpedition.last_battle_retreated ? " · 上轮遭遇强敌已无损返航修复" : ""}
              </p>
            )}
          </div>

          <div className="row-actions" style={{ marginTop: 10, gap: 6 }}>
            {["all", "land", "sea", "air", "orbit"].map((dom) => (
              <button
                key={dom}
                className={unitDomain === dom ? "btn-primary" : "btn-secondary"}
                onClick={() => setUnitDomain(dom)}
              >
                {E6_UNIT_DOMAIN_LABELS[dom] ?? dom}
              </button>
            ))}
          </div>
          <div className="grid-3" style={{ marginTop: 8 }}>
            {councilExpedition.units
              .filter((u) => unitDomain === "all" || u.domain === unitDomain)
              .map((u) => (
                <div key={u.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {u.name} ×{u.count}
                    </strong>
                    <span className="pill">{u.domain}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 11 }}>
                    攻 {u.attack} / 防 {u.defense}
                  </p>
                  <button
                    className="btn-primary"
                    onClick={(e) =>
                      onCommand({ cmd: "recruit_era6_defense_unit", unit_id: u.id }, "+兵种", e)
                    }
                  >
                    编组 ({u.cost_credits.toFixed(0)} 信用点)
                  </button>
                </div>
              ))}
          </div>

          <h4 style={{ marginTop: 14 }}>联合国全球公约（60 项）</h4>
          <div className="row-actions" style={{ gap: 6, marginBottom: 8 }}>
            {["all", "economy", "science", "ecology", "military"].map((cat) => (
              <button
                key={cat}
                className={covenantCat === cat ? "btn-primary" : "btn-secondary"}
                onClick={() => setCovenantCat(cat)}
              >
                {E6_COVENANT_CAT_LABELS[cat] ?? cat}
              </button>
            ))}
          </div>
          {councilExpedition.covenants.filter((c) => covenantCat === "all" || c.category === covenantCat).length > 20 && (
            <div style={{ marginBottom: 8 }}>
              <button
                type="button"
                className="btn-secondary"
                onClick={() => setShowAllCovenants((v) => !v)}
              >
                {showAllCovenants
                  ? "收起协约（仅显示前 20 项）"
                  : `展开全部协约 (${councilExpedition.covenants.filter((c) => covenantCat === "all" || c.category === covenantCat).length})`}
              </button>
            </div>
          )}
          <div className="grid-2">
            {councilExpedition.covenants
              .filter((c) => covenantCat === "all" || c.category === covenantCat)
              .slice(0, showAllCovenants ? councilExpedition.covenants.length : 20)
              .map((c) => (
                <div key={c.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{c.name}</strong>
                    <span className="pill">{c.category}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 11 }}>
                    {c.bonus_key} +{c.bonus_val} · 软实力 {c.soft_power_cost} / 信用点{" "}
                    {c.credits_cost.toFixed(0)}
                  </p>
                  {c.unlocked ? (
                    <button
                      className={c.active ? "btn-primary" : "btn-secondary"}
                      onClick={(e) =>
                        onCommand(
                          { cmd: "equip_era6_covenant", covenant_id: c.id, equip: !c.active },
                          undefined,
                          e,
                        )
                      }
                    >
                      {c.active ? "生效中（点击卸下）" : "激活公约"}
                    </button>
                  ) : (
                    <button
                      className="btn-primary"
                      onClick={(e) =>
                        onCommand({ cmd: "pass_era6_covenant", covenant_id: c.id }, "通过公约", e)
                      }
                    >
                      全票通过
                    </button>
                  )}
                </div>
              ))}
          </div>
        </div>
      )}

      {/* 7. 世界奇观与火种塔 */}
      {activeTab === "wonders_spark" && wondersSpark && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_wonders"
            steps={[
              { label: "分配奇观工程线程", done: wondersSpark.eng_workforce > 0 },
              { label: "动工至少 1 座时代 6 世界奇观", done: wondersSpark.wonders.some((w) => w.completed_stages > 0 || w.in_progress) },
              { label: "动工【文明火种塔】并破译多元宇宙坐标", done: wondersSpark.spark_tower_stage > 0 || wondersSpark.spark_tower_in_progress },
            ]}
          />
          <NotableSlotBanner tabId="wonders_spark" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              世界奇观群与 12 阶段【文明火种塔】
              <HelpTip text="完成中阶 3 座奇观、终阶 3 座奇观与 12 阶段文明火种塔，收集深空射电信号破译修仙/魔法/机甲/科幻四大多元宇宙坐标。" />
            </h3>
            <div className="row-actions">
              <label
                className="pill"
                style={{ cursor: "pointer", userSelect: "none" }}
                title="信用点充足时自动扣费动工下一阶段奇观或火种塔"
              >
                <input
                  type="checkbox"
                  checked={Boolean(wondersSpark.auto_continue_wonders)}
                  onChange={(e) =>
                    onCommand(
                      { cmd: "toggle_era6_auto_continue_wonders", enabled: e.target.checked },
                      e.target.checked ? "自动续建已开启" : "自动续建已关闭",
                    )
                  }
                  style={{ accentColor: "var(--sage-600)" }}
                />
                <span>自动续建下一阶段</span>
              </label>
              <span className="pill">
                奇点冲榜：{wondersSpark.singularity_rank_score.toFixed(0)}
              </span>
              <span className="pill">异界信号：{wondersSpark.captured_signals}</span>
              <button
                className="btn-secondary"
                onClick={(e) => onCommand({ cmd: "era6_focus_synchronous_warp" }, "+3h折跃", e)}
              >
                同步折跃 +3h (50 脉冲)
              </button>
              <button
                className="btn-secondary"
                onClick={(e) => onCommand({ cmd: "era6_focus_decode_signal" }, "+信号", e)}
              >
                信号秒译 (40 脉冲)
              </button>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_wonders_eng"
            label="奇观与火种塔工程线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="sub-card" style={{ marginTop: 10 }}>
            <div className="panel-header-row">
              <strong>
                终极奇观【文明火种塔 / 奇点观测站】（{wondersSpark.spark_tower_stage}/
                {wondersSpark.spark_tower_total_stages} 阶段）
              </strong>
              <span className="pill">
                {wondersSpark.spark_tower_in_progress
                  ? `施工中 ${wondersSpark.spark_tower_progress_pct.toFixed(0)}%`
                  : wondersSpark.spark_tower_stage >= wondersSpark.spark_tower_total_stages
                    ? "已封顶"
                    : "待动工"}
              </span>
            </div>
            {(wondersSpark.next_stage_cost_credits ?? wondersSpark.spark_tower_next_cost) !== null &&
              !wondersSpark.spark_tower_in_progress && (
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "start_era6_spark_tower_stage" }, "动工火种塔", e)}
                >
                  动工第 {wondersSpark.spark_tower_stage + 1} 阶段（路线 A 阶梯造价{" "}
                  {(
                    wondersSpark.next_stage_cost_credits ??
                    wondersSpark.spark_tower_next_cost ??
                    0
                  ).toExponential(2)}{" "}
                  信用点）
                </button>
              )}
            {wondersSpark.spark_tower_stage >= wondersSpark.spark_tower_total_stages && (
              <button
                className="btn-primary"
                style={{ marginLeft: 8 }}
                onClick={(e) => onCommand({ cmd: "complete_era6_spark_endgame" }, "多元宇宙跃迁!", e)}
              >
                激活第二阶段【多元宇宙跃迁】
              </button>
            )}
          </div>

          <div className="grid-2" style={{ marginTop: 12 }}>
            {wondersSpark.wonders.map((w) => (
              <div key={w.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {w.name} ({w.completed_stages}/{w.total_stages})
                  </strong>
                  <span className="pill">{w.tier_group}</span>
                </div>
                <p className="muted" style={{ fontSize: 12 }}>
                  {w.effect_desc}
                </p>
                {w.in_progress ? (
                  <span className="pill">施工中 {w.stage_progress_pct.toFixed(0)}%</span>
                ) : w.locked_by_gate ? (
                  <span className="muted">需先激活终阶奇观前置门控</span>
                ) : w.next_stage_cost !== null ? (
                  <button
                    className="btn-primary"
                    onClick={(e) =>
                      onCommand({ cmd: "start_era6_wonder_stage", wonder_id: w.id }, "动工奇观", e)
                    }
                  >
                    建造第 {w.completed_stages + 1} 阶段 ({w.next_stage_cost.toFixed(0)} 信用点)
                  </button>
                ) : (
                  <span className="pill">✓ 已竣工</span>
                )}
              </div>
            ))}
          </div>

          <h4 style={{ marginTop: 14 }}>第二阶段多元宇宙四坐标破译</h4>
          <div className="grid-2">
            {wondersSpark.coordinates.map((coord) => (
              <div key={coord.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>{coord.name}</strong>
                  <span className="pill">{coord.expansion_tag}</span>
                </div>
                <p className="muted" style={{ fontSize: 12 }}>
                  {coord.preview_desc} · 需信号 {coord.signal_count_req} / 脉冲 {coord.decode_pulse_cost}
                </p>
                {coord.decoded ? (
                  <span className="pill">✓ 坐标已破译</span>
                ) : (
                  <button
                    className="btn-primary"
                    onClick={(e) =>
                      onCommand(
                        { cmd: "decode_era6_multiverse_coord", coord_id: coord.id },
                        "破译坐标",
                        e,
                      )
                    }
                  >
                    破译坐标
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* 8. 文明重演与星级挑战 */}
      {activeTab === "reincarnation_challenges" && prestigeTimelines && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_reincarnation"
            steps={[
              { label: "点亮 1 个文明基因树节点", done: prestigeTimelines.gene_tree.some((n) => n.level > 0) },
              { label: "勾选 1 项星级限制挑战", done: prestigeTimelines.active_challenges.length > 0 || prestigeTimelines.total_challenge_stars > 0 },
              { label: "完成首次二层重演【文明纪元重演】", done: prestigeTimelines.reincarnation_count > 0 },
            ]}
          />
          <NotableSlotBanner tabId="reincarnation_challenges" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              二层转生【文明纪元重演】与 6 大星级挑战
              <HelpTip text="重演将重置时代 1–5 常规进度与一层传承，永久保留 8 座奇观蓝图、挑战勋章、全图鉴、《百草/百兽基因库》、名士资格、60 节点文明基因树与 24 席传家宝。" />
            </h3>
            <div className="row-actions">
              <span className="pill">重演次数 {prestigeTimelines.reincarnation_count}</span>
              <span className="pill">
                可用基因 {prestigeTimelines.available_genes} (预估 +{prestigeTimelines.preview_genes})
              </span>
              <span className="pill">挑战总星数 {prestigeTimelines.total_challenge_stars}★</span>
            </div>
          </div>

          <div className="sub-card" style={{ marginTop: 10 }}>
            <div className="panel-header-row">
              <strong>选择流派并执行二层文明重演</strong>
              <span className="muted">
                当前流派：{prestigeTimelines.active_doctrine_id ?? "初始标准纪元"}
              </span>
            </div>
            <div className="row-actions" style={{ marginTop: 8, gap: 8 }}>
              <select
                value={selectedDoctrine}
                onChange={(e) => setSelectedDoctrine(e.target.value)}
              >
                {DOCTRINES.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name} — {d.desc}
                  </option>
                ))}
              </select>
              <ConfirmButton
                className="btn-primary"
                confirmText="再次点击确认重演？"
                onConfirm={(e) =>
                  onCommand(
                    { cmd: "reincarnate_era6", doctrine_id: selectedDoctrine },
                    "文明重演",
                    e,
                  )
                }
              >
                开启【文明纪元重演】（预计 +{prestigeTimelines.preview_genes} 基因）
              </ConfirmButton>
            </div>
          </div>

          <h4 style={{ marginTop: 14 }}>6 大可叠加星级限制挑战</h4>
          <div className="row-actions" style={{ marginBottom: 8, gap: 8, flexWrap: "wrap" }}>
            <span className="pill">
              本轮锁定中（周目内不可改）：
              {(prestigeTimelines.locked_run_challenges ?? prestigeTimelines.active_challenges).length} 项
            </span>
            <span className="pill">
              下轮重演预约：{(prestigeTimelines.pending_next_run_challenges ?? []).length} 项
            </span>
          </div>
          <div className="grid-2">
            {prestigeTimelines.challenges.map((ch) => {
              const pendingSelected = Boolean(ch.pending_selected);
              return (
                <div key={ch.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {ch.name} ({ch.current_stars}/{ch.max_stars}★)
                    </strong>
                    <div className="row-actions" style={{ gap: 6 }}>
                      {ch.active && (
                        <span className="pill" style={{ fontSize: 11 }}>
                          本轮锁定中
                        </span>
                      )}
                      <button
                        className={pendingSelected ? "btn-primary" : "btn-secondary"}
                        onClick={(e) =>
                          onCommand(
                            {
                              cmd: "toggle_era6_challenge",
                              challenge_id: ch.id,
                              selected: !pendingSelected,
                            },
                            undefined,
                            e,
                          )
                        }
                      >
                        {pendingSelected ? "✓ 已预约下轮" : "预约下轮重演"}
                      </button>
                    </div>
                  </div>
                  <p className="muted" style={{ fontSize: 12 }}>
                    限制：{ch.rule_desc} · 奖励：{ch.reward_desc}
                  </p>
                </div>
              );
            })}
          </div>

          <h4 style={{ marginTop: 14 }}>60 节点文明基因树</h4>
          <div className="row-actions" style={{ gap: 6, marginBottom: 8 }}>
            {["all", "energy_compute", "bio_ecology", "finance_council", "wonders_multiverse"].map(
              (br) => (
                <button
                  key={br}
                  className={geneBranch === br ? "btn-primary" : "btn-secondary"}
                  onClick={() => setGeneBranch(br)}
                >
                  {E6_GENE_BRANCH_LABELS[br] ?? br}
                </button>
              ),
            )}
          </div>
          <div className="grid-3">
            {prestigeTimelines.gene_tree
              .filter((g) => geneBranch === "all" || g.branch === geneBranch)
              .map((g) => (
                <div key={g.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {g.name} ({g.level}/{g.max_level})
                    </strong>
                    <span className="pill">T{g.tier}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 11 }}>
                    {g.bonus_key} +{g.bonus_val} · 消耗 {g.cost_genes} 基因
                  </p>
                  <button
                    className="btn-primary"
                    disabled={!g.prereq_met || g.level >= g.max_level}
                    title={
                      g.level >= g.max_level
                        ? "该基因节点已达满级"
                        : !g.prereq_met
                          ? "需先点亮前置基因节点"
                          : undefined
                    }
                    onClick={(e) =>
                      onCommand({ cmd: "unlock_era6_gene_node", node_id: g.id }, "+基因", e)
                    }
                  >
                    {g.level >= g.max_level ? "已满级" : g.prereq_met ? "点亮" : "前置未满"}
                  </button>
                </div>
              ))}
          </div>
        </div>
      )}

      {/* 9. 文明科技（阶梯渐进揭示） */}
      {activeTab === "e6_tech" && tech && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_tech"
            steps={[
              { label: "研发首项时代 6 前沿科技", done: tech.unlocked_count > 0 },
              { label: "点亮《托卡马克约束》前置能源科技", done: tech.unlocked_count >= 5 },
              { label: "领取 1 项时代 6 里程碑奖励", done: tech.claimed_milestones_count > 0 },
            ]}
          />
          <NotableSlotBanner tabId="e6_tech" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              文明科技与渐进里程碑（{tech.unlocked_count}/{tech.total_count}）
              <HelpTip text="260 项 5 阶前沿科技按 5 大分支阶梯前置渐进揭示，仅展示已研发与当前可研前序分支节点；240 项里程碑仅显示已领取与当前待冲刺阶。" />
            </h3>
            <div className="row-actions">
              <span className="pill">科研 {tech.research_points.toFixed(0)}</span>
              <span className="pill">文化 {tech.culture_points.toFixed(0)}</span>
              <span className="pill">灵感 {tech.unlocked_inspirations_count}/{tech.total_inspirations_count}</span>
            </div>
          </div>

          <UnifiedTechFilterBar
            branches={[
              { key: "all", label: "全部分支" },
              { key: "energy_grid", label: "能源电网" },
              { key: "compute_ai", label: "算力智能" },
              { key: "bio_vertical", label: "垂直生科" },
              { key: "finance_council", label: "金融治理" },
              { key: "wonders_astro", label: "奇观宇航" },
            ]}
            activeBranch={techBranch}
            onChangeBranch={setTechBranch}
            hideUnlocked={techHideUnlocked}
            onToggleHideUnlocked={setTechHideUnlocked}
          />

          {(() => {
            const visibleTechs = tech.techs
              .filter((t) => (techBranch === "all" || t.branch === techBranch) && (!techHideUnlocked || !t.unlocked))
              .filter((t) => {
                if (t.unlocked || t.can_unlock) return true;
                if (!t.prereq_id) return true;
                return tech.techs.some((p) => p.id === t.prereq_id && p.unlocked);
              });
            return (
              <>
                {visibleTechs.length > 30 && (
                  <div style={{ marginTop: 8 }}>
                    <button
                      type="button"
                      className="btn-secondary"
                      onClick={() => setShowAllTechs((v) => !v)}
                    >
                      {showAllTechs
                        ? "收起科技（仅显示前 30 项）"
                        : `展开全部科技 (${visibleTechs.length})`}
                    </button>
                  </div>
                )}
                <div className="grid-2" style={{ marginTop: 10 }}>
                  {(showAllTechs ? visibleTechs : visibleTechs.slice(0, 30)).map((t) => (
                <div key={t.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {t.name} (T{t.tier})
                    </strong>
                    <span className="pill">{E6_TECH_BRANCH_LABELS[t.branch] ?? t.branch}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 11 }}>
                    增益 {t.bonus_key} +{t.bonus_val} · 信用点 {t.cost_credits.toFixed(0)} / 科研{" "}
                    {t.cost_research.toFixed(0)}
                  </p>
                  {t.unlocked ? (
                    <span className="pill">✓ 已研发</span>
                  ) : (
                    <button
                      className="btn-primary"
                      disabled={!t.can_unlock}
                      title={!t.can_unlock ? "信用点或科研/前置科技不足" : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "unlock_era6_tech", tech_id: t.id }, "研发", e)
                      }
                    >
                      {t.can_unlock ? "研发科技" : "资源不足"}
                    </button>
                  )}
                </div>
              ))}
                </div>
              </>
            );
          })()}

          <h4 style={{ marginTop: 14 }}>
            渐进里程碑（{tech.claimed_milestones_count}/{tech.total_milestones_count}）
          </h4>
          <div className="row-actions" style={{ gap: 6, marginBottom: 8 }}>
            {["all", "credits", "grid", "compute", "farm", "expedition", "wonders"].map((mc) => (
              <button
                key={mc}
                className={milestoneCat === mc ? "btn-primary" : "btn-secondary"}
                onClick={() => setMilestoneCat(mc)}
              >
                {E6_MILESTONE_CAT_LABELS[mc] ?? mc}
              </button>
            ))}
          </div>
          {tech.milestones.filter((m) => milestoneCat === "all" || m.category === milestoneCat).length > 18 && (
            <div style={{ marginBottom: 8 }}>
              <button
                type="button"
                className="btn-secondary"
                onClick={() => setShowAllMilestones((v) => !v)}
              >
                {showAllMilestones
                  ? "收起里程碑（仅显示前 18 项）"
                  : `展开全部里程碑 (${tech.milestones.filter((m) => milestoneCat === "all" || m.category === milestoneCat).length})`}
              </button>
            </div>
          )}
          <div className="grid-3">
            {tech.milestones
              .filter((m) => milestoneCat === "all" || m.category === milestoneCat)
              .slice(0, showAllMilestones ? tech.milestones.length : 18)
              .map((m) => (
                <div key={m.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{m.name}</strong>
                    <span className="pill">{m.category}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 11 }}>
                    进度 {m.current_value.toFixed(0)}/{m.target_value.toFixed(0)} · 奖励{" "}
                    {m.reward_credits.toFixed(0)}
                  </p>
                  {m.claimed ? (
                    <span className="pill">✓ 已领取</span>
                  ) : (
                    <button
                      className="btn-primary"
                      disabled={!m.claimable}
                      title={!m.claimable ? `尚未达成目标（${m.current_value.toFixed(0)}/${m.target_value.toFixed(0)}）` : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "claim_era6_milestone", milestone_id: m.id }, "+里程碑", e)
                      }
                    >
                      {m.claimable ? "领取奖励" : "未达成"}
                    </button>
                  )}
                </div>
              ))}
          </div>
        </div>
      )}

      {/* 10. 线索图鉴（开局开放，含传家宝与编年史二级视图） */}
      {activeTab === "e6_compendium" && compendium && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_compendium"
            steps={[
              { label: "进入时代 6 自动开启人类文明图鉴", done: true },
              { label: "使用 1 枚时代 6 线索道具", done: compendium.discovered_count > 0 },
              { label: "完成任意 1 项终极试炼", done: compendium.completed_trials_count > 0 },
            ]}
          />
          <NotableSlotBanner tabId="e6_compendium" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              时代 6 线索图鉴与传家宝编年史
              <HelpTip text="图鉴自进入时代 6 即开放。800+ 三态图鉴每格提供永久叠加乘区；传家宝与编年史记录时代 1–6 全程高光与 4 席跨时代共鸣。" />
            </h3>
          </div>

          <CompendiumShell
            subView={compSubView}
            onChangeSubView={setCompSubView}
            heirloomPanel={heirloomPanel}
            onRefreshHeirloom={onRefreshHeirloom}
            onCommand={onCommand}
            compendiumLabel="线索图鉴与终极试炼"
          >
            <div style={{ marginTop: 10 }}>
              <div className="row-actions" style={{ marginBottom: 10 }}>
                <span className="pill">
                  图鉴：{compendium.discovered_count}/{compendium.total_count} (线索{" "}
                  {compendium.hinted_count})
                </span>
                <span className="pill">
                  图鉴乘区 ×{compendium.compendium_multiplier.toFixed(2)} (每格 +
                  {compendium.bonus_per_entry_pct.toFixed(1)}%)
                </span>
                <span className="pill">
                  万国博览馆独立乘区 ×{(compendium.world_expo_multiplier ?? 1.0).toFixed(2)}
                </span>
              </div>

              <div className="sub-card">
                <strong>5 类线索道具</strong>
                <div className="row-actions" style={{ gap: 8, flexWrap: "wrap", marginTop: 8 }}>
                  {Object.entries(compendium.clues).map(([clueId, count]) => (
                    <button
                      key={clueId}
                      className="btn-secondary"
                      disabled={count <= 0}
                      title={count <= 0 ? "线索库存为 0" : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "use_era6_clue", clue_id: clueId }, "+图鉴线索", e)
                      }
                    >
                      {E6_CLUE_LABELS[clueId] ?? clueId} ×{count}
                    </button>
                  ))}
                </div>
              </div>

              <h4 style={{ marginTop: 14 }}>三大终极试炼</h4>
              <div className="grid-3">
                {compendium.trials.map((tr) => (
                  <div key={tr.id} className="sub-card">
                    <div className="panel-header-row">
                      <strong>{tr.name}</strong>
                      <span className="pill">{tr.completed ? "✓ 已通过" : "待挑战"}</span>
                    </div>
                    <p className="muted" style={{ fontSize: 12 }}>
                      奖励头衔：{tr.reward_title}
                    </p>
                    {!tr.completed && (
                      <button
                        className="btn-primary"
                        onClick={(e) =>
                          onCommand({ cmd: "complete_era6_trial", trial_id: tr.id }, "试炼校验", e)
                        }
                      >
                        校验完成试炼
                      </button>
                    )}
                  </div>
                ))}
              </div>
            </div>
          </CompendiumShell>
        </div>
      )}

      {/* 11. 多时间线与多元宇宙 */}
      {activeTab === "timelines_multiverse" && prestigeTimelines && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era6_timelines"
            steps={[
              { label: "分配并行时间线调度线程", done: prestigeTimelines.timeline_workforce > 0 },
              { label: "启动 1 条并行子时间线托管", done: prestigeTimelines.timelines.some((t) => t.active) },
              { label: "解锁更多子时间线并向多元宇宙跃迁", done: Boolean(wondersSpark?.multiverse_gateway_active) },
            ]}
          />
          <NotableSlotBanner tabId="timelines_multiverse" levelCap={notableCap} />
          <div className="panel-header-row">
            <h3>
              2–4 条并行时间线与多元宇宙跃迁接口
              <HelpTip text="消耗全球算力 FLOPS 同时托管最多 4 条差异化流派子时间线，按比例汇总信用点/算力/科研精华回流主文明；支持奇点脉冲同步折跃 +3h。" />
            </h3>
            <div className="row-actions">
              <button
                className="btn-secondary"
                onClick={(e) => onCommand({ cmd: "era6_focus_synchronous_warp" }, "+3h折跃", e)}
              >
                同步折跃 +3h (50 脉冲)
              </button>
              <span className="pill">
                多元宇宙门户：{wondersSpark?.multiverse_gateway_active ? "已开启" : "待激活"}
              </span>
            </div>
          </div>

          <InPlaceWorkforceBar
            nodeId="prof_timeline_ops"
            label="多时间线并行调度线程"
            era="era6"
            workforce={wf}
            onCommand={(c) => onCommand(c)}
          />

          <div className="grid-2" style={{ marginTop: 12 }}>
            {prestigeTimelines.timelines.map((tl) => (
              <div key={tl.slot} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    时间线槽位 #{tl.slot} · {tl.name}
                  </strong>
                  <span className="pill">
                    {!tl.unlocked ? "未解锁" : tl.active ? "托管运行中" : "空闲"}
                  </span>
                </div>
                <p className="muted" style={{ fontSize: 12 }}>
                  FLOPS 消耗 {tl.flops_cost_per_sec}/s · 精华回流 {(tl.essence_return_ratio * 100).toFixed(0)}% ·
                  已运行 {Math.floor(tl.elapsed_secs)}s
                </p>
                {tl.unlocked && (
                  <div className="row-actions" style={{ gap: 6 }}>
                    {tl.active ? (
                      <button
                        className="btn-secondary"
                        onClick={(e) =>
                          onCommand({ cmd: "stop_era6_sub_timeline", slot: tl.slot }, "停止", e)
                        }
                      >
                        停止并结算
                      </button>
                    ) : (
                      <>
                        <select
                          value={timelineDoctrines[tl.slot] ?? "agri_utopia"}
                          onChange={(e) =>
                            setTimelineDoctrines((prev) => ({
                              ...prev,
                              [tl.slot]: e.target.value,
                            }))
                          }
                        >
                          {DOCTRINES.map((d) => (
                            <option key={d.id} value={d.id}>
                              {d.name}
                            </option>
                          ))}
                        </select>
                        <button
                          className="btn-primary"
                          onClick={(e) =>
                            onCommand(
                              {
                                cmd: "start_era6_sub_timeline",
                                slot: tl.slot,
                                doctrine_id: timelineDoctrines[tl.slot] ?? "agri_utopia",
                              },
                              "启动时间线",
                              e,
                            )
                          }
                        >
                          启动托管
                        </button>
                      </>
                    )}
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
