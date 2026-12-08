import { useCallback, useEffect, useRef, useState } from "react";
import type React from "react";
import {
  CellarPanelDto,
  CityGridPanelDto,
  CommercePanelDto,
  CompanionsPanelDto,
  CompendiumEndgamePanelDto,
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
  fetchSaveStatus,
  fetchSensorMode,
  fetchTasksPanel,
  fetchTechPanel,
  fetchWonderPanel,
  FishingPanelDto,
  FocusSensorMode,
  ForagingPanelDto,
  GameCommand,
  GreenhousePanelDto,
  hasAuthError,
  HeirloomChroniclePanelDto,
  hideL2Drawer,
  HudSummary,
  InventoryPanelDto,
  KitchenPanelDto,
  LivestockPanelDto,
  ManorPanelDto,
  SaveStatusDto,
  sendGameCommand,
  setSensorMode,
  subscribeAuthError,
  TasksPanelDto,
  TechPanelDto,
  TrusteeshipPanelDto,
  WonderPanelDto,
  WorkshopsPanelDto,
} from "../tauriBridge";
import type { Era2Tab } from "../Era2Console";
import type { Era3Tab } from "../Era3Console";
import type { Era4TabId } from "../Era4Console";
import type { Era5TabId } from "../Era5Console";
import type { Era6TabId } from "../Era6Console";
import { spawnFloatGain, ToastState } from "../components/hmi/ToastAndFloatGain";

export type RouteKind = "l1" | "l2" | "l3";
export type EraMode = "era1" | "era2" | "era3" | "era4" | "era5" | "era6";
export type Era1TabId =
  | "farming"
  | "fishing"
  | "foraging"
  | "inventory"
  | "craft"
  | "tasks"
  | "wonder"
  | "tech"
  | "compendium";

export const DEFAULT_HUD: HudSummary = {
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
  focus_inertia_phase: "fast_decay",
};

export const DEFAULT_DRAWER: DrawerQuickDto = {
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

export function getRoute(): RouteKind {
  const hash = window.location.hash.split("?")[0].replace(/^#\/?/, "");
  if (hash === "l1") return "l1";
  if (hash === "l2") return "l2";
  return "l3";
}

const QUICK_ACTION_CMD_MAP: Record<string, Record<string, unknown>> = {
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
  e4_collect_steam: { cmd: "collect_era4_steam_outputs" },
  e4_sell_overflow: { cmd: "sell_all_era4_overflow" },
  e4_collect_caravans: { cmd: "collect_era4_caravan_profits" },
  e4_steam_overclock: { cmd: "era4_focus_steam_overclock" },
  e4_collect_expedition: { cmd: "collect_era4_expedition_rewards" },
  e4_flux_boost: { cmd: "consume_offline_flux", secs: 300 },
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

export function usePollingEngine() {
  const [route, setRoute] = useState<RouteKind>(getRoute);
  const [hud, setHud] = useState<HudSummary>(DEFAULT_HUD);
  const [drawer, setDrawer] = useState<DrawerQuickDto>(DEFAULT_DRAWER);
  const [saveStatus, setSaveStatus] = useState<SaveStatusDto | null>(null);
  const [tickerTick, setTickerTick] = useState<number>(0);
  const [l1HoverPaused, setL1HoverPaused] = useState<boolean>(false);
  const [sensor, setSensor] = useState<FocusSensorMode>("activity_poll");
  const [authError, setAuthError] = useState<boolean>(hasAuthError);
  const [toast, setToast] = useState<ToastState | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const [eraMode, setEraMode] = useState<EraMode>("era1");
  const [l3Tab, setL3Tab] = useState<Era1TabId>("farming");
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

  // Era 1 panels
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

  // Era 2 panels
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

  // Era 3 panels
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

  // Era 4 panels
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

  // Era 5 panels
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

  // Era 6 panels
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
  const refreshSeqRef = useRef<number>(0);

  const refreshHeirloom = useCallback(() => {
    void fetchHeirloomChroniclePanel().then((hc) => {
      if (hc) setHeirloomPanel(hc);
    });
  }, []);

  const refreshDrawer = useCallback(async () => {
    const seq = ++refreshSeqRef.current;
    const [next, st] = await Promise.all([fetchDrawerQuick(), fetchSaveStatus()]);
    if (seq !== refreshSeqRef.current) return;
    if (st) setSaveStatus(st);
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
      const [wo, inv, fa] = await Promise.all([
        fetchWonderPanel(),
        fetchInventoryPanel(),
        !farming ? fetchFarmingPanel() : Promise.resolve(null),
      ]);
      if (wo) setWonderPanel(wo);
      if (inv) setInventory(inv);
      if (fa) setFarming(fa);
    } else if (l3Tab === "tech") {
      const te = await fetchTechPanel();
      if (te) setTechPanel(te);
    } else if (l3Tab === "compendium") {
      const [cmp, hc] = await Promise.all([fetchCompendiumPanel(), fetchHeirloomChroniclePanel()]);
      if (cmp) setCompendiumPanel(cmp);
      if (hc) setHeirloomPanel(hc);
    }
  }, [route, eraMode, era2Tab, era3Tab, era4Tab, era5Tab, era6Tab, l3Tab, farming]);

  useEffect(() => {
    setAuthError(hasAuthError());
    return subscribeAuthError(() => setAuthError(true));
  }, []);

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    const qEra = params.get("era");
    const qTab = params.get("tab");
    if (
      qEra === "era1" ||
      qEra === "era2" ||
      qEra === "era3" ||
      qEra === "era4" ||
      qEra === "era5" ||
      qEra === "era6"
    ) {
      era2AutoSwitchedRef.current = true;
      era3AutoSwitchedRef.current = true;
      era4AutoSwitchedRef.current = true;
      era5AutoSwitchedRef.current = true;
      era6AutoSwitchedRef.current = true;
      setEraMode(qEra);
    }
    if (qTab) {
      if (qEra === "era6") {
        const mapped = qTab === "tech" ? "e6_tech" : qTab === "compendium" ? "e6_compendium" : qTab;
        setEra6Tab(mapped as Era6TabId);
      } else if (qEra === "era5") {
        const mapped = qTab === "tech" ? "e5_tech" : qTab === "compendium" ? "e5_compendium" : qTab;
        setEra5Tab(mapped as Era5TabId);
      } else if (qEra === "era4") {
        const mapped = qTab === "tech" ? "e4_tech" : qTab === "compendium" ? "e4_compendium" : qTab;
        setEra4Tab(mapped as Era4TabId);
      } else if (qEra === "era3") {
        const mapped = qTab === "tech" ? "e3_tech" : qTab === "compendium" ? "e3_compendium" : qTab;
        setEra3Tab(mapped as Era3Tab);
      } else if (qEra === "era2") {
        const mapped = qTab === "tech" ? "e2_tech" : qTab === "compendium" ? "e2_compendium" : qTab;
        setEra2Tab(mapped as Era2Tab);
      } else {
        setL3Tab(qTab as Era1TabId);
      }
    }
  }, []);

  useEffect(() => {
    const onHashChange = () => setRoute(getRoute());
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  useEffect(() => {
    let cancelled = false;
    let timerId: number | null = null;
    const loop = async () => {
      if (cancelled) return;
      if (!l1HoverPaused) {
        setTickerTick((t) => t + 1);
      }
      if (route === "l2" || route === "l3") {
        await refreshDrawer();
      } else {
        const [next, st] = await Promise.all([fetchHudSummary(), fetchSaveStatus()]);
        if (!cancelled) {
          if (next) setHud(next);
          if (st) setSaveStatus(st);
        }
      }
      if (!cancelled) {
        timerId = window.setTimeout(() => void loop(), 1000);
      }
    };
    timerId = window.setTimeout(() => void loop(), 1000);
    return () => {
      cancelled = true;
      if (timerId !== null) window.clearTimeout(timerId);
    };
  }, [route, l1HoverPaused, refreshDrawer]);

  useEffect(() => {
    void fetchSensorMode().then((m) => {
      if (m) setSensor(m);
    });
    if (route === "l3") {
      void refreshDrawer();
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
      try {
        const res = await sendGameCommand(cmd as GameCommand);
        if (res) {
          if (res.hud) setHud(res.hud);
          showToast(res.message, res.ok);
          if (res.ok && floatText && evt) {
            spawnFloatGain(floatText, evt.clientX, evt.clientY);
          }
        }
        await refreshDrawer();
        return res;
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        showToast(msg || "指令执行异常", false);
        await refreshDrawer();
        return null;
      }
    },
    [refreshDrawer, showToast],
  );

  const runQuickAction = useCallback(
    async (actionId: string) => {
      const cmd = QUICK_ACTION_CMD_MAP[actionId];
      if (!cmd) return;
      await execCommand(cmd);
    },
    [execCommand],
  );

  const changeSensorMode = useCallback(
    async (next: FocusSensorMode) => {
      try {
        setSensor(next);
        await setSensorMode(next);
        showToast(next === "pomodoro" ? "已切换至番茄钟稳态（75% 心流）" : "已更新专注采集模式");
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        showToast(`切换专注模式失败：${msg || "未知错误"}`, false);
      } finally {
        await refreshDrawer();
      }
    },
    [refreshDrawer, showToast],
  );

  return {
    route,
    authError,
    hud,
    drawer,
    saveStatus,
    tickerTick,
    l1HoverPaused,
    setL1HoverPaused,
    sensor,
    changeSensorMode,
    toast,
    showToast,
    eraMode,
    setEraMode,
    l3Tab,
    setL3Tab,
    era2Tab,
    setEra2Tab,
    era3Tab,
    setEra3Tab,
    era4Tab,
    setEra4Tab,
    era5Tab,
    setEra5Tab,
    era6Tab,
    setEra6Tab,
    refreshDrawer,
    refreshHeirloom,
    execCommand,
    runQuickAction,
    farming,
    fishing,
    inventory,
    tasksPanel,
    techPanel,
    ecologyPanel,
    foragingPanel,
    companionsPanel,
    craftPanel,
    wonderPanel,
    compendiumPanel,
    era2Overview,
    era2Trusteeship,
    era2Livestock,
    era2Workshops,
    era2Cellar,
    era2Kitchen,
    era2Crafts,
    era2Greenhouse,
    era2Commerce,
    era2Manor,
    era2Tech,
    era2Compendium,
    era2Warehouse,
    era3Overview,
    era3Wilderness,
    era3Metallurgy,
    era3Shipping,
    era3Market,
    era3Hydro,
    era3Civic,
    era3Research,
    era3Militia,
    era3Governance,
    era3Progression,
    era4Overview,
    era4Grid,
    era4Steam,
    era4Trade,
    era4Bank,
    era4Prestige,
    era4Scripting,
    era4Guilds,
    era4Notables,
    era4PrintLuxury,
    era4MilitaryCouncil,
    era4Progression,
    era5Overview,
    era5Provinces,
    era5FuturesWarehouse,
    era5HeavyIndustry,
    era5RailwaysGovernors,
    era5CabinetPolicy,
    era5DiplomacyMuseum,
    era5OceanVoyage,
    era5Frontier,
    era5Wonders,
    era5Tech,
    era5Compendium,
    era6Overview,
    era6GridCompute,
    era6BankWarehouse,
    era6FarmUniversity,
    era6PrestigeTimelines,
    era6CouncilExpedition,
    era6WondersSpark,
    era6Tech,
    era6Compendium,
    heirloomPanel,
  };
}
