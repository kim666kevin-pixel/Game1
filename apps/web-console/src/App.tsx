import { useCallback, useEffect, useRef, useState } from "react";
import {
  CompanionsPanelDto,
  CompendiumEndgamePanelDto,
  CellarPanelDto,
  CommercePanelDto,
  CraftPanelDto,
  CraftsPanelDto,
  DrawerQuickDto,
  EcologyPanelDto,
  Era2CompendiumPanelDto,
  Era2OverviewPanelDto,
  Era2TechPanelDto,
  Era2WarehousePanelDto,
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
  Era5CabinetPolicyPanelDto,
  Era5CompendiumPanelDto,
  Era5DiplomacyMuseumPanelDto,
  Era5FrontierPanelDto,
  Era5FuturesWarehousePanelDto,
  Era5HeavyIndustryPanelDto,
  Era5OceanVoyagePanelDto,
  Era5OverviewPanelDto,
  Era5ProvincesPanelDto,
  Era5RailwaysGovernorsPanelDto,
  Era5TechPanelDto,
  Era5WondersPanelDto,
  Era6CentralBankWarehousePanelDto,
  Era6CompendiumPanelDto,
  Era6CouncilExpeditionPanelDto,
  Era6FarmUniversityPanelDto,
  Era6GridComputePanelDto,
  Era6OverviewPanelDto,
  Era6PrestigeTimelinesPanelDto,
  Era6TechPanelDto,
  Era6WondersSparkPanelDto,
  CityGridPanelDto,
  FarmingPanelDto,
  fetchCompanionsPanel,
  fetchCompendiumPanel,
  fetchCraftPanel,
  fetchDrawerQuick,
  fetchEcologyPanel,
  fetchEra2CellarPanel,
  fetchEra2CommercePanel,
  fetchEra2CompendiumPanel,
  fetchEra2CraftsPanel,
  fetchEra2GreenhousePanel,
  fetchEra2KitchenPanel,
  fetchEra2LivestockPanel,
  fetchEra2ManorPanel,
  fetchEra2OverviewPanel,
  fetchEra2TechPanel,
  fetchEra2TrusteeshipPanel,
  fetchEra2WarehousePanel,
  fetchEra2WorkshopsPanel,
  fetchEra3CivicPanel,
  fetchEra3GovernancePanel,
  fetchEra3HydroPanel,
  fetchEra3MarketPanel,
  fetchEra3MetallurgyPanel,
  fetchEra3MilitiaPanel,
  fetchEra3OverviewPanel,
  fetchEra3ProgressionPanel,
  fetchEra3ResearchPanel,
  fetchEra3ShippingPanel,
  fetchEra3WildernessPanel,
  fetchEra4BankPanel,
  fetchEra4GridPanel,
  fetchEra4GuildsPanel,
  fetchEra4MilitaryCouncilPanel,
  fetchEra4NotablesPanel,
  fetchEra4OverviewPanel,
  fetchEra4PrestigePanel,
  fetchEra4PrintLuxuryPanel,
  fetchEra4ProgressionPanel,
  fetchEra4ScriptingPanel,
  fetchEra4SteamPanel,
  fetchEra4TradePanel,
  fetchEra5CabinetPolicyPanel,
  fetchEra5CompendiumPanel,
  fetchEra5DiplomacyMuseumPanel,
  fetchEra5FrontierPanel,
  fetchEra5FuturesWarehousePanel,
  fetchEra5HeavyIndustryPanel,
  fetchEra5OceanVoyagePanel,
  fetchEra5OverviewPanel,
  fetchEra5ProvincesPanel,
  fetchEra5RailwaysGovernorsPanel,
  fetchEra5TechPanel,
  fetchEra5WondersPanel,
  fetchEra6BankWarehousePanel,
  fetchEra6CompendiumPanel,
  fetchEra6CouncilExpeditionPanel,
  fetchEra6FarmUniversityPanel,
  fetchEra6GridComputePanel,
  fetchEra6OverviewPanel,
  fetchEra6PrestigeTimelinesPanel,
  fetchEra6TechPanel,
  fetchEra6WondersSparkPanel,
  fetchFarmingPanel,
  fetchFishingPanel,
  fetchForagingPanel,
  fetchHeirloomChroniclePanel,
  fetchHudSummary,
  fetchInventoryPanel,
  fetchSensorMode,
  fetchTasksPanel,
  fetchTechPanel,
  fetchWonderPanel,
  FishingPanelDto,
  FocusSensorMode,
  ForagingPanelDto,
  GameCommand,
  GreenhousePanelDto,
  getL1Position,
  HeirloomChroniclePanelDto,
  hideL2Drawer,
  HudSummary,
  InventoryPanelDto,
  KitchenPanelDto,
  LivestockPanelDto,
  ManorPanelDto,
  moveL1To,
  openL3Console,
  sendGameCommand,
  setCaptureExcluded,
  setSensorMode,
  snapL1ToEdge,
  TasksPanelDto,
  TechPanelDto,
  toggleL2Drawer,
  TrusteeshipPanelDto,
  WonderPanelDto,
  WorkshopsPanelDto,
} from "./tauriBridge";
import { Era2Console, Era2Tab } from "./Era2Console";
import { Era3Console, Era3Tab } from "./Era3Console";
import { Era4Console, Era4TabId } from "./Era4Console";
import { Era5Console, Era5TabId } from "./Era5Console";
import { Era6Console, Era6TabId } from "./Era6Console";
import { HelpTip } from "./components/hmi/HelpTip";
import { InPlaceWorkforceBar } from "./components/hmi/InPlaceWorkforceBar";
import {
  ArrowUpRightIcon,
  HomeIcon,
  HourglassIcon,
  SparkIcon,
  SproutIcon,
  UsersIcon,
} from "./components/hmi/Icons";
import { NavGroupDef, SidebarNav } from "./components/hmi/SidebarNav";
import { OfflineDigestCard } from "./components/hmi/OfflineDigestCard";
import { MicroGuideStrip } from "./components/hmi/MicroGuideStrip";
import { HeirloomChronicleView } from "./components/hmi/HeirloomChronicleView";
import { GlobalToast, ToastState, spawnFloatGain } from "./components/hmi/ToastAndFloatGain";
import { UnifiedTopBar } from "./components/hmi/UnifiedTopBar";

const OPACITIES = [1.0, 0.85, 0.65, 0.45] as const;

const DEFAULT_HUD: HudSummary = {
  skin_id: "game",
  season_label: "立春",
  rate_display: "1.2/s",
  focus_pct: 0,
  pending_count: 0,
  coin_display: "0",
  solar_remaining_secs: 240,
  warehouse_used: 0,
  warehouse_capacity: 200,
  warehouse_value_display: "0",
  fishing_spot_name: "浅滩小溪",
  fishing_progress_pct: 0,
  bottle_count: 0,
  claimable_tasks: 0,
  plots_count: 3,
  weather_label: "晴朗",
  insects_discovered: 0,
  forage_zone_name: "灌木林",
  forage_progress_pct: 0,
  active_tea_name: null,
  tea_remaining_secs: 0,
  has_traveler: false,
  bonsai_stage: 1,
  workforce_allocated: 0,
  workforce_capacity: 1,
  workforce_idle: 1,
  workforce_label: "垦荒人力",
  workflow_energy: 0,
  workflow_energy_max: 100,
  overdrive_secs: 0,
  focus_tier_label: "基础挂机 1.0x",
};

const DEFAULT_DRAWER: DrawerQuickDto = {
  hud: DEFAULT_HUD,
  recent_events: [{ ts_ms: 0, text: "农田引擎就绪，等待首次收割" }],
  auto_replant: true,
  boss_hidden: false,
  offline_flux_secs: 0,
  last_offline_report: null,
  quick_actions: [
    { id: "harvest_all", label: "一键收获", badge: null, enabled: true },
    { id: "irrigate_all", label: "一键灌溉", badge: null, enabled: true },
    { id: "sell_warehouse", label: "出售仓库", badge: null, enabled: false },
  ],
  next_unlock_hint: "需农田 1/2 · 累计收获 0/15 解锁「任务旅人与竞猜」",
  unlocked_tabs: ["farming", "inventory", "compendium"],
  workforce: {
    pool_id: "era1_labor",
    display_name: "垦荒人力",
    housing_level: 0,
    housing_name: "荒野草窝",
    total_capacity: 1,
    allocated_total: 0,
    idle_count: 1,
    next_housing_name: "茅草棚 · 一进",
    next_housing_capacity: 2,
    next_housing_cost: 180,
    morale_ration_enabled: false,
    morale_active: false,
    allocations: [],
  },
  tool_enchant_secs: 0,
  breeding_catalyst_active: false,
};

function getRoute(): "l1" | "l2" | "l3" {
  const hash = window.location.hash.split("?")[0].replace(/^#\/?/, "");
  if (hash === "l1") return "l1";
  if (hash === "l2") return "l2";
  return "l3";
}

function formatL1Ticker(hud: HudSummary, frame: number): string {
  if (hud.offline_digest_pending_label && frame % 4 === 3) {
    return hud.offline_digest_pending_label;
  }
  if (hud.era6_unlocked) {
    switch (frame % 4) {
      case 0:
        return `信用点 ${hud.global_credits_display ?? "0"} · 算力 ${hud.era6_flops_display ?? "0"}`;
      case 1:
        return `线程 ${hud.era6_workforce_allocated ?? 0}/${hud.era6_workforce_capacity ?? 100} · 闲 ${hud.era6_workforce_idle ?? 0}`;
      case 2:
        return `奇点脉冲 ${hud.singularity_pulse ?? 0}/${hud.singularity_pulse_max ?? 400} · 专注 ${hud.focus_pct}%`;
      default:
        return `产速 +${hud.era6_rate_display ?? "0/s"} · ${hud.focus_tier_label}`;
    }
  }
  if (hud.era5_unlocked) {
    switch (frame % 4) {
      case 0:
        return `金镑 ${hud.treasury_pounds_display ?? "0"} · 软实力 ${hud.era5_soft_power_display ?? "0"}`;
      case 1:
        return `编制 ${hud.era5_workforce_allocated ?? 0}/${hud.era5_workforce_capacity ?? 50} · 闲 ${hud.era5_workforce_idle ?? 0}`;
      case 2:
        return `执行力 ${hud.executive_energy ?? 0}/${hud.executive_energy_max ?? 300} · 边疆 ${hud.era5_frontier_stage ?? 0}/100`;
      default:
        return `产速 +${hud.era5_rate_display ?? "0/s"} · 专注 ${hud.focus_pct}%`;
    }
  }
  if (hud.era4_unlocked) {
    switch (frame % 4) {
      case 0:
        return `士气 ${hud.era4_morale_pct ?? 120}% · 文化 ${hud.era4_culture_display ?? "0"}`;
      case 1:
        return `市民 ${hud.era4_workforce_allocated ?? 0}/${hud.era4_workforce_capacity ?? 500} · 闲 ${hud.era4_workforce_idle ?? 0}`;
      case 2:
        return `超频 ${hud.overclock_energy ?? 0}/${hud.overclock_energy_max ?? 250} · 远征 ${hud.era4_expedition_stage ?? 0}/60`;
      default:
        return `传承预计 +${hud.era4_preview_legacy_points ?? 0} · 专注 ${hud.focus_pct}%`;
    }
  }
  if (hud.era3_unlocked) {
    switch (frame % 4) {
      case 0:
        return `士气 ${hud.era3_morale_pct ?? 100}% · 水力 ${hud.era3_hydro_kw ?? 0} kW`;
      case 1:
        return `村民 ${hud.era3_workforce_allocated ?? 0}/${hud.era3_workforce_capacity ?? 30} · 闲 ${hud.era3_workforce_idle ?? 0}`;
      case 2:
        return `科研 ${hud.era3_science_display ?? "0"} · 干劲 ${hud.collective_flow_energy ?? 0}/${hud.collective_flow_energy_max ?? 200}`;
      default:
        return `清剿 第${hud.era3_combat_stage ?? 0}/40 关 · 专注 ${hud.focus_pct}%`;
    }
  }
  if (hud.era2_unlocked) {
    switch (frame % 4) {
      case 0:
        return `产速 ${hud.era2_rate_display ?? "0/s"} · 口碑 ${hud.era2_reputation ?? 0}`;
      case 1:
        return `牧场待收 ${hud.era2_pending_count ?? 0} · 雇工 ${hud.era2_workforce_allocated ?? 0}/${hud.era2_workforce_capacity ?? 12}`;
      case 2:
        return `匠心 ${hud.craftsmanship_energy ?? 0}/${hud.craftsmanship_energy_max ?? 150} · 专注 ${hud.focus_pct}%`;
      default:
        return (
          hud.era2_highlight_hint ??
          ((hud.era2_workforce_idle ?? 0) > 0
            ? `空闲雇工(${hud.era2_workforce_idle}) · 专注 ${hud.focus_pct}%`
            : `专注 ${hud.focus_pct}% · 节气 ${hud.season_label}`)
        );
    }
  }
  switch (frame % 4) {
    case 0:
      return `产速 ${hud.rate_display} · 待收 ${hud.pending_count}`;
    case 1:
      return `仓库 ${hud.warehouse_used}/${hud.warehouse_capacity} · 估 ${hud.warehouse_value_display}`;
    case 2: {
      const bottle = hud.bottle_count > 0 ? ` 瓶${hud.bottle_count}` : "";
      return `垂钓 ${hud.fishing_spot_name} ${hud.fishing_progress_pct}%${bottle}`;
    }
    default:
      if (hud.workforce_idle > 0) {
        return `空闲人口(${hud.workforce_idle}) · 专注 ${hud.focus_pct}%`;
      }
      if (hud.has_traveler) {
        return `旅人来访! · 专注 ${hud.focus_pct}%`;
      }
      if (hud.active_tea_name) {
        const mins = Math.ceil(hud.tea_remaining_secs / 60);
        return `${hud.active_tea_name} ${mins}m · 专注 ${hud.focus_pct}%`;
      }
      return hud.claimable_tasks > 0
        ? `任务可领(${hud.claimable_tasks}) · 专注 ${hud.focus_pct}%`
        : `专注 ${hud.focus_pct}% · 节气剩 ${hud.solar_remaining_secs}s`;
  }
}

const BRANCH_LABELS: Record<string, string> = {
  all: "全部分支",
  farming: "农耕",
  soil: "土壤",
  fishing: "垂钓",
  foraging: "采集",
  craft: "工坊",
  focus: "专注",
};

export function App() {
  const [route, setRoute] = useState<"l1" | "l2" | "l3">(getRoute);
  const [hud, setHud] = useState<HudSummary>(DEFAULT_HUD);
  const [drawer, setDrawer] = useState<DrawerQuickDto>(DEFAULT_DRAWER);
  const [opacityIdx, setOpacityIdx] = useState<number>(0);
  const [tickerTick, setTickerTick] = useState<number>(0);
  const [captureExcluded, setCaptureExcludedState] = useState<boolean>(true);
  const [sensor, setSensor] = useState<FocusSensorMode>("activity_poll");
  const [farming, setFarming] = useState<FarmingPanelDto | null>(null);
  const [fishing, setFishing] = useState<FishingPanelDto | null>(null);
  const [inventory, setInventory] = useState<InventoryPanelDto | null>(null);
  const [tasksPanel, setTasksPanel] = useState<TasksPanelDto | null>(null);
  const [techPanel, setTechPanel] = useState<TechPanelDto | null>(null);
  const [ecologyPanel, setEcologyPanel] = useState<EcologyPanelDto | null>(null);
  const [foragingPanel, setForagingPanel] = useState<ForagingPanelDto | null>(null);
  const [companionsPanel, setCompanionsPanel] = useState<CompanionsPanelDto | null>(null);
  const [craftPanel, setCraftPanel] = useState<CraftPanelDto | null>(null);
  const [wonderPanel, setWonderPanel] = useState<WonderPanelDto | null>(null);
  const [compendiumPanel, setCompendiumPanel] = useState<CompendiumEndgamePanelDto | null>(null);
  const [era2Overview, setEra2Overview] = useState<Era2OverviewPanelDto | null>(null);
  const [era2Trusteeship, setEra2Trusteeship] = useState<TrusteeshipPanelDto | null>(null);
  const [era2Livestock, setEra2Livestock] = useState<LivestockPanelDto | null>(null);
  const [era2Workshops, setEra2Workshops] = useState<WorkshopsPanelDto | null>(null);
  const [era2Cellar, setEra2Cellar] = useState<CellarPanelDto | null>(null);
  const [era2Kitchen, setEra2Kitchen] = useState<KitchenPanelDto | null>(null);
  const [era2Crafts, setEra2Crafts] = useState<CraftsPanelDto | null>(null);
  const [era2Greenhouse, setEra2Greenhouse] = useState<GreenhousePanelDto | null>(null);
  const [era2Commerce, setEra2Commerce] = useState<CommercePanelDto | null>(null);
  const [era2Manor, setEra2Manor] = useState<ManorPanelDto | null>(null);
  const [era2Tech, setEra2Tech] = useState<Era2TechPanelDto | null>(null);
  const [era2Compendium, setEra2Compendium] = useState<Era2CompendiumPanelDto | null>(null);
  const [era2Warehouse, setEra2Warehouse] = useState<Era2WarehousePanelDto | null>(null);
  const [era3Overview, setEra3Overview] = useState<Era3OverviewPanelDto | null>(null);
  const [era3Wilderness, setEra3Wilderness] = useState<Era3WildernessPanelDto | null>(null);
  const [era3Metallurgy, setEra3Metallurgy] = useState<Era3MetallurgyPanelDto | null>(null);
  const [era3Shipping, setEra3Shipping] = useState<Era3ShippingPanelDto | null>(null);
  const [era3Market, setEra3Market] = useState<Era3MarketPanelDto | null>(null);
  const [era3Hydro, setEra3Hydro] = useState<Era3HydroPanelDto | null>(null);
  const [era3Civic, setEra3Civic] = useState<Era3CivicPanelDto | null>(null);
  const [era3Research, setEra3Research] = useState<Era3ResearchPanelDto | null>(null);
  const [era3Militia, setEra3Militia] = useState<Era3MilitiaPanelDto | null>(null);
  const [era3Governance, setEra3Governance] = useState<Era3GovernancePanelDto | null>(null);
  const [era3Progression, setEra3Progression] = useState<Era3ProgressionPanelDto | null>(null);
  const [era4Overview, setEra4Overview] = useState<Era4OverviewPanelDto | null>(null);
  const [era4Grid, setEra4Grid] = useState<CityGridPanelDto | null>(null);
  const [era4Steam, setEra4Steam] = useState<Era4SteamPanelDto | null>(null);
  const [era4Trade, setEra4Trade] = useState<Era4TradePanelDto | null>(null);
  const [era4Bank, setEra4Bank] = useState<Era4BankPanelDto | null>(null);
  const [era4Prestige, setEra4Prestige] = useState<Era4PrestigePanelDto | null>(null);
  const [era4Scripting, setEra4Scripting] = useState<Era4ScriptingPanelDto | null>(null);
  const [era4Guilds, setEra4Guilds] = useState<Era4GuildsPanelDto | null>(null);
  const [era4Notables, setEra4Notables] = useState<Era4NotablesPanelDto | null>(null);
  const [era4PrintLuxury, setEra4PrintLuxury] = useState<Era4PrintLuxuryPanelDto | null>(null);
  const [era4MilitaryCouncil, setEra4MilitaryCouncil] = useState<Era4MilitaryCouncilPanelDto | null>(null);
  const [era4Progression, setEra4Progression] = useState<Era4ProgressionPanelDto | null>(null);
  const [era5Overview, setEra5Overview] = useState<Era5OverviewPanelDto | null>(null);
  const [era5Provinces, setEra5Provinces] = useState<Era5ProvincesPanelDto | null>(null);
  const [era5FuturesWarehouse, setEra5FuturesWarehouse] = useState<Era5FuturesWarehousePanelDto | null>(null);
  const [era5HeavyIndustry, setEra5HeavyIndustry] = useState<Era5HeavyIndustryPanelDto | null>(null);
  const [era5RailwaysGovernors, setEra5RailwaysGovernors] = useState<Era5RailwaysGovernorsPanelDto | null>(null);
  const [era5CabinetPolicy, setEra5CabinetPolicy] = useState<Era5CabinetPolicyPanelDto | null>(null);
  const [era5DiplomacyMuseum, setEra5DiplomacyMuseum] = useState<Era5DiplomacyMuseumPanelDto | null>(null);
  const [era5OceanVoyage, setEra5OceanVoyage] = useState<Era5OceanVoyagePanelDto | null>(null);
  const [era5Frontier, setEra5Frontier] = useState<Era5FrontierPanelDto | null>(null);
  const [era5Wonders, setEra5Wonders] = useState<Era5WondersPanelDto | null>(null);
  const [era5Tech, setEra5Tech] = useState<Era5TechPanelDto | null>(null);
  const [era5Compendium, setEra5Compendium] = useState<Era5CompendiumPanelDto | null>(null);
  const [era6Overview, setEra6Overview] = useState<Era6OverviewPanelDto | null>(null);
  const [era6GridCompute, setEra6GridCompute] = useState<Era6GridComputePanelDto | null>(null);
  const [era6BankWarehouse, setEra6BankWarehouse] = useState<Era6CentralBankWarehousePanelDto | null>(null);
  const [era6FarmUniversity, setEra6FarmUniversity] = useState<Era6FarmUniversityPanelDto | null>(null);
  const [era6PrestigeTimelines, setEra6PrestigeTimelines] = useState<Era6PrestigeTimelinesPanelDto | null>(null);
  const [era6CouncilExpedition, setEra6CouncilExpedition] = useState<Era6CouncilExpeditionPanelDto | null>(null);
  const [era6WondersSpark, setEra6WondersSpark] = useState<Era6WondersSparkPanelDto | null>(null);
  const [era6Tech, setEra6Tech] = useState<Era6TechPanelDto | null>(null);
  const [era6Compendium, setEra6Compendium] = useState<Era6CompendiumPanelDto | null>(null);
  const [heirloomPanel, setHeirloomPanel] = useState<HeirloomChroniclePanelDto | null>(null);
  const [e1CompSubView, setE1CompSubView] = useState<"compendium" | "heirloom">("compendium");
  const [eraMode, setEraMode] = useState<"era1" | "era2" | "era3" | "era4" | "era5" | "era6">("era1");
  const [era2Tab, setEra2Tab] = useState<Era2Tab>("trusteeship");
  const [era3Tab, setEra3Tab] = useState<Era3Tab>("wilderness");
  const [era4Tab, setEra4Tab] = useState<Era4TabId>("city_grid");
  const [era5Tab, setEra5Tab] = useState<Era5TabId>("provinces");
  const [era6Tab, setEra6Tab] = useState<Era6TabId>("grid_fusion");
  const era2AutoSwitchedRef = useRef<boolean>(false);
  const era3AutoSwitchedRef = useRef<boolean>(false);
  const era4AutoSwitchedRef = useRef<boolean>(false);
  const era5AutoSwitchedRef = useRef<boolean>(false);
  const era6AutoSwitchedRef = useRef<boolean>(false);
  const [themeDim, setThemeDim] = useState<boolean>(() => {
    try {
      return localStorage.getItem("game1_theme_dim") === "1";
    } catch {
      return false;
    }
  });
  const [toast, setToast] = useState<ToastState | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const [l1HoverPaused, setL1HoverPaused] = useState<boolean>(false);
  const l1ClickTimerRef = useRef<number | null>(null);
  const [milestoneFilter, setMilestoneFilter] = useState<"todo" | "all">("todo");
  const [breedParentA, setBreedParentA] = useState<string>("wheat");
  const [breedParentB, setBreedParentB] = useState<string>("soybean");
  const [graftTreeA, setGraftTreeA] = useState<string>("apple_tree");
  const [graftTreeB, setGraftTreeB] = useState<string>("peach_tree");
  const [compendiumFilter, setCompendiumFilter] = useState<"all" | "fog" | "hinted" | "discovered">(
    "all",
  );
  const [l3Tab, setL3Tab] = useState<
    | "farming"
    | "fishing"
    | "foraging"
    | "inventory"
    | "craft"
    | "tasks"
    | "wonder"
    | "tech"
    | "compendium"
  >("farming");
  const [invFilter, setInvFilter] = useState<"all" | "crop" | "fish" | "forage" | "curio">("all");
  const [techBranch, setTechBranch] = useState<string>("all");
  const dragRef = useRef<{
    pointerId: number;
    startScreenX: number;
    startScreenY: number;
    winX: number | null;
    winY: number | null;
    didDrag: boolean;
  } | null>(null);

  const refreshDrawer = useCallback(async () => {
    const next = await fetchDrawerQuick();
    let effectiveEraMode = eraMode;
    if (next) {
      setDrawer(next);
      setHud(next.hud);
      if (next.hud.era6_unlocked && !era6AutoSwitchedRef.current) {
        era6AutoSwitchedRef.current = true;
        effectiveEraMode = "era6";
        setEraMode("era6");
      } else if (next.hud.era5_unlocked && !era5AutoSwitchedRef.current) {
        era5AutoSwitchedRef.current = true;
        effectiveEraMode = "era5";
        setEraMode("era5");
      } else if (next.hud.era4_unlocked && !era4AutoSwitchedRef.current) {
        era4AutoSwitchedRef.current = true;
        effectiveEraMode = "era4";
        setEraMode("era4");
      } else if (next.hud.era3_unlocked && !era3AutoSwitchedRef.current) {
        era3AutoSwitchedRef.current = true;
        effectiveEraMode = "era3";
        setEraMode("era3");
      } else if (next.hud.era2_unlocked && !era2AutoSwitchedRef.current) {
        era2AutoSwitchedRef.current = true;
        effectiveEraMode = "era2";
        setEraMode("era2");
      }
    }
    if (route !== "l3") return;

    if (next?.hud.era6_unlocked && effectiveEraMode === "era6") {
      const ov6Promise = fetchEra6OverviewPanel();
      if (era6Tab === "grid_fusion" || era6Tab === "compute_scripts") {
        const [ov, gc] = await Promise.all([ov6Promise, fetchEra6GridComputePanel()]);
        if (ov) setEra6Overview(ov);
        if (gc) setEra6GridCompute(gc);
      } else if (era6Tab === "central_bank") {
        const [ov, bw] = await Promise.all([ov6Promise, fetchEra6BankWarehousePanel()]);
        if (ov) setEra6Overview(ov);
        if (bw) setEra6BankWarehouse(bw);
      } else if (era6Tab === "vertical_farm_genetics" || era6Tab === "university_frontier") {
        const [ov, fu] = await Promise.all([ov6Promise, fetchEra6FarmUniversityPanel()]);
        if (ov) setEra6Overview(ov);
        if (fu) setEra6FarmUniversity(fu);
      } else if (era6Tab === "reincarnation_challenges" || era6Tab === "timelines_multiverse") {
        const [ov, pt, ws] = await Promise.all([
          ov6Promise,
          fetchEra6PrestigeTimelinesPanel(),
          fetchEra6WondersSparkPanel(),
        ]);
        if (ov) setEra6Overview(ov);
        if (pt) setEra6PrestigeTimelines(pt);
        if (ws) setEra6WondersSpark(ws);
      } else if (era6Tab === "council_expedition") {
        const [ov, ce] = await Promise.all([ov6Promise, fetchEra6CouncilExpeditionPanel()]);
        if (ov) setEra6Overview(ov);
        if (ce) setEra6CouncilExpedition(ce);
      } else if (era6Tab === "wonders_spark") {
        const [ov, ws] = await Promise.all([ov6Promise, fetchEra6WondersSparkPanel()]);
        if (ov) setEra6Overview(ov);
        if (ws) setEra6WondersSpark(ws);
      } else if (era6Tab === "e6_tech") {
        const [ov, tp] = await Promise.all([ov6Promise, fetchEra6TechPanel()]);
        if (ov) setEra6Overview(ov);
        if (tp) setEra6Tech(tp);
      } else if (era6Tab === "e6_compendium") {
        const [ov, cp, hc] = await Promise.all([
          ov6Promise,
          fetchEra6CompendiumPanel(),
          fetchHeirloomChroniclePanel(),
        ]);
        if (ov) setEra6Overview(ov);
        if (cp) setEra6Compendium(cp);
        if (hc) setHeirloomPanel(hc);
      }
      return;
    }

    if (next?.hud.era5_unlocked && effectiveEraMode === "era5") {
      const ov5Promise = fetchEra5OverviewPanel();
      if (era5Tab === "provinces") {
        const [ov, pr] = await Promise.all([ov5Promise, fetchEra5ProvincesPanel()]);
        if (ov) setEra5Overview(ov);
        if (pr) setEra5Provinces(pr);
      } else if (era5Tab === "imperial_warehouse") {
        const [ov, fw] = await Promise.all([ov5Promise, fetchEra5FuturesWarehousePanel()]);
        if (ov) setEra5Overview(ov);
        if (fw) setEra5FuturesWarehouse(fw);
      } else if (era5Tab === "heavy_industry") {
        const [ov, hi] = await Promise.all([ov5Promise, fetchEra5HeavyIndustryPanel()]);
        if (ov) setEra5Overview(ov);
        if (hi) setEra5HeavyIndustry(hi);
      } else if (era5Tab === "railways_governors") {
        const [ov, rg, pr] = await Promise.all([
          ov5Promise,
          fetchEra5RailwaysGovernorsPanel(),
          fetchEra5ProvincesPanel(),
        ]);
        if (ov) setEra5Overview(ov);
        if (rg) setEra5RailwaysGovernors(rg);
        if (pr) setEra5Provinces(pr);
      } else if (era5Tab === "cabinet_policy") {
        const [ov, cp] = await Promise.all([ov5Promise, fetchEra5CabinetPolicyPanel()]);
        if (ov) setEra5Overview(ov);
        if (cp) setEra5CabinetPolicy(cp);
      } else if (era5Tab === "diplomacy_museum") {
        const [ov, dm] = await Promise.all([ov5Promise, fetchEra5DiplomacyMuseumPanel()]);
        if (ov) setEra5Overview(ov);
        if (dm) setEra5DiplomacyMuseum(dm);
      } else if (era5Tab === "ocean_voyage") {
        const [ov, ovoy] = await Promise.all([ov5Promise, fetchEra5OceanVoyagePanel()]);
        if (ov) setEra5Overview(ov);
        if (ovoy) setEra5OceanVoyage(ovoy);
      } else if (era5Tab === "frontier") {
        const [ov, fr] = await Promise.all([ov5Promise, fetchEra5FrontierPanel()]);
        if (ov) setEra5Overview(ov);
        if (fr) setEra5Frontier(fr);
      } else if (era5Tab === "wonders") {
        const [ov, wd] = await Promise.all([ov5Promise, fetchEra5WondersPanel()]);
        if (ov) setEra5Overview(ov);
        if (wd) setEra5Wonders(wd);
      } else if (era5Tab === "e5_tech") {
        const [ov, tp] = await Promise.all([ov5Promise, fetchEra5TechPanel()]);
        if (ov) setEra5Overview(ov);
        if (tp) setEra5Tech(tp);
      } else if (era5Tab === "e5_compendium") {
        const [ov, cp, hc] = await Promise.all([
          ov5Promise,
          fetchEra5CompendiumPanel(),
          fetchHeirloomChroniclePanel(),
        ]);
        if (ov) setEra5Overview(ov);
        if (cp) setEra5Compendium(cp);
        if (hc) setHeirloomPanel(hc);
      }
      return;
    }

    if (next?.hud.era4_unlocked && effectiveEraMode === "era4") {
      const ov4Promise = fetchEra4OverviewPanel();
      if (era4Tab === "city_grid") {
        const [ov, gr] = await Promise.all([ov4Promise, fetchEra4GridPanel()]);
        if (ov) setEra4Overview(ov);
        if (gr) setEra4Grid(gr);
      } else if (era4Tab === "steam_factories") {
        const [ov, st] = await Promise.all([ov4Promise, fetchEra4SteamPanel()]);
        if (ov) setEra4Overview(ov);
        if (st) setEra4Steam(st);
      } else if (era4Tab === "trade_warehouse") {
        const [ov, tr] = await Promise.all([ov4Promise, fetchEra4TradePanel()]);
        if (ov) setEra4Overview(ov);
        if (tr) setEra4Trade(tr);
      } else if (era4Tab === "bank_bonds") {
        const [ov, bk] = await Promise.all([ov4Promise, fetchEra4BankPanel()]);
        if (ov) setEra4Overview(ov);
        if (bk) setEra4Bank(bk);
      } else if (era4Tab === "legacy_prestige") {
        const [ov, pr] = await Promise.all([ov4Promise, fetchEra4PrestigePanel()]);
        if (ov) setEra4Overview(ov);
        if (pr) setEra4Prestige(pr);
      } else if (era4Tab === "scripting") {
        const [ov, sc] = await Promise.all([ov4Promise, fetchEra4ScriptingPanel()]);
        if (ov) setEra4Overview(ov);
        if (sc) setEra4Scripting(sc);
      } else if (era4Tab === "guilds_notables") {
        const [ov, gu, nt] = await Promise.all([ov4Promise, fetchEra4GuildsPanel(), fetchEra4NotablesPanel()]);
        if (ov) setEra4Overview(ov);
        if (gu) setEra4Guilds(gu);
        if (nt) setEra4Notables(nt);
      } else if (era4Tab === "print_luxury") {
        const [ov, pl] = await Promise.all([ov4Promise, fetchEra4PrintLuxuryPanel()]);
        if (ov) setEra4Overview(ov);
        if (pl) setEra4PrintLuxury(pl);
      } else if (era4Tab === "army_council") {
        const [ov, mc] = await Promise.all([ov4Promise, fetchEra4MilitaryCouncilPanel()]);
        if (ov) setEra4Overview(ov);
        if (mc) setEra4MilitaryCouncil(mc);
      } else if (era4Tab === "e4_tech" || era4Tab === "e4_compendium") {
        const [ov, pg, hc] = await Promise.all([
          ov4Promise,
          fetchEra4ProgressionPanel(),
          era4Tab === "e4_compendium" ? fetchHeirloomChroniclePanel() : Promise.resolve(null),
        ]);
        if (ov) setEra4Overview(ov);
        if (pg) setEra4Progression(pg);
        if (hc) setHeirloomPanel(hc);
      }
      return;
    }

    if (next?.hud.era3_unlocked && effectiveEraMode === "era3") {
      const ov3Promise = fetchEra3OverviewPanel();
      if (era3Tab === "wilderness") {
        const [ov, w] = await Promise.all([ov3Promise, fetchEra3WildernessPanel()]);
        if (ov) setEra3Overview(ov);
        if (w) setEra3Wilderness(w);
      } else if (era3Tab === "metallurgy") {
        const [ov, m] = await Promise.all([ov3Promise, fetchEra3MetallurgyPanel()]);
        if (ov) setEra3Overview(ov);
        if (m) setEra3Metallurgy(m);
      } else if (era3Tab === "hydro") {
        const [ov, h] = await Promise.all([ov3Promise, fetchEra3HydroPanel()]);
        if (ov) setEra3Overview(ov);
        if (h) setEra3Hydro(h);
      } else if (era3Tab === "shipping") {
        const [ov, s] = await Promise.all([ov3Promise, fetchEra3ShippingPanel()]);
        if (ov) setEra3Overview(ov);
        if (s) setEra3Shipping(s);
      } else if (era3Tab === "market_warehouse") {
        const [ov, mk] = await Promise.all([ov3Promise, fetchEra3MarketPanel()]);
        if (ov) setEra3Overview(ov);
        if (mk) setEra3Market(mk);
      } else if (era3Tab === "civic") {
        const [ov, cv] = await Promise.all([ov3Promise, fetchEra3CivicPanel()]);
        if (ov) setEra3Overview(ov);
        if (cv) setEra3Civic(cv);
      } else if (era3Tab === "research") {
        const [ov, rs] = await Promise.all([ov3Promise, fetchEra3ResearchPanel()]);
        if (ov) setEra3Overview(ov);
        if (rs) setEra3Research(rs);
      } else if (era3Tab === "militia") {
        const [ov, ml] = await Promise.all([ov3Promise, fetchEra3MilitiaPanel()]);
        if (ov) setEra3Overview(ov);
        if (ml) setEra3Militia(ml);
      } else if (era3Tab === "governance") {
        const [ov, gv] = await Promise.all([ov3Promise, fetchEra3GovernancePanel()]);
        if (ov) setEra3Overview(ov);
        if (gv) setEra3Governance(gv);
      } else if (era3Tab === "e3_tech" || era3Tab === "e3_compendium") {
        const [ov, pr, hc] = await Promise.all([
          ov3Promise,
          fetchEra3ProgressionPanel(),
          era3Tab === "e3_compendium" ? fetchHeirloomChroniclePanel() : Promise.resolve(null),
        ]);
        if (ov) setEra3Overview(ov);
        if (pr) setEra3Progression(pr);
        if (hc) setHeirloomPanel(hc);
      }
      return;
    }

    if (next?.hud.era2_unlocked && effectiveEraMode === "era2") {
      const ovPromise = fetchEra2OverviewPanel();
      if (era2Tab === "trusteeship") {
        const [ov, tr] = await Promise.all([ovPromise, fetchEra2TrusteeshipPanel()]);
        if (ov) setEra2Overview(ov);
        if (tr) setEra2Trusteeship(tr);
      } else if (era2Tab === "livestock") {
        const [ov, ls] = await Promise.all([ovPromise, fetchEra2LivestockPanel()]);
        if (ov) setEra2Overview(ov);
        if (ls) setEra2Livestock(ls);
      } else if (era2Tab === "workshops") {
        const [ov, ws] = await Promise.all([ovPromise, fetchEra2WorkshopsPanel()]);
        if (ov) setEra2Overview(ov);
        if (ws) setEra2Workshops(ws);
      } else if (era2Tab === "cellar") {
        const [ov, cl] = await Promise.all([ovPromise, fetchEra2CellarPanel()]);
        if (ov) setEra2Overview(ov);
        if (cl) setEra2Cellar(cl);
      } else if (era2Tab === "kitchen") {
        const [ov, kt] = await Promise.all([ovPromise, fetchEra2KitchenPanel()]);
        if (ov) setEra2Overview(ov);
        if (kt) setEra2Kitchen(kt);
      } else if (era2Tab === "crafts") {
        const [ov, cr] = await Promise.all([ovPromise, fetchEra2CraftsPanel()]);
        if (ov) setEra2Overview(ov);
        if (cr) setEra2Crafts(cr);
      } else if (era2Tab === "greenhouse") {
        const [ov, gh] = await Promise.all([ovPromise, fetchEra2GreenhousePanel()]);
        if (ov) setEra2Overview(ov);
        if (gh) setEra2Greenhouse(gh);
      } else if (era2Tab === "commerce") {
        const [ov, cm, tr] = await Promise.all([
          ovPromise,
          fetchEra2CommercePanel(),
          fetchEra2TrusteeshipPanel(),
        ]);
        if (ov) setEra2Overview(ov);
        if (cm) setEra2Commerce(cm);
        if (tr) setEra2Trusteeship(tr);
      } else if (era2Tab === "manor") {
        const [ov, mn] = await Promise.all([ovPromise, fetchEra2ManorPanel()]);
        if (ov) setEra2Overview(ov);
        if (mn) setEra2Manor(mn);
      } else if (era2Tab === "e2_tech") {
        const [ov, tk] = await Promise.all([ovPromise, fetchEra2TechPanel()]);
        if (ov) setEra2Overview(ov);
        if (tk) setEra2Tech(tk);
      } else if (era2Tab === "e2_compendium") {
        const [ov, cp, hc] = await Promise.all([
          ovPromise,
          fetchEra2CompendiumPanel(),
          fetchHeirloomChroniclePanel(),
        ]);
        if (ov) setEra2Overview(ov);
        if (cp) setEra2Compendium(cp);
        if (hc) setHeirloomPanel(hc);
      } else if (era2Tab === "warehouse") {
        const [ov, wh] = await Promise.all([ovPromise, fetchEra2WarehousePanel()]);
        if (ov) setEra2Overview(ov);
        if (wh) setEra2Warehouse(wh);
      }
      return;
    }

    if (l3Tab === "farming") {
      const [f, inv] = await Promise.all([fetchFarmingPanel(), fetchInventoryPanel()]);
      if (f) setFarming(f);
      if (inv) setInventory(inv);
    } else if (l3Tab === "fishing") {
      const fi = await fetchFishingPanel();
      if (fi) setFishing(fi);
    } else if (l3Tab === "foraging") {
      const [fo, co] = await Promise.all([fetchForagingPanel(), fetchCompanionsPanel()]);
      if (fo) setForagingPanel(fo);
      if (co) setCompanionsPanel(co);
    } else if (l3Tab === "inventory") {
      const inv = await fetchInventoryPanel();
      if (inv) setInventory(inv);
    } else if (l3Tab === "craft") {
      const [cr, ec] = await Promise.all([fetchCraftPanel(), fetchEcologyPanel()]);
      if (cr) setCraftPanel(cr);
      if (ec) setEcologyPanel(ec);
    } else if (l3Tab === "tasks") {
      const ta = await fetchTasksPanel();
      if (ta) setTasksPanel(ta);
    } else if (l3Tab === "wonder") {
      const [wo, inv] = await Promise.all([fetchWonderPanel(), fetchInventoryPanel()]);
      if (wo) setWonderPanel(wo);
      if (inv) setInventory(inv);
    } else if (l3Tab === "tech") {
      const te = await fetchTechPanel();
      if (te) setTechPanel(te);
    } else if (l3Tab === "compendium") {
      const [cmp, hc] = await Promise.all([fetchCompendiumPanel(), fetchHeirloomChroniclePanel()]);
      if (cmp) setCompendiumPanel(cmp);
      if (hc) setHeirloomPanel(hc);
    }
  }, [route, eraMode, era2Tab, era3Tab, era4Tab, era5Tab, l3Tab]);

  useEffect(() => {
    document.body.classList.toggle("theme-dim", themeDim);
    document.body.classList.toggle("l3-body", route === "l3");
    try {
      localStorage.setItem("game1_theme_dim", themeDim ? "1" : "0");
    } catch {
      // ignore storage errors
    }
  }, [themeDim, route]);

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    const qEra = params.get("era");
    const qTab = params.get("tab");
    if (qEra === "era1" || qEra === "era2") {
      era2AutoSwitchedRef.current = true;
      setEraMode(qEra);
    }
    if (qTab) {
      if (qEra === "era2") {
        const mapped = qTab === "tech" ? "e2_tech" : qTab === "compendium" ? "e2_compendium" : qTab;
        setEra2Tab(mapped as Era2Tab);
      } else {
        setL3Tab(qTab as typeof l3Tab);
      }
    }
  }, []);

  useEffect(() => {
    const onHashChange = () => setRoute(getRoute());
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  useEffect(() => {
    const timer = window.setInterval(async () => {
      if (!l1HoverPaused) {
        setTickerTick((t) => t + 1);
      }
      if (route === "l2" || route === "l3") {
        await refreshDrawer();
      } else {
        const next = await fetchHudSummary();
        if (next) setHud(next);
      }
    }, 1000);
    return () => window.clearInterval(timer);
  }, [route, l1HoverPaused, refreshDrawer]);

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

  const showToast = useCallback((text: string, ok = true) => {
    setToast({ text, ok });
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 3000);
  }, []);

  const execCommand = useCallback(
    async (cmd: GameCommand | Record<string, unknown>, floatText?: string, evt?: React.MouseEvent) => {
      const res = await sendGameCommand(cmd as GameCommand);
      if (res) showToast(res.message, res.ok);
      if (res?.ok && floatText && evt) {
        spawnFloatGain(floatText, evt.clientX, evt.clientY);
      }
      await refreshDrawer();
      return res;
    },
    [refreshDrawer, showToast]
  );

  const runQuickAction = async (actionId: string) => {
    const cmdMap: Record<string, Record<string, unknown>> = {
      harvest_all: { cmd: "harvest_all", node_group: "farming" },
      irrigate_all: { cmd: "irrigate_all" },
      sell_warehouse: { cmd: "sell_all", category: null },
      claim_all_tasks: { cmd: "claim_all_tasks" },
      open_bottle: { cmd: "open_bottle" },
      focus_overdrive: { cmd: "activate_focus_overdrive" },
      consume_flux: { cmd: "consume_offline_flux", secs: 300 },
      brew_tea: { cmd: "brew_tea", tea_id: "" },
      resolve_traveler: { cmd: "resolve_traveler", choice: 0 },
      weather_guess: { cmd: "place_weather_guess", weather_kind: "hint" },
      e2_sell_goods: { cmd: "sell_all_era2_goods" },
      e2_harvest_barns: { cmd: "harvest_all_barns" },
      e2_sell_overflow: { cmd: "sell_all_era2_overflow" },
      e2_uncork_cellar: { cmd: "uncork_all_ready_cellar" },
      e2_overdrive: { cmd: "era2_focus_overdrive" },
      e2_salon: { cmd: "start_tasting_salon" },
      e2_auction: { cmd: "start_private_auction" },
      e3_collect_all: { cmd: "collect_era3_all_outputs" },
      e3_sell_overflow: { cmd: "sell_all_era3_overflow" },
      e3_overdrive: { cmd: "era3_focus_overdrive" },
      e3_open_box: { cmd: "open_era3_mystery_box", box_id: "mbox_01" },
      e3_claim_loot: { cmd: "claim_era3_battle_loot" },
      e5_harvest_provinces: { cmd: "harvest_era5_provinces" },
      e5_sell_overflow: { cmd: "sell_all_era5_overflow" },
      e5_futures_lock: { cmd: "era5_focus_futures_insider_lock" },
      e5_spy_lightning: { cmd: "era5_focus_spy_lightning" },
      e5_collect_frontier: { cmd: "collect_era5_frontier_rewards" },
      e5_wonder_rush: { cmd: "era5_focus_wonder_rush" },
      e6_sell_overflow: { cmd: "sell_all_era6_overflow" },
      e6_synchronous_warp: { cmd: "era6_focus_synchronous_warp" },
      e6_quantum_overclock: { cmd: "era6_focus_quantum_overclock" },
      e6_gene_lossless_fusion: { cmd: "era6_focus_gene_lossless_fusion" },
      e6_claim_expedition: { cmd: "collect_era6_expedition_rewards" },
      e6_orbital_strike: { cmd: "era6_focus_orbital_strike" },
    };
    const cmd = cmdMap[actionId];
    if (!cmd) return;
    await sendGameCommand(cmd as GameCommand);
    await refreshDrawer();
  };

  if (route === "l1") {
    const frame = Math.floor(tickerTick / 3) % 4;
    const rightText = formatL1Ticker(hud, frame);
    const hasAlert = Boolean(hud.offline_digest_pending_label) || (hud.ready_heirloom_count ?? 0) > 0 || (hud.era2_unlocked
      ? Boolean(
          (hud.era2_pending_count ?? 0) > 0 ||
            (hud.era2_workforce_idle ?? 0) > 0 ||
            (hud.era2_highlight_hint ?? "").includes("可")
        )
      : hud.pending_count > 0 || hud.bottle_count > 0 || hud.workforce_idle > 0 || hud.has_traveler);
    const focusColor =
      hud.focus_pct >= 70
        ? "var(--amber-600)"
        : hud.focus_pct >= 30
          ? "var(--sage-600)"
          : "var(--ink-muted)";

    return (
      <div
        className={`l1-bar ${hasAlert ? "alert-state" : ""}`}
        style={{ opacity: OPACITIES[opacityIdx] }}
        title="单击展开快捷操作栏 | 双击打开控制台 | 悬停暂停轮播 | Alt+单击调透明度"
        onMouseEnter={() => setL1HoverPaused(true)}
        onMouseLeave={() => setL1HoverPaused(false)}
        onPointerDown={(e) => {
          if (e.button === 0 && !e.altKey) {
            e.currentTarget.setPointerCapture(e.pointerId);
            const state = {
              pointerId: e.pointerId,
              startScreenX: e.screenX,
              startScreenY: e.screenY,
              winX: null as number | null,
              winY: null as number | null,
              didDrag: false,
            };
            dragRef.current = state;
            void getL1Position().then((pos) => {
              if (pos && dragRef.current === state) {
                state.winX = pos[0];
                state.winY = pos[1];
              }
            });
          }
        }}
        onPointerMove={(e) => {
          const st = dragRef.current;
          if (!st || st.pointerId !== e.pointerId) return;
          const dx = e.screenX - st.startScreenX;
          const dy = e.screenY - st.startScreenY;
          if (!st.didDrag && Math.hypot(dx, dy) > 4) {
            st.didDrag = true;
          }
          if (st.didDrag && st.winX != null && st.winY != null) {
            const dpr = window.devicePixelRatio || 1;
            const nx = Math.round(st.winX + dx * dpr);
            const ny = Math.round(st.winY + dy * dpr);
            void moveL1To(nx, ny);
          }
        }}
        onPointerUp={(e) => {
          const st = dragRef.current;
          if (!st || st.pointerId !== e.pointerId) return;
          if (e.currentTarget.hasPointerCapture(e.pointerId)) {
            e.currentTarget.releasePointerCapture(e.pointerId);
          }
          dragRef.current = null;
          if (st.didDrag) {
            void snapL1ToEdge();
          } else if (e.button === 0 && !e.altKey) {
            if (l1ClickTimerRef.current) window.clearTimeout(l1ClickTimerRef.current);
            l1ClickTimerRef.current = window.setTimeout(() => {
              void toggleL2Drawer();
            }, 180);
          }
        }}
        onPointerCancel={(e) => {
          const st = dragRef.current;
          if (st && st.pointerId === e.pointerId) {
            if (e.currentTarget.hasPointerCapture(e.pointerId)) {
              e.currentTarget.releasePointerCapture(e.pointerId);
            }
            dragRef.current = null;
            if (st.didDrag) {
              void snapL1ToEdge();
            }
          }
        }}
        onDoubleClick={() => {
          if (l1ClickTimerRef.current) window.clearTimeout(l1ClickTimerRef.current);
          void openL3Console();
        }}
        onClick={(e) => {
          if (e.altKey) {
            setOpacityIdx((i) => (i + 1) % OPACITIES.length);
          }
        }}
      >
        <span className="l1-left tabular">
          <span style={{ color: "var(--sage-600)", display: "inline-flex" }}>
            {hud.era2_unlocked ? <HomeIcon size={12} /> : <SproutIcon size={12} />}
          </span>
          <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
            {hud.era6_unlocked
              ? `文明 · ${hud.global_credits_display ?? "0"}`
              : hud.era5_unlocked
                ? `邦国 · ${hud.treasury_pounds_display ?? "0"}`
                : hud.era4_unlocked
                  ? `商埠 · ${hud.guild_gold_display ?? "0"}`
                  : hud.era3_unlocked
                    ? `村落 · ${hud.town_coins_display ?? "0"}`
                    : hud.era2_unlocked
                      ? `庄园 · ${hud.silver_display ?? "0"}`
                      : `${hud.season_label}${hud.weather_label !== "晴朗" ? `·${hud.weather_label}` : ""} · ${hud.coin_display}`}
          </span>
        </span>
        <span className={`l1-right tabular ${hasAlert ? "alert" : ""}`}>
          {hasAlert && <span className="pulse-dot" />}
          <span>{rightText}</span>
          <span className="l1-dots" aria-hidden="true">
            {[0, 1, 2, 3].map((idx) => (
              <span
                key={idx}
                className={`l1-dot ${idx === frame ? "active" : ""} ${idx === frame && hasAlert ? "alert" : ""}`}
              />
            ))}
          </span>
        </span>
        <div
          className="l1-focus-hairline"
          style={{ width: `${hud.focus_pct}%`, background: focusColor }}
        />
      </div>
    );
  }

  if (route === "l2") {
    const isEra6 = Boolean(drawer.hud.era6_unlocked);
    const isEra5 = !isEra6 && Boolean(drawer.hud.era5_unlocked);
    const isEra4 = !isEra6 && !isEra5 && Boolean(drawer.hud.era4_unlocked);
    const isEra3 = !isEra6 && !isEra5 && !isEra4 && Boolean(drawer.hud.era3_unlocked);
    const isEra2 = !isEra6 && !isEra5 && !isEra4 && !isEra3 && Boolean(drawer.hud.era2_unlocked);
    const wfAlloc = isEra6
      ? drawer.hud.era6_workforce_allocated ?? 0
      : isEra5
        ? drawer.hud.era5_workforce_allocated ?? 0
        : isEra4
          ? drawer.hud.era4_workforce_allocated ?? 0
          : isEra3
            ? drawer.hud.era3_workforce_allocated ?? 0
            : isEra2
              ? drawer.hud.era2_workforce_allocated ?? 0
              : drawer.hud.workforce_allocated;
    const wfCap = isEra6
      ? drawer.hud.era6_workforce_capacity ?? 100
      : isEra5
        ? drawer.hud.era5_workforce_capacity ?? 50
        : isEra4
          ? drawer.hud.era4_workforce_capacity ?? 500
          : isEra3
            ? drawer.hud.era3_workforce_capacity ?? 30
            : isEra2
              ? drawer.hud.era2_workforce_capacity ?? 12
              : drawer.hud.workforce_capacity;
    const wfIdle = isEra6
      ? drawer.hud.era6_workforce_idle ?? 0
      : isEra5
        ? drawer.hud.era5_workforce_idle ?? 0
        : isEra4
          ? drawer.hud.era4_workforce_idle ?? 0
          : isEra3
            ? drawer.hud.era3_workforce_idle ?? 0
            : isEra2
              ? drawer.hud.era2_workforce_idle ?? 0
              : drawer.hud.workforce_idle;
    const eCur = isEra6
      ? drawer.hud.singularity_pulse ?? 0
      : isEra5
        ? drawer.hud.executive_energy ?? 0
        : isEra4
          ? drawer.hud.overclock_energy ?? 0
          : isEra3
            ? drawer.hud.collective_flow_energy ?? 0
            : isEra2
              ? drawer.hud.craftsmanship_energy ?? 0
              : drawer.hud.workflow_energy;
    const eMax = isEra6
      ? drawer.hud.singularity_pulse_max ?? 400
      : isEra5
        ? drawer.hud.executive_energy_max ?? 300
        : isEra4
          ? drawer.hud.overclock_energy_max ?? 250
          : isEra3
            ? drawer.hud.collective_flow_energy_max ?? 200
            : isEra2
              ? drawer.hud.craftsmanship_energy_max ?? 150
              : drawer.hud.workflow_energy_max;

    return (
      <div className="l2-drawer">
        {/* 1. Header */}
        <div className="l2-header">
          <span className="l2-header-title">
            <span style={{ color: "var(--sage-600)", display: "inline-flex" }}>
              {isEra4 || isEra2 ? <HomeIcon size={13} /> : <SproutIcon size={13} />}
            </span>
            <span>
              {isEra6
                ? `人类文明 · 算力 ${drawer.hud.era6_flops_display ?? "0"}`
                : isEra5
                  ? `铁血邦国 · 软实力 ${drawer.hud.era5_soft_power_display ?? "0"}`
                  : isEra4
                    ? `商业城镇 · 士气 ${drawer.hud.era4_morale_pct ?? 120}%`
                    : isEra3
                      ? `繁荣村庄 · 士气 ${drawer.hud.era3_morale_pct ?? 100}%`
                      : isEra2
                        ? `自给家园 · ${drawer.hud.era2_nobility_title ?? "庄园"}`
                        : `一亩农田 · ${drawer.hud.season_label}`}
            </span>
          </span>
          <span className="l2-header-rate tabular">
            {isEra6
              ? `${drawer.hud.global_credits_display ?? "0"} 信用点`
              : isEra5
                ? `${drawer.hud.treasury_pounds_display ?? "0"} 金镑`
                : isEra4
                  ? `${drawer.hud.guild_gold_display ?? "0"} 金币`
                  : isEra3
                    ? `${drawer.hud.town_coins_display ?? "0"} 通宝`
                    : isEra2
                      ? `${drawer.hud.era2_rate_display ?? "0/s"} · ${drawer.hud.silver_display ?? "0"} 银`
                      : `${drawer.hud.rate_display} · ${drawer.hud.coin_display} 铜`}
          </span>
        </div>

        {/* 2. Micro Status Bar */}
        <div className="l2-micro-bar tabular">
          <span
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 4,
              color: wfIdle > 0 ? "var(--amber-600)" : "var(--ink-secondary)",
              fontWeight: wfIdle > 0 ? 600 : 500,
            }}
          >
            <UsersIcon size={11} />
            {isEra3 ? "村民" : isEra2 ? "雇工" : "人口"} {wfAlloc}/{wfCap}
            {wfIdle > 0 ? ` (闲${wfIdle})` : ""}
          </span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 3 }}>
            <SparkIcon size={11} style={{ color: "var(--amber-600)" }} />
            {eCur}/{eMax}
          </span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 3, color: "var(--blue-600)" }}>
            <HourglassIcon size={11} />
            {Math.floor(drawer.offline_flux_secs / 60)}m
          </span>
        </div>

        {/* 2.5 Offline Harvest Digest (≥15m) */}
        {drawer.last_offline_report?.show_digest && (
          <OfflineDigestCard
            report={drawer.last_offline_report}
            compact
            onNavigate={(era, tab) => void openL3Console(era, tab)}
            onDismiss={() => void execCommand({ cmd: "dismiss_offline_digest" })}
          />
        )}

        {/* 3. 3x2 Tiered Action Grid */}
        <div className="l2-actions">
          {drawer.quick_actions.slice(0, 6).map((act) => {
            const isPrimary = act.enabled && act.priority === "primary";
            const sub = act.sub_label ?? act.badge ?? "";
            return (
              <button
                key={act.id}
                type="button"
                className={`l2-act-btn pressable ${isPrimary ? "primary" : ""}`}
                disabled={!act.enabled}
                onClick={() => void runQuickAction(act.id)}
              >
                <span className="l2-act-label">{act.label}</span>
                {sub && <span className="l2-act-sub tabular">{sub}</span>}
              </button>
            );
          })}
        </div>

        {/* 4. 5-Line Semantic Event Feed (Click to Deep-Link L3) */}
        <div className="l2-events">
          {drawer.recent_events.slice(0, 5).map((ev, idx) => {
            const lvl = ev.level === "gold" || ev.level === "sage" || ev.level === "blue" ? ev.level : "muted";
            return (
              <button
                key={`${ev.ts_ms}-${idx}`}
                type="button"
                className="l2-ev-link"
                title="点击直达 L3 对应业务页签"
                onClick={() =>
                  void openL3Console(
                    isEra6
                      ? "era6"
                      : isEra5
                        ? "era5"
                        : isEra4
                          ? "era4"
                          : isEra3
                            ? "era3"
                            : isEra2
                              ? "era2"
                              : "era1",
                    ev.target_tab ?? undefined,
                  )
                }
              >
                <span className={`l2-ev-dot ${lvl}`} />
                <span className="l2-ev-text">{ev.text}</span>
              </button>
            );
          })}
        </div>

        {/* 5. Footer */}
        <div className="l2-footer">
          <span className="l2-hint">
            {isEra2
              ? drawer.era2_next_unlock_hint
                ? `下项：${drawer.era2_next_unlock_hint}`
                : drawer.hud.era2_highlight_hint ?? "点击动态可直达庄园对应页签"
              : drawer.next_unlock_hint
                ? `下项：${drawer.next_unlock_hint}`
                : "全板块已解锁，挂机稳步增值中"}
          </span>
          <button
            type="button"
            className="l2-console-btn"
            onClick={() => void openL3Console(isEra2 ? "era2" : "era1")}
          >
            <span>控制台</span>
            <ArrowUpRightIcon size={11} />
          </button>
        </div>
      </div>
    );
  }

  const unlockedTabs = drawer.unlocked_tabs?.length ? drawer.unlocked_tabs : ["farming", "inventory", "compendium"];
  const activeTab = unlockedTabs.includes(l3Tab) ? l3Tab : "farming";
  const seedCountMap: Record<string, number> = {};
  for (const s of inventory?.seeds ?? []) {
    seedCountMap[s.crop_id] = s.count;
  }

  const filteredItems =
    inventory?.items.filter((item) => invFilter === "all" || item.category === invFilter) ?? [];
  const filteredTechs =
    techPanel?.techs.filter((t) => techBranch === "all" || t.branch === techBranch) ?? [];

  const e1Alloc = (id: string) =>
    drawer.workforce.allocations.find((a) => a.node_id === id)?.allocated ?? 0;
  const e2Alloc = (id: string) =>
    era2Overview?.workforce.allocations.find((a) => a.node_id === id)?.allocated ?? 0;
  const e3Alloc = (id: string) =>
    era3Overview?.workforce.allocations.find((a) => a.node_id === id)?.allocated ?? 0;
  const e2Idle = era2Overview?.workforce.idle_count ?? 0;
  const e3Idle = era3Overview?.workforce.idle_count ?? 0;
  const readyHeirloomBadge = (drawer.hud.ready_heirloom_count ?? 0) > 0
    ? `封存${drawer.hud.ready_heirloom_count}`
    : null;

  const isEra6Active = Boolean(drawer.hud.era6_unlocked && eraMode === "era6");
  const era6UnlockedTabs = era6Overview?.unlocked_tabs ?? drawer.era6_unlocked_tabs ?? ["grid_fusion", "central_bank", "e6_compendium"];
  const era6NavGroups: NavGroupDef[] = [
    {
      title: "能源算力与前沿",
      items: [
        {
          id: "grid_fusion",
          label: "全球电网与核聚变",
          badge: era6GridCompute ? `${era6GridCompute.redundancy_pct.toFixed(0)}%` : "",
        },
        {
          id: "compute_scripts",
          label: "算力中心与嵌套脚本",
          badge: era6GridCompute ? `${era6GridCompute.unlocked_script_slots}/36` : "",
        },
        {
          id: "vertical_farm_genetics",
          label: "基因编辑与垂直农场",
          badge: era6FarmUniversity ? `${era6FarmUniversity.vertical_farm_layers}层` : "",
        },
        { id: "university_frontier", label: "大学城与前沿矩阵" },
      ].filter((it) => era6UnlockedTabs.includes(it.id)),
    },
    {
      title: "央行奇观与全球治理",
      items: [
        { id: "central_bank", label: "全球大仓与央行衍生品" },
        { id: "wonders_spark", label: "世界奇观与火种塔" },
        {
          id: "council_expedition",
          label: "全球理事会与禁区远征",
          badge: era6CouncilExpedition ? `${era6CouncilExpedition.max_stage_cleared}/150` : "",
        },
      ].filter((it) => era6UnlockedTabs.includes(it.id)),
    },
    {
      title: "重演时间线与图鉴",
      items: [
        { id: "reincarnation_challenges", label: "文明重演与星级挑战" },
        { id: "e6_tech", label: "文明科技" },
        { id: "e6_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
        { id: "timelines_multiverse", label: "多时间线与多元宇宙" },
      ].filter((it) => era6UnlockedTabs.includes(it.id)),
    },
  ];

  const isEra5Active = Boolean(drawer.hud.era5_unlocked && eraMode === "era5");
  const era5UnlockedTabs = era5Overview?.unlocked_tabs ?? drawer.era5_unlocked_tabs ?? ["provinces", "imperial_warehouse", "e5_compendium"];
  const era5NavGroups: NavGroupDef[] = [
    {
      title: "行省与重工产线",
      items: [
        { id: "provinces", label: "六大生态行省", badge: era5Provinces ? `${era5Provinces.opened_count}/6` : "" },
        { id: "heavy_industry", label: "石化与稀金属重工" },
        { id: "railways_governors", label: "跨省铁路与总督AI" },
        { id: "wonders", label: "大工程与世界奇观" },
      ].filter((it) => era5UnlockedTabs.includes(it.id)),
    },
    {
      title: "期货外交与海陆军",
      items: [
        { id: "imperial_warehouse", label: "帝国大仓与期货终端" },
        { id: "cabinet_policy", label: "内阁政体与国策" },
        { id: "frontier", label: "百关铁血边疆", badge: drawer.hud.era5_frontier_stage ? `${drawer.hud.era5_frontier_stage}/100` : "" },
        { id: "diplomacy_museum", label: "外交谍战与博物院" },
        { id: "ocean_voyage", label: "大航海远洋舰队" },
      ].filter((it) => era5UnlockedTabs.includes(it.id)),
    },
    {
      title: "科技与收集总库",
      items: [
        { id: "e5_tech", label: "邦国科技" },
        { id: "e5_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
      ].filter((it) => era5UnlockedTabs.includes(it.id)),
    },
  ];

  const isEra4Active = Boolean(drawer.hud.era4_unlocked && eraMode === "era4");
  const era4UnlockedTabs = era4Overview?.unlocked_tabs ?? drawer.era4_unlocked_tabs ?? ["city_grid", "trade_warehouse", "e4_compendium"];
  const era4NavGroups: NavGroupDef[] = [
    {
      title: "核心产线与空间",
      items: [
        { id: "city_grid", label: "城区网格与地价", badge: era4Grid ? `${era4Grid.size}×${era4Grid.size}` : "" },
        { id: "steam_factories", label: "煤炭与蒸汽工厂", bottleneck: era4Steam && era4Steam.steam_bar_demand > era4Steam.steam_bar_supply ? "缺汽" : null },
        { id: "print_luxury", label: "印刷报社与精密奢品" },
        { id: "scripting", label: "极客脚本中心" },
      ].filter((it) => era4UnlockedTabs.includes(it.id)),
    },
    {
      title: "经营金融与治理",
      items: [
        {
          id: "trade_warehouse",
          label: "商埠总仓与城邦贸易",
          bottleneck: era4Trade?.warehouse_items.some((i) => i.sluggish) ? "滞销" : null,
        },
        { id: "bank_bonds", label: "商会银行与债券" },
        { id: "guilds_notables", label: "六大行会与名士" },
        { id: "army_council", label: "正规军团与市政议会", badge: drawer.hud.era4_expedition_stage ? `${drawer.hud.era4_expedition_stage}/60` : "" },
      ].filter((it) => era4UnlockedTabs.includes(it.id)),
    },
    {
      title: "成长转生与收藏",
      items: [
        { id: "legacy_prestige", label: "薪火传承与迁都", badge: drawer.hud.era4_preview_legacy_points ? `+${drawer.hud.era4_preview_legacy_points}` : "" },
        { id: "e4_tech", label: "城镇科技" },
        { id: "e4_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
      ].filter((it) => era4UnlockedTabs.includes(it.id)),
    },
  ];

  const isEra3Active = Boolean(drawer.hud.era3_unlocked && eraMode === "era3");
  const era3UnlockedTabs = era3Overview?.unlocked_tabs ?? drawer.era3_unlocked_tabs ?? ["wilderness", "market_warehouse", "e3_compendium"];
  const era3NavGroups: NavGroupDef[] = [
    {
      title: "核心产线",
      items: [
        {
          id: "wilderness",
          label: "8大野外地图",
          bottleneck: e3Idle > 0 && e3Alloc("miner") + e3Alloc("lumberjack") + e3Alloc("hunter") === 0 ? "0人停摆" : null,
        },
        {
          id: "metallurgy",
          label: "冶金窑炉与铁匠",
          bottleneck: e3Idle > 0 && e3Alloc("smelter") + e3Alloc("blacksmith") === 0 ? "0人停摆" : null,
        },
        {
          id: "hydro",
          label: "水力动能网",
          badge: drawer.hud.era3_hydro_kw ? `${drawer.hud.era3_hydro_kw}kW` : "",
          bottleneck: era3Hydro && era3Hydro.total_demand_kw > era3Hydro.effective_output_kw ? "缺电" : null,
        },
        { id: "shipping", label: "内河造船与航运" },
      ].filter((it) => era3UnlockedTabs.includes(it.id)),
    },
    {
      title: "经营与治理",
      items: [
        {
          id: "market_warehouse",
          label: "村落大仓与大集市",
          bottleneck: era3Market?.items.some((g) => g.quantity > 0 && g.saturation_pct <= 50) ? "滞销" : null,
        },
        { id: "civic", label: "酒馆民生与医馆" },
        { id: "research", label: "学堂科研与考古" },
        { id: "militia", label: "民兵清剿与村规", badge: drawer.hud.era3_combat_stage ? `${drawer.hud.era3_combat_stage}/40` : "" },
        { id: "governance", label: "政务台自动化" },
      ].filter((it) => era3UnlockedTabs.includes(it.id)),
    },
    {
      title: "成长与收藏",
      items: [
        { id: "e3_tech", label: "村落科技" },
        { id: "e3_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
      ].filter((it) => era3UnlockedTabs.includes(it.id)),
    },
  ];

  const isEra2Active = Boolean(drawer.hud.era2_unlocked && eraMode === "era2");
  const era2UnlockedTabs = era2Overview?.unlocked_tabs ?? drawer.era2_unlocked_tabs ?? ["trusteeship", "livestock", "warehouse", "e2_compendium"];
  const era2NavGroups: NavGroupDef[] = [
    {
      title: "核心产线",
      items: [
        { id: "trusteeship", label: "农田托管", badge: "0占" },
        {
          id: "livestock",
          label: "牧场与百兽血统",
          badge: drawer.hud.era2_pending_count || "",
          bottleneck: e2Idle > 0 && e2Alloc("livestock") === 0 ? "0人停摆" : null,
        },
        {
          id: "workshops",
          label: "四系加工坊",
          bottleneck: e2Idle > 0 && e2Alloc("workshops") === 0 ? "0人停摆" : null,
        },
        { id: "cellar", label: "地下陈酿酒窖" },
        { id: "kitchen", label: "灶台料理与套餐" },
        { id: "crafts", label: "纺织印染与手工艺" },
        { id: "greenhouse", label: "温室蜂场与内部物流" },
      ].filter((it) => era2UnlockedTabs.includes(it.id)),
    },
    {
      title: "经营与事件",
      items: [
        {
          id: "warehouse",
          label: "庄园总仓与自由市集",
          badge: era2Warehouse?.total_items || "",
          bottleneck: era2Warehouse?.items.some((i) => i.saturation_pct <= 50) ? "滞销" : null,
        },
        {
          id: "commerce",
          label: "订单沙龙与拍卖",
          badge: era2Commerce?.salon_ready || era2Commerce?.auction_ready ? "就绪" : "",
        },
        { id: "manor", label: "宅院装潢" },
      ].filter((it) => era2UnlockedTabs.includes(it.id)),
    },
    {
      title: "成长与收藏",
      items: [
        { id: "e2_tech", label: "工艺科技" },
        { id: "e2_compendium", label: "线索图鉴", badge: readyHeirloomBadge ?? "" },
      ].filter((it) => era2UnlockedTabs.includes(it.id)),
    },
  ];

  const era1NavGroups: NavGroupDef[] = [
    {
      title: "核心产线",
      items: [
        {
          id: "farming",
          label: "农田与节气",
          badge: drawer.hud.pending_count || "",
          bottleneck: drawer.hud.workforce_idle > 0 && e1Alloc("farming") === 0 ? "0人停摆" : null,
        },
        {
          id: "fishing",
          label: "溪畔垂钓",
          badge: drawer.hud.bottle_count ? `瓶 ${drawer.hud.bottle_count}` : "",
          bottleneck: drawer.hud.workforce_idle > 0 && e1Alloc("fishing") === 0 ? "0人停摆" : null,
        },
        {
          id: "foraging",
          label: "荒野采集与伴侣",
          bottleneck: drawer.hud.workforce_idle > 0 && e1Alloc("foraging") === 0 ? "0人停摆" : null,
        },
      ].filter((it) => unlockedTabs.includes(it.id)),
    },
    {
      title: "经营与事件",
      items: [
        {
          id: "inventory",
          label: "背包集市与物价",
          badge: `${drawer.hud.warehouse_used}/${drawer.hud.warehouse_capacity}`,
          bottleneck: (inventory?.items.some((i) => i.sluggish) ?? false) ? "滞销" : null,
        },
        {
          id: "tasks",
          label: "任务旅人与竞猜",
          badge: drawer.hud.claimable_tasks > 0 ? drawer.hud.claimable_tasks : drawer.hud.has_traveler ? "旅人" : "",
        },
        { id: "craft", label: "工具晒茶与生态", badge: `${drawer.hud.insects_discovered}/40` },
      ].filter((it) => unlockedTabs.includes(it.id)),
    },
    {
      title: "成长与收藏",
      items: [
        { id: "wonder", label: "育种嫁接与盆景" },
        { id: "tech", label: "农学科技" },
        { id: "compendium", label: "线索图鉴与丰收祭", badge: readyHeirloomBadge ?? "" },
      ].filter((it) => unlockedTabs.includes(it.id)),
    },
  ];

  return (
    <div className="hmi-shell">
      <UnifiedTopBar
        eraMode={eraMode}
        onChangeEra={setEraMode}
        drawer={drawer}
        era2Overview={era2Overview}
        era3Overview={era3Overview}
        era4Overview={era4Overview}
        era5Overview={era5Overview}
        era6Overview={era6Overview}
        festivalCompleted={Boolean(compendiumPanel?.endgame.festival_completed)}
        expoCompleted={Boolean(era2Compendium?.expo_completed)}
        townCharterCompleted={Boolean(era3Progression?.town_charter_completed)}
        foundingExpoCompleted={Boolean(era4Progression?.founding_expo_completed)}
        electrificationCharterCompleted={Boolean(era5Compendium?.electrification_charter_completed)}
        themeDim={themeDim}
        onToggleTheme={() => setThemeDim((v) => !v)}
        onCommand={async (cmd, ft, evt) => {
          await execCommand(cmd, ft, evt);
        }}
        onJumpTab={(era, tab) => {
          setEraMode(era);
          if (era === "era6") {
            setEra6Tab(tab as Era6TabId);
          } else if (era === "era5") {
            setEra5Tab(tab as Era5TabId);
          } else if (era === "era4") {
            setEra4Tab(tab as Era4TabId);
          } else if (era === "era3") {
            setEra3Tab(tab as Era3Tab);
          } else if (era === "era2") {
            setEra2Tab(tab as Era2Tab);
          } else {
            setL3Tab(tab as typeof l3Tab);
          }
        }}
      />

      <div className="hmi-body">
        <SidebarNav
          groups={isEra6Active ? era6NavGroups : isEra5Active ? era5NavGroups : isEra4Active ? era4NavGroups : isEra3Active ? era3NavGroups : isEra2Active ? era2NavGroups : era1NavGroups}
          activeTab={isEra6Active ? era6Tab : isEra5Active ? era5Tab : isEra4Active ? era4Tab : isEra3Active ? era3Tab : isEra2Active ? era2Tab : activeTab}
          onSelectTab={(tabId) => {
            if (isEra6Active) {
              setEra6Tab(tabId as Era6TabId);
            } else if (isEra5Active) {
              setEra5Tab(tabId as Era5TabId);
            } else if (isEra4Active) {
              setEra4Tab(tabId as Era4TabId);
            } else if (isEra3Active) {
              setEra3Tab(tabId as Era3Tab);
            } else if (isEra2Active) {
              setEra2Tab(tabId as Era2Tab);
            } else {
              setL3Tab(tabId as typeof l3Tab);
            }
          }}
          nextUnlockHint={
            isEra6Active
              ? drawer.era6_next_unlock_hint ?? era6Overview?.next_unlock_hint
              : isEra5Active
                ? drawer.era5_next_unlock_hint ?? era5Overview?.next_unlock_hint
                : isEra4Active
                  ? drawer.era4_next_unlock_hint ?? era4Overview?.next_unlock_hint
                  : isEra3Active
                    ? drawer.era3_next_unlock_hint ?? era3Overview?.next_unlock_hint
                    : isEra2Active
                      ? drawer.era2_next_unlock_hint ?? drawer.hud.era2_highlight_hint
                      : drawer.next_unlock_hint
          }
          unlockRoadmap={
            isEra6Active
              ? drawer.era6_unlock_roadmap
              : isEra5Active
                ? drawer.era5_unlock_roadmap
                : isEra4Active
                  ? drawer.era4_unlock_roadmap
                  : isEra3Active
                    ? drawer.era3_unlock_roadmap
                    : isEra2Active
                      ? drawer.era2_unlock_roadmap
                      : drawer.era1_unlock_roadmap
          }
          captureExcluded={captureExcluded}
          onToggleCaptureExcluded={(next) => {
            setCaptureExcludedState(next);
            void setCaptureExcluded(next);
            showToast(next ? "已开启防截屏/投屏隐形" : "已关闭防截屏隐形");
          }}
          themeDim={themeDim}
          onToggleTheme={setThemeDim}
          sensorMode={sensor}
          onChangeSensorMode={(next) => {
            setSensor(next);
            void setSensorMode(next);
            showToast("已更新专注采集模式");
          }}
        />

        <main className="hmi-workspace">
      {drawer.last_offline_report?.show_digest && (
        <OfflineDigestCard
          report={drawer.last_offline_report}
          onNavigate={(era, tab) => {
            setEraMode(era);
            if (era === "era6") {
              setEra6Tab(tab as Era6TabId);
            } else if (era === "era5") {
              setEra5Tab(tab as Era5TabId);
            } else if (era === "era4") {
              setEra4Tab(tab as Era4TabId);
            } else if (era === "era3") {
              setEra3Tab(tab as Era3Tab);
            } else if (era === "era2") {
              setEra2Tab(tab as Era2Tab);
            } else {
              setL3Tab(tab as typeof l3Tab);
            }
          }}
          onDismiss={() => void execCommand({ cmd: "dismiss_offline_digest" })}
        />
      )}
      {isEra6Active ? (
        <Era6Console
          activeTab={era6Tab}
          overview={era6Overview}
          gridCompute={era6GridCompute}
          bankWarehouse={era6BankWarehouse}
          farmUniversity={era6FarmUniversity}
          prestigeTimelines={era6PrestigeTimelines}
          councilExpedition={era6CouncilExpedition}
          wondersSpark={era6WondersSpark}
          tech={era6Tech}
          compendium={era6Compendium}
          heirloomPanel={heirloomPanel}
          onRefreshHeirloom={() => {
            void fetchHeirloomChroniclePanel().then((hc) => {
              if (hc) setHeirloomPanel(hc);
            });
          }}
          onCommand={execCommand}
        />
      ) : isEra5Active ? (
        <Era5Console
          activeTab={era5Tab}
          overview={era5Overview}
          provinces={era5Provinces}
          futuresWarehouse={era5FuturesWarehouse}
          heavyIndustry={era5HeavyIndustry}
          railwaysGovernors={era5RailwaysGovernors}
          cabinetPolicy={era5CabinetPolicy}
          diplomacyMuseum={era5DiplomacyMuseum}
          oceanVoyage={era5OceanVoyage}
          frontier={era5Frontier}
          wonders={era5Wonders}
          tech={era5Tech}
          compendium={era5Compendium}
          heirloomPanel={heirloomPanel}
          onRefreshHeirloom={() => {
            void fetchHeirloomChroniclePanel().then((hc) => {
              if (hc) setHeirloomPanel(hc);
            });
          }}
          onCommand={execCommand}
        />
      ) : isEra4Active ? (
        <Era4Console
          activeTab={era4Tab}
          overview={era4Overview}
          grid={era4Grid}
          steam={era4Steam}
          trade={era4Trade}
          bank={era4Bank}
          prestige={era4Prestige}
          scripting={era4Scripting}
          guilds={era4Guilds}
          notables={era4Notables}
          printLuxury={era4PrintLuxury}
          militaryCouncil={era4MilitaryCouncil}
          progression={era4Progression}
          heirloomPanel={heirloomPanel}
          onRefreshHeirloom={() => {
            void fetchHeirloomChroniclePanel().then((hc) => {
              if (hc) setHeirloomPanel(hc);
            });
          }}
          onCommand={execCommand}
        />
      ) : isEra3Active ? (
        <Era3Console
          activeTab={era3Tab}
          overview={era3Overview}
          wilderness={era3Wilderness}
          metallurgy={era3Metallurgy}
          shipping={era3Shipping}
          market={era3Market}
          hydro={era3Hydro}
          civic={era3Civic}
          research={era3Research}
          militia={era3Militia}
          governance={era3Governance}
          progression={era3Progression}
          heirloomPanel={heirloomPanel}
          onRefreshHeirloom={() => {
            void fetchHeirloomChroniclePanel().then((hc) => {
              if (hc) setHeirloomPanel(hc);
            });
          }}
          onCommand={execCommand}
        />
      ) : isEra2Active ? (
        <Era2Console
          activeTab={era2Tab}
          onTabChange={setEra2Tab}
          overview={era2Overview}
          trusteeship={era2Trusteeship}
          livestock={era2Livestock}
          workshops={era2Workshops}
          cellar={era2Cellar}
          kitchen={era2Kitchen}
          crafts={era2Crafts}
          greenhouse={era2Greenhouse}
          warehouse={era2Warehouse}
          commerce={era2Commerce}
          manor={era2Manor}
          techPanel={era2Tech}
          compendiumPanel={era2Compendium}
          heirloomPanel={heirloomPanel}
          onRefreshHeirloom={() => {
            void fetchHeirloomChroniclePanel().then((hc) => {
              if (hc) setHeirloomPanel(hc);
            });
          }}
          onCommand={execCommand}
        />
      ) : (
        <>
      {activeTab === "farming" && farming && (
        <div className="l3-panel">
          <MicroGuideStrip
            guideKey="e1_farming"
            steps={[
              { label: "派驻 ≥1 名农田人力", done: e1Alloc("farming") > 0 || farming.plots.length >= 2 },
              { label: "收获任意作物", done: drawer.hud.warehouse_used > 0 || drawer.hud.coin_display !== "0" || farming.plots.length >= 2 },
              { label: "开垦第 2 块农田", done: farming.plots.length >= 2 },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              农田与节气 · {farming.season} / {farming.solar_term}（{farming.solar_effect}）·
              地块 {farming.plots.length}/{farming.max_plots}
              <HelpTip text="支持 42 种作物与果树，最高 16 块农田。每块地拥有随机微地形与 5 阶土地品阶（荒地→贡田），改造至熟地后可解锁立体套种。" />
            </strong>
            <InPlaceWorkforceBar
              nodeId="farming"
              label="农田耕作"
              drawer={drawer}
              onDone={refreshDrawer}
            />
            <span className="muted" style={{ fontSize: 11 }}>
              照料 {farming.tended_plots_count}/{farming.plots.length} 块 · 自动收割{" "}
              {farming.tend_capacity > 0
                ? `${farming.auto_harvest_secs_per_plot.toFixed(1)}s/块`
                : "无人（熟后停产待手收）"}
            </span>
            <HelpTip text="每名农田人口初期照料 2 块地（4 项科技后 4 块/人，农田管家托管全田），按 3.0s→0.5s/块（随镰刀升阶缩短）自动收割续种。无人照料的地块成熟 1 轮后暂停，需手动点击收获。" />
            <button
              className="btn-plain"
              onClick={async () => {
                await sendGameCommand({ cmd: "irrigate_all" });
                await refreshDrawer();
              }}
            >
              手动灌溉(+40%)
            </button>
            <HelpTip text="免费提水补水 +40%，无人口占用。湿度 <30% 减速 50%，70–100% 提速 +25% 且产量 +10%。" />
          </div>
          <div className="l3-toolbar">
            <span>
              水利设施：<strong>{farming.irrigation_label}</strong>
              {farming.next_irrigation_cost != null && (
                <>
                  {" "}
                  <button
                    className="btn-plain"
                    onClick={async () => {
                      await sendGameCommand({ cmd: "upgrade_irrigation" });
                      await refreshDrawer();
                    }}
                  >
                    升级水利 ({farming.next_irrigation_cost} 铜钱)
                  </button>
                  <HelpTip text={farming.next_irrigation_desc ?? "四阶水利自动维持农田湿度"} />
                </>
              )}
            </span>
            {farming.reclaim_active ? (
              <span style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                <strong>
                  开垦地块 #{farming.reclaim_active.target_plot_id} 进度{" "}
                  {farming.reclaim_active.progress_pct}% (剩{" "}
                  {farming.reclaim_active.remaining_secs}s)
                </strong>
                <InPlaceWorkforceBar
                  nodeId="reclaim"
                  label="开垦作业"
                  drawer={drawer}
                  onDone={refreshDrawer}
                />
              </span>
            ) : (
              farming.can_unlock_more && (
                <>
                  <button
                    className="btn-plain"
                    disabled={!farming.reclaim_gate_met}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "unlock_plot" });
                      await refreshDrawer();
                    }}
                  >
                    开垦第 {farming.plots.length + 1} 块地 ({farming.unlock_cost} 铜钱 ·{" "}
                    {farming.reclaim_next_duration_secs}s)
                  </button>
                  <HelpTip
                    text={`开垦需派驻人力按耗时推进（2 人合力耗时 ×0.6，中断保留进度）。${farming.reclaim_gate_desc ?? ""}`}
                  />
                  {!farming.reclaim_gate_met && farming.reclaim_gate_desc && (
                    <span className="badge-warn">{farming.reclaim_gate_desc}</span>
                  )}
                </>
              )
            )}
          </div>
          <div className="l3-toolbar">
            <span>
              当前气象：<strong>{farming.weather.name}</strong> ({farming.weather.remaining_secs}s)
              · {farming.weather.effect_desc} · 红利：{farming.weather.bonus_desc}
              {farming.weather.post_rain_mushroom_secs > 0
                ? ` · 🌧️ 雨后菌菇x3剩余 ${farming.weather.post_rain_mushroom_secs}s`
                : ""}
              <HelpTip text="天气每 5~8 分钟动态轮转。建造蓄水池(防干旱)、防寒草棚(防霜冻/冰雹并收集冰晶)、防风林带(防大风)即可免疫减益并稳享逆向红利。" />
            </span>
            <button
              className="btn-plain"
              disabled={farming.weather.reservoir_built}
              onClick={async () => {
                await sendGameCommand({ cmd: "build_weather_defense", defense_id: "reservoir" });
                await refreshDrawer();
              }}
            >
              {farming.weather.reservoir_built ? "✓ 蓄水池" : "建蓄水池 (600)"}
            </button>
            <button
              className="btn-plain"
              disabled={farming.weather.frost_shed_built}
              onClick={async () => {
                await sendGameCommand({ cmd: "build_weather_defense", defense_id: "frost_shed" });
                await refreshDrawer();
              }}
            >
              {farming.weather.frost_shed_built ? "✓ 防寒草棚" : "建防寒草棚 (1200)"}
            </button>
            <button
              className="btn-plain"
              disabled={farming.weather.windbreak_built}
              onClick={async () => {
                await sendGameCommand({ cmd: "build_weather_defense", defense_id: "windbreak" });
                await refreshDrawer();
              }}
            >
              {farming.weather.windbreak_built ? "✓ 防风林带" : "建防风林带 (2000)"}
            </button>
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>
                  地块 / 微地形{" "}
                  <HelpTip text="每块地自带永久微地形词条与土地品阶（荒地→熟地→良田→沃土→贡田），升阶可永久提高该地块产速并解锁立体套种。" />
                </th>
                <th>
                  当前作物{" "}
                  <HelpTip text="仅显示当前拥有种子或正在种植的作物；前往「背包集市与物价」购买更多种子，或通过收获/垂钓/采集获取新作物种子。" />
                </th>
                <th>
                  进度 / 待收{" "}
                  <button
                    className="btn-plain btn-primary"
                    style={{ marginLeft: 4, padding: "2px 6px" }}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "harvest_all", node_group: "farming" });
                      await refreshDrawer();
                    }}
                  >
                    一键收获
                  </button>
                </th>
                <th>
                  四维土壤 (肥/湿/pH/菌){" "}
                  <HelpTip text="肥力、湿度、酸碱度 pH(6.0~7.5 最佳)、微生物活性共同影响产速。点击「绿肥」可快速恢复微生物与 pH 平衡。" />
                </th>
                <th>
                  立体套种{" "}
                  <HelpTip text="熟地解锁「稻田养鱼」「林下菌菇」，良田解锁「萤火虫光环」。收获时联动产出河鱼/菌菇或提升昆虫发现率。" />
                </th>
                <th>
                  轮作连击{" "}
                  <HelpTip text="改种与上一茬不同大类的作物可累积轮作连击（最高 x20），黑钙沃土额外 +0.5x。" />
                </th>
              </tr>
            </thead>
            <tbody>
              {farming.plots.map((p) => {
                const plantableCatalog = farming.catalog.filter(
                  (c) => (seedCountMap[c.id] ?? 0) > 0 || c.id === p.crop_id,
                );
                const groupedCrops = plantableCatalog.reduce<Record<string, typeof farming.catalog>>(
                  (acc, c) => {
                    (acc[c.category_label] ??= []).push(c);
                    return acc;
                  },
                  {},
                );
                return (
                  <tr key={p.plot_id}>
                    <td>
                      <div>
                        <strong>#{p.plot_id}</strong> · {p.land_tier_label}
                        <span className="muted" style={{ fontSize: 10, marginLeft: 4 }}>
                          {p.tended ? "· 专人照料" : "· 待手收"}
                        </span>
                        {p.upgrade_cost != null && (
                          <button
                            className="btn-plain"
                            style={{ marginLeft: 6, padding: "2px 5px" }}
                            onClick={async () => {
                              await sendGameCommand({
                                cmd: "upgrade_plot_tier",
                                plot_id: p.plot_id,
                              });
                              await refreshDrawer();
                            }}
                          >
                            升阶({p.upgrade_cost})
                          </button>
                        )}
                      </div>
                      <div style={{ fontSize: 10, color: "#57606a", marginTop: 2 }}>
                        {p.terrain_label}：{p.terrain_desc}
                      </div>
                    </td>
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
                        {Object.entries(groupedCrops).map(([catLabel, list]) => (
                          <optgroup key={catLabel} label={catLabel}>
                            {list.map((c) => (
                              <option key={c.id} value={c.id}>
                                {c.name} (种子×{seedCountMap[c.id] ?? 0} · {c.grow_secs}s · 基价{c.base_price})
                              </option>
                            ))}
                          </optgroup>
                        ))}
                      </select>
                    </td>
                    <td>
                      <span>
                        {p.progress_pct}% / 待收 {p.ready_count}
                      </span>
                      <button
                        className="btn-plain"
                        style={{ marginLeft: 6, padding: "2px 6px" }}
                        disabled={p.ready_count === 0}
                        onClick={async () => {
                          await sendGameCommand({ cmd: "harvest_plot", plot_id: p.plot_id });
                          await refreshDrawer();
                        }}
                      >
                        收获
                      </button>
                    </td>
                    <td>
                      <span>
                        {p.fertility_pct}% / {p.moisture_pct}% / pH{p.ph} / 菌{p.microbe_pct}%
                      </span>
                      <button
                        className="btn-plain"
                        style={{ marginLeft: 6, padding: "2px 5px" }}
                        onClick={async () => {
                          await sendGameCommand({
                            cmd: "apply_green_manure",
                            plot_id: p.plot_id,
                          });
                          await refreshDrawer();
                        }}
                      >
                        绿肥
                      </button>
                    </td>
                    <td>
                      <select
                        value={p.intercrop}
                        onChange={async (e) => {
                          await sendGameCommand({
                            cmd: "set_intercrop",
                            plot_id: p.plot_id,
                            intercrop: e.target.value,
                          });
                          await refreshDrawer();
                        }}
                      >
                        <option value="none">无套种</option>
                        <option value="rice_fish" disabled={p.land_tier < 1}>
                          稻田养鱼 {p.land_tier < 1 ? "(需熟地)" : ""}
                        </option>
                        <option value="understory_mushroom" disabled={p.land_tier < 1}>
                          林下菌菇 {p.land_tier < 1 ? "(需熟地)" : ""}
                        </option>
                        <option value="firefly_aura" disabled={p.land_tier < 2}>
                          萤火虫光环 {p.land_tier < 2 ? "(需良田)" : ""}
                        </option>
                      </select>
                    </td>
                    <td>x{p.rotation_streak}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}

      {activeTab === "fishing" && fishing && (
        <div className="l3-panel">
          <MicroGuideStrip
            guideKey="e1_fishing"
            steps={[
              { label: "派驻 ≥1 名垂钓人力", done: e1Alloc("fishing") > 0 || fishing.total_catches > 0 },
              { label: "钓起首条渔获", done: fishing.total_catches > 0 },
              { label: "拆开 1 只漂流瓶", done: fishing.journal_fragments > 0 || fishing.journal_chapters > 0 },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              溪畔垂钓 · 进度 {fishing.cast_progress_pct}% · 总渔获 {fishing.total_catches} · 图鉴{" "}
              {fishing.discovered_count}/{fishing.total_fish_count} · 《荒野手记》{" "}
              {fishing.journal_fragments}/24 (第{fishing.journal_chapters}章 · 全局{" "}
              {fishing.journal_mult_pct}%)
              <HelpTip text="覆盖 7 大钓点与 64 种鱼类奇物。拆开漂流瓶除铜钱与沙漏外，还可收集《荒野手记》残片（每 4 片拼齐 1 章永久全局 +8%）。" />
            </strong>
            <InPlaceWorkforceBar
              nodeId="fishing"
              label="垂钓人力"
              drawer={drawer}
              onDone={refreshDrawer}
            />
            <button
              className="btn-plain"
              disabled={fishing.bottle_count === 0}
              onClick={async () => {
                await sendGameCommand({ cmd: "open_bottle" });
                await refreshDrawer();
              }}
            >
              拆漂流瓶 ({fishing.bottle_count})
            </button>
            <HelpTip text="每拆开 1 个漂流瓶可获得 60~119 铜钱、+120s 离线时间沙漏与 1 片《荒野手记》残片。" />
          </div>
          <div className="l3-toolbar">
            <span>
              窝料：
              {fishing.active_bait_name
                ? `${fishing.active_bait_name} (剩 ${fishing.bait_remaining_secs}s)`
                : "未投放"}
              <HelpTip text="投放自制窝料可持续 30 分钟提升抛竿速度、双倍上钩概率与漂流瓶权重。" />
            </span>
            {fishing.baits.map((b) => (
              <button
                key={b.id}
                className={`btn-plain ${b.active ? "btn-active" : ""}`}
                title={b.desc}
                onClick={async () => {
                  await sendGameCommand({ cmd: "apply_bait", bait_id: b.id });
                  await refreshDrawer();
                }}
              >
                {b.name} ({b.cost})
              </button>
            ))}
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
        </div>
      )}

      {activeTab === "inventory" && inventory && (
        <div className="l3-panel">
          <div className="l3-toolbar">
            <strong>
              背包仓库 · 占用 {inventory.used_count}/{inventory.capacity} · 预估总价{" "}
              {inventory.total_value_display} 铜钱
              <HelpTip text="存放所有已收获的农作物、渔获与奇物。可按分类筛选、单独锁定重要物品防止误售，或开启「入库自动直卖」。" />
            </strong>
            <span className={inventory.saturation_active ? "badge-warn" : "muted"} style={{ fontSize: 12 }}>
              {inventory.saturation_active
                ? "动态物价已开启（同品连卖降价，多品类出售/换节气回暖）"
                : "新手保护期（100% 原价收购，4 块地或 4 种作物后开启动态物价）"}
            </span>
            <button
              className="btn-plain btn-primary"
              disabled={inventory.items.every((i) => i.locked || i.quantity === 0)}
              onClick={async () => {
                await sendGameCommand({
                  cmd: "sell_all",
                  category: invFilter === "all" ? null : invFilter,
                });
                await refreshDrawer();
              }}
            >
              {invFilter === "all" ? "一键出售全部(非锁定)" : "出售当前分类(非锁定)"}
            </button>
            <button
              className="btn-plain"
              onClick={async () => {
                await sendGameCommand({ cmd: "upgrade_warehouse" });
                await refreshDrawer();
              }}
            >
              扩容 +200 ({inventory.upgrade_cost} 铜钱)
            </button>
            <HelpTip text="每级扩容增加 200 仓库容量，便于囤积作物等待高价节气（如霜降根茎售价 x2）统一出售。" />
            <button
              className="btn-plain"
              onClick={async () => {
                await sendGameCommand({ cmd: "toggle_auto_sell" });
                await refreshDrawer();
              }}
            >
              自动直卖: {inventory.auto_sell ? "开" : "关"}
            </button>
            <HelpTip text="开启后，新收获的作物与渔获不再占用仓库格子，直接按实时单价结算为铜钱。" />
          </div>
          <div className="l3-toolbar">
            <span>分类筛选：</span>
            {(
              [
                ["all", "全部"],
                ["crop", "农作物"],
                ["fish", "渔获"],
                ["forage", "山货草药"],
                ["curio", "奇物"],
              ] as const
            ).map(([key, label]) => (
              <button
                key={key}
                className={`btn-plain ${invFilter === key ? "btn-active" : ""}`}
                onClick={() => setInvFilter(key)}
              >
                {label}
              </button>
            ))}
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>物品名称</th>
                <th>分类</th>
                <th>数量</th>
                <th>
                  当前单价{" "}
                  <HelpTip text="已计入全局精通池加成与当前节气售价倍率（如霜降根茎类 x2.0）。" />
                </th>
                <th>总估值</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {filteredItems.length === 0 ? (
                <tr>
                  <td colSpan={6} className="empty-cell">
                    仓库暂无此类物品，请先在农田收获或等待溪畔垂钓产出
                  </td>
                </tr>
              ) : (
                filteredItems.map((item) => (
                  <tr key={item.item_id}>
                    <td>
                      {item.locked ? "🔒 " : ""}
                      {item.name}
                    </td>
                    <td>{item.category_label}</td>
                    <td>{item.quantity}</td>
                    <td>
                      {item.unit_price}{" "}
                      <span
                        className={
                          item.sluggish
                            ? "badge-sluggish"
                            : item.price_mult_pct < 85
                              ? "badge-warn"
                              : "muted"
                        }
                      >
                        ({item.price_mult_pct}%{item.sluggish ? " 滞销" : ""})
                      </span>
                    </td>
                    <td>{item.total_value}</td>
                    <td className="action-cell">
                      <button
                        className="btn-plain"
                        onClick={async () => {
                          await sendGameCommand({
                            cmd: "toggle_item_lock",
                            item_id: item.item_id,
                          });
                          await refreshDrawer();
                        }}
                      >
                        {item.locked ? "解锁" : "锁定"}
                      </button>
                      <button
                        className="btn-plain"
                        disabled={item.locked || item.quantity === 0}
                        onClick={async () => {
                          await sendGameCommand({
                            cmd: "sell_item",
                            item_id: item.item_id,
                            amount: 0,
                          });
                          await refreshDrawer();
                        }}
                      >
                        全部出售
                      </button>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              种子库与集市购种 · 稀有果苗补货 {inventory.sapling_stock}/5 (剩{" "}
              {inventory.sapling_restock_secs}s)
              <HelpTip text="小萝卜永久免费兜底（归零自动补 5 颗）。收获时基础 35% 概率留种，也可在此用铜钱直购或从漂流瓶/采集/旅人获得。" />
            </strong>
          </div>
          <div className="seed-grid">
            {inventory.seeds.slice(0, 18).map((s) => (
              <div key={s.crop_id} className="seed-chip">
                <span>
                  {s.name}：<strong>{s.count}</strong>
                </span>
                <button
                  className="btn-plain"
                  onClick={async () => {
                    await sendGameCommand({ cmd: "buy_seed", crop_id: s.crop_id, qty: 5 });
                    await refreshDrawer();
                  }}
                >
                  {s.buy_cost_per_seed === 0
                    ? "免费领×5"
                    : `买×5 (${s.buy_cost_per_seed * 5}钱)`}
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "tasks" && tasksPanel && (
        <div className="l3-panel">
          <div className="l3-toolbar">
            <strong>
              日常任务 · 已完成 {tasksPanel.completed_count} 次 · 全局精通池 Lv.
              {tasksPanel.mastery_global_level}（加成 {tasksPanel.mastery_global_mult_pct}%）
              <HelpTip text="始终保持 3 个滚动迷你任务。领取后立即刷新下一条任务，并同时奖励铜钱与「任务精通经验」，推动全局精通池升级。" />
            </strong>
            <button
              className="btn-plain btn-primary"
              disabled={tasksPanel.claimable_count === 0}
              onClick={async () => {
                await sendGameCommand({ cmd: "claim_all_tasks" });
                await refreshDrawer();
              }}
            >
              一键领取全部 ({tasksPanel.claimable_count})
            </button>
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>任务目标</th>
                <th>当前进度</th>
                <th>完成奖励</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {tasksPanel.tasks.map((t) => (
                <tr key={t.task_id}>
                  <td>{t.title}</td>
                  <td>
                    {t.progress} / {t.target}
                  </td>
                  <td>{t.reward_coins} 铜钱 + 精通经验</td>
                  <td>
                    <button
                      className="btn-plain"
                      disabled={!t.claimable}
                      onClick={async () => {
                        await sendGameCommand({ cmd: "claim_task", task_id: t.task_id });
                        await refreshDrawer();
                      }}
                    >
                      {t.claimable ? "领取奖励" : "进行中"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              时代里程碑 · 已达成 {tasksPanel.claimed_milestones_count}/
              {tasksPanel.total_milestones_count ?? tasksPanel.milestones.length}
              <HelpTip text="时代 1 共 80 项阶梯里程碑，涵盖农田收割、垂钓、采集、贸易、科研、手账与奇遇。每条分支仅显示当前阶段，领取后自动解锁下一阶。" />
            </strong>
            <button
              className="btn-plain btn-primary"
              disabled={tasksPanel.claimable_milestones === 0}
              onClick={async () => {
                await sendGameCommand({ cmd: "claim_all_milestones" });
                await refreshDrawer();
              }}
            >
              一键领取全部里程碑 ({tasksPanel.claimable_milestones})
            </button>
            <button
              className={`btn-plain ${milestoneFilter === "todo" ? "btn-active" : ""}`}
              onClick={() => setMilestoneFilter("todo")}
            >
              仅看当前阶段
            </button>
            <button
              className={`btn-plain ${milestoneFilter === "all" ? "btn-active" : ""}`}
              onClick={() => setMilestoneFilter("all")}
            >
              显示全部已见 ({tasksPanel.milestones.length})
            </button>
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>里程碑</th>
                <th>进度</th>
                <th>奖励</th>
                <th>状态</th>
              </tr>
            </thead>
            <tbody>
              {tasksPanel.milestones
                .filter((m) => milestoneFilter === "all" || !m.claimed)
                .slice(0, 24)
                .map((m) => (
                  <tr key={m.id}>
                    <td>{m.title}</td>
                    <td>
                      {m.progress} / {m.target}
                    </td>
                    <td>{m.reward_coins} 铜钱</td>
                    <td>
                      <button
                        className="btn-plain"
                        disabled={!m.claimable || m.claimed}
                        onClick={async () => {
                          await sendGameCommand({ cmd: "claim_milestone", milestone_id: m.id });
                          await refreshDrawer();
                        }}
                      >
                        {m.claimed ? "已领取" : m.claimable ? "领取" : "未达成"}
                      </button>
                    </td>
                  </tr>
                ))}
            </tbody>
          </table>

          {wonderPanel && (
            <>
              <div className="l3-toolbar" style={{ marginTop: 14 }}>
                <strong>
                  过路旅人奇遇（已接待 {wonderPanel.events.travelers_hosted} 次）· 农谚气象竞猜（胜{" "}
                  {wonderPanel.events.wins} / 连胜 {wonderPanel.events.streak}）
                  <HelpTip text="每隔数分钟会有 8 类旅人之一到访，可二选一获取铜钱或时间沙漏；同时可根据农谚线索竞猜下次气象变化。" />
                </strong>
              </div>
              <table className="l3-table">
                <tbody>
                  <tr>
                    <td>
                      <strong>过路旅人</strong>
                      {wonderPanel.events.pending_traveler ? (
                        <div style={{ marginTop: 4 }}>
                          {wonderPanel.events.pending_traveler.name}：
                          {wonderPanel.events.pending_traveler.intro}
                        </div>
                      ) : (
                        <div style={{ marginTop: 4, color: "#57606a" }}>
                          暂无旅人来访（预计 {wonderPanel.events.next_traveler_secs}s 后路过）
                        </div>
                      )}
                    </td>
                    <td className="action-cell">
                      {wonderPanel.events.pending_traveler && (
                        <>
                          <button
                            className="btn-plain btn-primary"
                            onClick={async () => {
                              await sendGameCommand({ cmd: "resolve_traveler", choice: 0 });
                              await refreshDrawer();
                            }}
                          >
                            {wonderPanel.events.pending_traveler.choice_a_label}
                          </button>
                          <button
                            className="btn-plain"
                            onClick={async () => {
                              await sendGameCommand({ cmd: "resolve_traveler", choice: 1 });
                              await refreshDrawer();
                            }}
                          >
                            {wonderPanel.events.pending_traveler.choice_b_label}
                          </button>
                        </>
                      )}
                    </td>
                  </tr>
                  <tr>
                    <td>
                      <strong>农谚气象竞猜</strong>：『{wonderPanel.events.current_proverb}』
                      {wonderPanel.events.guessed_weather_name
                        ? ` · 已下注「${wonderPanel.events.guessed_weather_name}」等待下次变天开奖`
                        : ""}
                    </td>
                    <td>
                      <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
                        {(
                          [
                            ["clear", "晴朗"],
                            ["drought", "干旱"],
                            ["rainstorm", "暴雨"],
                            ["frost", "霜冻"],
                            ["gale", "大风"],
                            ["dense_fog", "浓雾"],
                            ["hail", "冰雹"],
                          ] as const
                        ).map(([wk, wlabel]) => (
                          <button
                            key={wk}
                            className="btn-plain"
                            disabled={Boolean(wonderPanel.events.guessed_weather_name)}
                            onClick={async () => {
                              await sendGameCommand({ cmd: "place_weather_guess", weather_kind: wk });
                              await refreshDrawer();
                            }}
                          >
                            {wlabel}
                          </button>
                        ))}
                      </div>
                    </td>
                  </tr>
                </tbody>
              </table>
            </>
          )}
        </div>
      )}

      {activeTab === "tech" && techPanel && (
        <div className="l3-panel">
          <MicroGuideStrip
            guideKey="e1_tech"
            steps={[
              { label: "解锁首项农学科技", done: techPanel.unlocked_tech_count > 0 },
              { label: "解锁 ≥4 项科技扩展照料上限", done: techPanel.unlocked_tech_count >= 4 },
              { label: "触发 1 条隐藏灵感", done: techPanel.unlocked_inspirations_count > 0 },
            ]}
          />
          <div className="l3-toolbar">
            <strong>
              科技研发 · 已解锁 {techPanel.unlocked_tech_count}/{techPanel.total_tech_count} ·
              全局精通加成 {techPanel.mastery_global_mult_pct}%
              <HelpTip text="科技树按前置阶梯渐进解锁（如研发精耕细作 I 后开放 II）。同乘区加法叠加（如 +30% 与 +45% 合计 +75%），独立乘算科技（×1.60）按乘积生效：总产率 = (基础 + Add) × (1 + AddMul) × Mul。" />
            </strong>
          </div>
          <div className="l3-toolbar">
            <span>科技分支：</span>
            {(["all", "farming", "soil", "fishing", "foraging", "craft", "focus"] as const).map(
              (br) => (
                <button
                  key={br}
                  className={`btn-plain ${techBranch === br ? "btn-active" : ""}`}
                  onClick={() => setTechBranch(br)}
                >
                  {BRANCH_LABELS[br] ?? br}
                </button>
              ),
            )}
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>科技名称</th>
                <th>分支</th>
                <th>效果说明</th>
                <th>研发消耗</th>
                <th>状态</th>
              </tr>
            </thead>
            <tbody>
              {filteredTechs.map((tech) => (
                <tr key={tech.id}>
                  <td>{tech.name}</td>
                  <td>{BRANCH_LABELS[tech.branch] ?? tech.branch}</td>
                  <td>{tech.desc}</td>
                  <td>{tech.cost} 铜钱</td>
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

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              20 项隐藏灵感科技 · 已顿悟 {techPanel.unlocked_inspirations_count}/
              {techPanel.inspirations.length}
              <HelpTip text="无需花费铜钱，达成特定田园行为后自动顿悟点亮，每项提供永久全局产率 +4% 加成。" />
            </strong>
          </div>
          <div className="ecology-grid">
            {techPanel.inspirations.map((ins) => (
              <div
                key={ins.id}
                className={`insect-card ${ins.unlocked ? "discovered" : "undiscovered"}`}
              >
                <div className="insect-title">
                  <span>{ins.unlocked ? ins.name : "未顿悟灵感"}</span>
                  <span className="insect-rarity">{ins.unlocked ? "已点亮" : "隐藏"}</span>
                </div>
                <div className="insect-desc">
                  {ins.unlocked ? `${ins.condition_desc} · ${ins.effect_desc}` : ins.condition_desc}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "compendium" && compendiumPanel && (
        <div className="l3-panel">
          <div className="heirloom-subnav">
            <button
              type="button"
              className={`btn-tiny ${e1CompSubView === "compendium" ? "active" : ""}`}
              onClick={() => setE1CompSubView("compendium")}
            >
              线索图鉴与丰收祭
            </button>
            <button
              type="button"
              className={`btn-tiny ${e1CompSubView === "heirloom" ? "active" : ""}`}
              onClick={() => {
                setE1CompSubView("heirloom");
                void fetchHeirloomChroniclePanel().then((hc) => {
                  if (hc) setHeirloomPanel(hc);
                });
              }}
            >
              传家宝与编年史{readyHeirloomBadge ? ` (${readyHeirloomBadge})` : ""}
            </button>
          </div>
          {e1CompSubView === "heirloom" ? (
            <HeirloomChronicleView
              panel={heirloomPanel}
              onCommand={(cmd) => execCommand(cmd)}
              onRefresh={() => {
                void fetchHeirloomChroniclePanel().then((hc) => {
                  if (hc) setHeirloomPanel(hc);
                });
              }}
            />
          ) : (
            <>
          <div className="l3-toolbar">
            <strong>
              全收集三态线索手账 · 已点亮 {compendiumPanel.compendium.discovered_total}/
              {compendiumPanel.compendium.total_entries} · 已提示{" "}
              {compendiumPanel.compendium.hinted_total} · 博物全局加成{" "}
              {compendiumPanel.compendium.bonus_mult_pct}%
              <HelpTip text="条目依次经历迷雾态(???)→提示态(使用线索道具100%优先揭示未知条件)→点亮态(永久加成并继承至时代 2)。" />
            </strong>
          </div>
          <div className="l3-toolbar">
                <span>5 类线索道具：</span>
                {compendiumPanel.compendium.clues.map((cl) => (
                  <button
                    key={cl.id}
                    className="btn-plain"
                    disabled={cl.count === 0}
                    title={cl.source_desc}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "use_clue", clue_id: cl.id });
                      await refreshDrawer();
                    }}
                  >
                    {cl.name} ({cl.count})
                  </button>
                ))}
              </div>
              <table className="l3-table">
                <thead>
                  <tr>
                    <th>手账分类</th>
                    <th>已收录 / 总数</th>
                    <th>完成度</th>
                  </tr>
                </thead>
                <tbody>
                  {compendiumPanel.compendium.categories.map((c) => (
                    <tr key={c.id}>
                      <td>{c.name}</td>
                      <td>
                        {c.discovered} / {c.total}
                      </td>
                      <td>{Math.round((c.discovered / Math.max(1, c.total)) * 100)}%</td>
                    </tr>
                  ))}
                </tbody>
              </table>

              <div className="l3-toolbar" style={{ marginTop: 14 }}>
                <span>图鉴状态筛选：</span>
                {(
                  [
                    ["all", "全部"],
                    ["hinted", "已提示"],
                    ["fog", "迷雾 ???"],
                    ["discovered", "已点亮"],
                  ] as const
                ).map(([k, lbl]) => (
                  <button
                    key={k}
                    className={`btn-plain ${compendiumFilter === k ? "btn-active" : ""}`}
                    onClick={() => setCompendiumFilter(k)}
                  >
                    {lbl}
                  </button>
                ))}
              </div>
              <div className="ecology-grid">
                {compendiumPanel.compendium.entries
                  .filter((e) => compendiumFilter === "all" || e.state === compendiumFilter)
                  .slice(0, 60)
                  .map((e) => (
                    <div
                      key={e.id}
                      className={`insect-card ${e.state === "discovered" ? "discovered" : "undiscovered"}`}
                    >
                      <div className="insect-title">
                        <span>{e.display_name}</span>
                        <span className="insect-rarity">
                          {e.category_label} ·{" "}
                          {e.state === "discovered"
                            ? "已点亮"
                            : e.state === "hinted"
                              ? "已提示"
                              : "迷雾"}
                        </span>
                      </div>
                      <div className="insect-desc">{e.hint_text}</div>
                    </div>
                  ))}
              </div>

              <div className="l3-toolbar" style={{ marginTop: 14 }}>
                <strong>
                  终局大考：【十里丰收祭】·{" "}
                  {compendiumPanel.endgame.festival_completed
                    ? "✓ 已举办完成 (全局产率 130% · 时代 2 已就绪)"
                    : `筹备费用 ${compendiumPanel.endgame.festival_coin_cost} 铜钱`}
                  <HelpTip text="满足开垦 12 块地、36 项科技、100 项手账与筹备铜钱即可举办【十里丰收祭】，永久解锁「农田管家」全托管与时代 2 继承资格。" />
                </strong>
                {!compendiumPanel.endgame.festival_completed ? (
                  <button
                    className="btn-plain btn-primary"
                    disabled={!compendiumPanel.endgame.can_complete_festival}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "complete_harvest_festival" });
                      await refreshDrawer();
                    }}
                  >
                    举办【十里丰收祭】
                  </button>
                ) : (
                  <div className="action-row">
                    <button
                      className="btn-plain btn-primary"
                      onClick={async () => {
                        await sendGameCommand({ cmd: "toggle_farm_manager" });
                        await refreshDrawer();
                      }}
                    >
                      农田管家全托管: {compendiumPanel.endgame.farm_manager_enabled ? "开启" : "暂停"}
                    </button>
                    {!drawer.hud.era2_unlocked && (
                      <button
                        className="btn-plain btn-primary"
                        onClick={async () => {
                          await sendGameCommand({ cmd: "enter_era2" });
                          await refreshDrawer();
                          setEraMode("era2");
                        }}
                      >
                        迈入时代 2：自给家园
                      </button>
                    )}
                  </div>
                )}
              </div>
              <table className="l3-table">
                <thead>
                  <tr>
                    <th>丰收祭考核条件</th>
                    <th>当前 / 目标</th>
                    <th>状态</th>
                  </tr>
                </thead>
                <tbody>
                  {compendiumPanel.endgame.requirements.map((r) => (
                    <tr key={r.label}>
                      <td>{r.label}</td>
                      <td>
                        {r.current} / {r.target}
                      </td>
                      <td>{r.met ? "✓ 已达标" : "未达标"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <div className="l3-toolbar">
                <div>
                  <strong>向时代 2【自给家园】继承清单：</strong>
                  <ul style={{ marginLeft: 18, marginTop: 4 }}>
                    {compendiumPanel.endgame.era2_inheritance_notes.map((n) => (
                      <li key={n}>{n}</li>
                    ))}
                  </ul>
                </div>
              </div>
            </>
          )}
        </div>
      )}

      {activeTab === "foraging" && foragingPanel && companionsPanel && (
        <div className="l3-panel">
          <div className="l3-toolbar">
            <strong>
              荒野六区采集 · 进度 {foragingPanel.progress_pct}% · 累计采集{" "}
              {foragingPanel.total_forages} 次 · 图鉴 {foragingPanel.discovered_count}/
              {foragingPanel.total_item_count}
              <HelpTip text="后台自动在选定荒野区域采集 54 种山货与草药，暴雨过后的菌菇爆发期采到菌菇产量直接 x3。" />
            </strong>
            <InPlaceWorkforceBar
              nodeId="foraging"
              label="采集人力"
              drawer={drawer}
              onDone={refreshDrawer}
            />
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>采集区域</th>
                <th>周期</th>
                <th>特产说明</th>
                <th>解锁条件</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {foragingPanel.zones.map((z) => (
                <tr key={z.id}>
                  <td>{z.name}</td>
                  <td>{z.forage_secs}s</td>
                  <td>{z.desc}</td>
                  <td>{z.unlocked ? "已解锁" : `${z.unlock_cost} 铜钱`}</td>
                  <td>
                    <button
                      className="btn-plain"
                      disabled={z.active}
                      onClick={async () => {
                        await sendGameCommand({ cmd: "select_forage_zone", zone_id: z.id });
                        await refreshDrawer();
                      }}
                    >
                      {z.active ? "采集中" : z.unlocked ? "切换" : "解锁并切换"}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              田园三伴侣（不占人口槽） · 农田 {companionsPanel.farming_bonus_pct}% · 垂钓{" "}
              {companionsPanel.fishing_bonus_pct}% · 采集 {companionsPanel.foraging_bonus_pct}%
              <HelpTip text="结识并喂养大黄、花花与黑羽（均不占人口槽），可永久提升农田/垂钓/采集速度；黑羽可提前精准预报极端天气并衔回稀有种子，花花可自动捕虫。" />
            </strong>
            {companionsPanel.weather_forecast && (
              <span className="badge-warn">{companionsPanel.weather_forecast}</span>
            )}
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>伴侣</th>
                <th>专长</th>
                <th>说明</th>
                <th>好感等级 / 寻宝进度</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {companionsPanel.companions.map((c) => (
                <tr key={c.id}>
                  <td>{c.name}</td>
                  <td>{c.role}</td>
                  <td>{c.desc}</td>
                  <td>
                    {c.unlocked
                      ? `Lv.${c.level}/${c.max_level} · ${c.fetch_progress_pct}% (已寻宝 ${c.total_fetches} 次)`
                      : `未结识 (需 ${c.unlock_cost} 铜钱)`}
                  </td>
                  <td>
                    {!c.unlocked ? (
                      <button
                        className="btn-plain btn-primary"
                        onClick={async () => {
                          await sendGameCommand({ cmd: "unlock_companion", companion_id: c.id });
                          await refreshDrawer();
                        }}
                      >
                        结识 ({c.unlock_cost})
                      </button>
                    ) : (
                      <button
                        className="btn-plain"
                        disabled={c.level >= c.max_level}
                        onClick={async () => {
                          await sendGameCommand({ cmd: "feed_companion", companion_id: c.id });
                          await refreshDrawer();
                        }}
                      >
                        {c.level >= c.max_level ? "已满级" : `喂养升级 (${c.feed_cost})`}
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {activeTab === "craft" && craftPanel && (
        <div className="l3-panel">
          <div className="l3-toolbar">
            <strong>
              农具打造与 24 词条洗练 · 农田 {craftPanel.tools.farming_bonus_pct}% · 垂钓{" "}
              {craftPanel.tools.fishing_bonus_pct}% · 采集 {craftPanel.tools.foraging_bonus_pct}%
              <HelpTip text="6 件农具按 木→石→铜→铁→精钢 5 阶派驻人力锻造升级（最高 3 词条槽）。铜制起可点击词条按钮锁定，洗练时保留已锁定词条。" />
            </strong>
            <InPlaceWorkforceBar
              nodeId="forging"
              label="锻造人力"
              drawer={drawer}
              onDone={refreshDrawer}
            />
            {craftPanel.tools.active_forge && (
              <span className="badge-warn">
                锻造中：{craftPanel.tools.active_forge.tool_name} ({craftPanel.tools.active_forge.progress_pct}%, 剩{" "}
                {craftPanel.tools.active_forge.remaining_secs}s)
              </span>
            )}
          </div>
          <table className="l3-table">
            <thead>
              <tr>
                <th>农具</th>
                <th>品阶 / 锋利度</th>
                <th>词条 ({craftPanel.tools.tools[0]?.affix_slots ?? 1} 槽)</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {craftPanel.tools.tools.map((t) => (
                <tr key={t.id}>
                  <td>
                    <strong>{t.name}</strong>
                    <div style={{ fontSize: 10, color: "#57606a" }}>{t.desc}</div>
                  </td>
                  <td>
                    {t.tier_label} · 锋利 {t.sharpness_pct}%
                  </td>
                  <td>
                    {t.affix_names.length > 0 ? (
                      <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
                        {t.affix_names.map((name, idx) => {
                          const aid = t.affix_ids[idx];
                          const isLocked = aid ? t.locked_affixes.includes(aid) : false;
                          return (
                            <button
                              key={`${t.id}-${aid ?? idx}`}
                              className={`btn-plain ${isLocked ? "btn-active" : ""}`}
                              title="点击锁定/解锁词条（需 ≥2 槽）"
                              onClick={async () => {
                                if (!aid) return;
                                await sendGameCommand({
                                  cmd: "toggle_lock_affix",
                                  tool_id: t.id,
                                  affix_id: aid,
                                });
                                await refreshDrawer();
                              }}
                            >
                              {isLocked ? "🔒 " : ""}
                              {name}
                            </button>
                          );
                        })}
                      </div>
                    ) : (
                      "暂无词条（点击洗练）"
                    )}
                  </td>
                  <td className="action-cell">
                    {t.upgrade_cost != null && (
                      <button
                        className="btn-plain"
                        onClick={async () => {
                          await sendGameCommand({ cmd: "upgrade_tool", tool_id: t.id });
                          await refreshDrawer();
                        }}
                      >
                        升阶({t.upgrade_cost})
                      </button>
                    )}
                    <button
                      className="btn-plain"
                      onClick={async () => {
                        await sendGameCommand({ cmd: "reforge_tool", tool_id: t.id });
                        await refreshDrawer();
                      }}
                    >
                      洗练({t.reforge_cost})
                    </button>
                    <button
                      className="btn-plain"
                      disabled={drawer.hud.workflow_energy < 10}
                      onClick={async () => {
                        await sendGameCommand({ cmd: "focus_reforge_tool", tool_id: t.id });
                        await refreshDrawer();
                      }}
                    >
                      精力洗(10)
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              12 图腾九宫格光环 · 农田加成 {craftPanel.totem_grid.farming_bonus_pct}% · 相邻共鸣{" "}
              {craftPanel.totem_grid.synergy_pairs} 对 ·{" "}
              {craftPanel.totem_grid.bagua_resonance ? "✓ 已激活《九宫八卦田》(+25%)" : "未激活八卦共鸣"}
              <HelpTip text="先解锁图腾，再于下方 3×3 九宫格中摆放。任意相邻不同图腾触发协同加成；中心格与上下左右 4 个不同图腾同时落位时触发《九宫八卦田》额外 +25%。" />
            </strong>
          </div>
          <div className="l3-toolbar">
            {craftPanel.totem_grid.totems.map((tm) => (
              <button
                key={tm.id}
                className={`btn-plain ${tm.unlocked ? "btn-primary" : ""}`}
                disabled={tm.unlocked}
                title={tm.desc}
                onClick={async () => {
                  await sendGameCommand({ cmd: "unlock_totem", totem_id: tm.id });
                  await refreshDrawer();
                }}
              >
                {tm.unlocked ? `✓ ${tm.name}` : `解锁 ${tm.name} (${tm.unlock_cost})`}
              </button>
            ))}
          </div>
          <div className="totem-grid">
            {craftPanel.totem_grid.slots.map((slot) => (
              <div key={slot.slot} className={`totem-cell ${slot.slot === 4 ? "center" : ""}`}>
                <div className="totem-cell-label">
                  #{slot.slot + 1} {slot.slot === 4 ? "(阵眼)" : ""}
                </div>
                <select
                  value={slot.totem_id ?? ""}
                  onChange={async (e) => {
                    const val = e.target.value;
                    await sendGameCommand({
                      cmd: "place_totem",
                      slot: slot.slot,
                      totem_id: val === "" ? null : val,
                    });
                    await refreshDrawer();
                  }}
                >
                  <option value="">空置</option>
                  {craftPanel.totem_grid.totems
                    .filter((t) => t.unlocked)
                    .map((t) => (
                      <option key={t.id} value={t.id}>
                        {t.name}
                      </option>
                    ))}
                </select>
              </div>
            ))}
          </div>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              草药晒制与 16 种田园茶饮（双杯并行） · 1杯：
              {craftPanel.tea.active_tea_name
                ? `${craftPanel.tea.active_tea_name} (${Math.ceil(craftPanel.tea.remaining_secs / 60)}m)`
                : "空"}{" "}
              · 2杯：
              {craftPanel.tea.second_tea_name
                ? `${craftPanel.tea.second_tea_name} (${Math.ceil(craftPanel.tea.second_remaining_secs / 60)}m)`
                : "空"}{" "}
              · 图鉴 {craftPanel.tea.discovered_count}/{craftPanel.tea.total_count}
              <HelpTip text="可同时生效 2 杯茶饮。可在晒架耗时 5m 低成本提前晒制茶干库存，并开启自动续杯。" />
            </strong>
            <button
              className="btn-plain"
              onClick={async () => {
                await sendGameCommand({ cmd: "toggle_tea_auto_refill" });
                await refreshDrawer();
              }}
            >
              自动续杯: {craftPanel.tea.auto_refill ? "开" : "关"}
            </button>
            {craftPanel.tea.drying_tea_name && (
              <span className="badge-warn">
                晒架晾晒中：{craftPanel.tea.drying_tea_name} ({craftPanel.tea.drying_progress_pct}%)
              </span>
            )}
          </div>
          <div className="ecology-grid">
            {craftPanel.tea.teas.map((tea) => (
              <div key={tea.id} className={`insect-card ${tea.active ? "btn-primary" : ""}`}>
                <div className="insect-title">
                  <span>{tea.name}</span>
                  <span className="insect-rarity">
                    {tea.duration_mins}m · 存{tea.dried_count}
                  </span>
                </div>
                <div className="insect-desc">{tea.desc}</div>
                <div style={{ marginTop: 6, display: "flex", gap: 6 }}>
                  <button
                    className="btn-plain"
                    onClick={async () => {
                      await sendGameCommand({ cmd: "brew_tea", tea_id: tea.id });
                      await refreshDrawer();
                    }}
                  >
                    {tea.dried_count > 0 ? "用库存冲泡" : tea.active ? `续泡 (${tea.cost})` : `冲泡 (${tea.cost})`}
                  </button>
                  <button
                    className="btn-plain"
                    disabled={Boolean(craftPanel.tea.drying_tea_name)}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "dry_tea", tea_id: tea.id });
                      await refreshDrawer();
                    }}
                  >
                    晒制({Math.max(20, Math.floor(tea.cost / 2))})
                  </button>
                </div>
              </div>
            ))}
          </div>

          {ecologyPanel && (
            <>
              <div className="l3-toolbar" style={{ marginTop: 14 }}>
                <strong>
                  昆虫微生态与立体共生 · 图鉴 {ecologyPanel.discovered_count}/
                  {ecologyPanel.total_count} · 生态全局倍率 {ecologyPanel.bonus_mult_pct}% ·
                  田间光环 {ecologyPanel.aura_bonus_pct}%
                  <HelpTip text="建造诱虫灯后每 2m 自动捕虫；将已发现的益虫装配至下方 4 个田间光环槽（流萤 +25%、独角仙 +20%、七星瓢虫 +15%、蚯蚓 +12%）可叠加农田加成。" />
                </strong>
                <button
                  className="btn-plain"
                  disabled={ecologyPanel.trap_lamp_built}
                  onClick={async () => {
                    await sendGameCommand({ cmd: "build_insect_trap" });
                    await refreshDrawer();
                  }}
                >
                  {ecologyPanel.trap_lamp_built
                    ? "✓ 诱虫灯运转中"
                    : `建诱虫灯 (${ecologyPanel.trap_cost}钱)`}
                </button>
                <span>
                  累计发现 {ecologyPanel.total_found} 次 · 稻田养鱼收获{" "}
                  {ecologyPanel.rice_fish_harvests} 次 · 林下菌菇收获{" "}
                  {ecologyPanel.understory_mushroom_harvests} 次
                </span>
              </div>
              <div className="l3-toolbar">
                <span>田间 4 槽昆虫光环：</span>
                {ecologyPanel.aura_slots.map((equippedId, idx) => (
                  <select
                    key={idx}
                    value={equippedId ?? ""}
                    onChange={async (e) => {
                      const val = e.target.value;
                      await sendGameCommand({
                        cmd: "equip_insect_aura",
                        slot: idx,
                        insect_id: val === "" ? null : val,
                      });
                      await refreshDrawer();
                    }}
                  >
                    <option value="">槽 #{idx + 1} 空置</option>
                    {ecologyPanel.insects
                      .filter((ins) => ins.discovered)
                      .map((ins) => (
                        <option key={ins.id} value={ins.id}>
                          {ins.name}
                        </option>
                      ))}
                  </select>
                ))}
              </div>
              <div className="ecology-grid">
                {ecologyPanel.insects.map((ins) => (
                  <div
                    key={ins.id}
                    className={`insect-card ${ins.discovered ? "discovered" : "undiscovered"}`}
                  >
                    <div className="insect-title">
                      <span>{ins.discovered ? ins.name : "？？？"}</span>
                      <span className="insect-rarity">{ins.rarity_label}</span>
                    </div>
                    <div className="insect-desc">
                      {ins.discovered ? ins.desc : "继续耕作收获或开启萤火虫光环以解锁图鉴"}
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      )}

      {activeTab === "wonder" && wonderPanel && (
        <div className="l3-panel">
          <div className="l3-toolbar">
            <strong>
              双亲杂交与 24 作物基因库 · 已解锁 {wonderPanel.genetics.unlocked_count}/
              {wonderPanel.genetics.total_count} · 基因全局加成{" "}
              {wonderPanel.genetics.bonus_mult_pct}%
              <HelpTip text="选择任意两种作物进行双亲杂交授粉，并派驻至少 1 名育种人力后推进培育进度，完成后有高概率培育出尚未解锁的永久基因词条。" />
            </strong>
            <InPlaceWorkforceBar
              nodeId="breeding"
              label="育种人力"
              drawer={drawer}
              onDone={refreshDrawer}
            />
            {wonderPanel.genetics.active_parent_a ? (
              <span>
                培育中：{wonderPanel.genetics.active_parent_a} ×{" "}
                {wonderPanel.genetics.active_parent_b} ({wonderPanel.genetics.progress_pct}%)
                {!drawer.breeding_catalyst_active && (
                  <button
                    className="btn-plain"
                    style={{ marginLeft: 8 }}
                    disabled={drawer.hud.workflow_energy < 30}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "catalyze_breeding" });
                      await refreshDrawer();
                    }}
                  >
                    精力催化(30)
                  </button>
                )}
                {drawer.breeding_catalyst_active && (
                  <span className="muted" style={{ marginLeft: 8 }}>
                    ✓ 已注入催化
                  </span>
                )}
                {wonderPanel.genetics.ready_to_claim && (
                  <button
                    className="btn-plain btn-primary"
                    style={{ marginLeft: 8 }}
                    onClick={async () => {
                      await sendGameCommand({ cmd: "claim_breeding" });
                      await refreshDrawer();
                    }}
                  >
                    收获基因
                  </button>
                )}
              </span>
            ) : (
              <>
                <select
                  value={breedParentA}
                  onChange={(e) => setBreedParentA(e.target.value)}
                >
                  {(farming?.catalog ?? []).map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
                </select>
                <span>×</span>
                <select
                  value={breedParentB}
                  onChange={(e) => setBreedParentB(e.target.value)}
                >
                  {(farming?.catalog ?? []).map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
                    </option>
                  ))}
                </select>
                <button
                  className="btn-plain btn-primary"
                  onClick={async () => {
                    await sendGameCommand({
                      cmd: "start_breeding",
                      parent_a: breedParentA,
                      parent_b: breedParentB,
                    });
                    await refreshDrawer();
                  }}
                >
                  开始杂交
                </button>
              </>
            )}
          </div>
          <div className="ecology-grid">
            {wonderPanel.genetics.genes.map((g) => (
              <div
                key={g.id}
                className={`insect-card ${g.unlocked ? "discovered" : "undiscovered"}`}
              >
                <div className="insect-title">
                  <span>{g.unlocked ? g.name : "未解锁基因"}</span>
                  <span className="insect-rarity">{g.unlocked ? "✓" : "?"}</span>
                </div>
                <div className="insect-desc">{g.unlocked ? g.desc : "通过双亲杂交育种解锁"}</div>
              </div>
            ))}
          </div>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              多年生果树双树嫁接 · 已培育 {wonderPanel.genetics.grafts.length}/
              {wonderPanel.genetics.max_grafts}
              <HelpTip text="花费铜钱将两种多年生果树进行双树嫁接，融合特性并永久提升全农田产率 +12%。" />
            </strong>
            <select value={graftTreeA} onChange={(e) => setGraftTreeA(e.target.value)}>
              {(farming?.catalog ?? [])
                .filter((c) => c.category === "perennial")
                .map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
            </select>
            <span>×</span>
            <select value={graftTreeB} onChange={(e) => setGraftTreeB(e.target.value)}>
              {(farming?.catalog ?? [])
                .filter((c) => c.category === "perennial")
                .map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
            </select>
            <button
              className="btn-plain"
              disabled={wonderPanel.genetics.grafts.length >= wonderPanel.genetics.max_grafts}
              onClick={async () => {
                await sendGameCommand({
                  cmd: "graft_trees",
                  tree_a: graftTreeA,
                  tree_b: graftTreeB,
                });
                await refreshDrawer();
              }}
            >
              嫁接 ({wonderPanel.genetics.graft_cost}钱)
            </button>
            {wonderPanel.genetics.grafts.map((g) => (
              <span key={g.id} className="badge-warn">
                {g.name} (+{g.bonus_pct}%)
              </span>
            ))}
          </div>

          <div className="l3-toolbar" style={{ marginTop: 14 }}>
            <strong>
              案头三槽纯陪伴盆景 · 总加成 {wonderPanel.bonsai.bonus_mult_pct}% ·{" "}
              {wonderPanel.bonsai.winter_immunity ? "✓ 已触发《岁寒三友》(免疫霜冻)" : "未触发岁寒三友"}
              <HelpTip text="3 个案头盆景槽位均不靠铜钱速成，仅随真实挂机时长与专注满载自然进阶。冬季升阶或达 Lv.5 触发《岁寒三友》。" />
            </strong>
            <button
              className="btn-plain"
              disabled={wonderPanel.bonsai.stage >= wonderPanel.bonsai.max_stage}
              onClick={async () => {
                await sendGameCommand({ cmd: "nurture_bonsai" });
                await refreshDrawer();
              }}
            >
              免费拂尘赏景
            </button>
          </div>
          <div className="ecology-grid">
            {wonderPanel.bonsai.slots.map((slot) => (
              <div key={slot.id} className="insect-card discovered">
                <div className="insect-title">
                  <span>
                    {slot.name} · Lv.{slot.stage}/{slot.max_stage}
                  </span>
                  <span className="insect-rarity">{slot.stage_name}</span>
                </div>
                <div className="insect-desc">
                  进度 {slot.progress_pct}% · 陪伴 {slot.age_hours}h
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
        </>
      )}
        </main>
      </div>
      <GlobalToast toast={toast} />
    </div>
  );
}
