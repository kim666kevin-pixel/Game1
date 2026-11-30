import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export interface HudSummary {
  skin_id: string;
  season_label: string;
  rate_display: string;
  focus_pct: number;
  pending_count: number;
  coin_display: string;
  solar_remaining_secs: number;
  warehouse_used: number;
  warehouse_capacity: number;
  warehouse_value_display: string;
  fishing_spot_name: string;
  fishing_progress_pct: number;
  bottle_count: number;
  claimable_tasks: number;
  plots_count: number;
  weather_label: string;
  insects_discovered: number;
  forage_zone_name: string;
  forage_progress_pct: number;
  active_tea_name?: string | null;
  tea_remaining_secs: number;
  has_traveler: boolean;
  bonsai_stage: number;
  workforce_allocated: number;
  workforce_capacity: number;
  workforce_idle: number;
  workforce_label: string;
  workflow_energy: number;
  workflow_energy_max: number;
  overdrive_secs: number;
  focus_tier_label: string;
}

export interface WorkforceAllocationDto {
  node_id: string;
  label: string;
  allocated: number;
  cap: number;
}

export interface WorkforceOverviewDto {
  pool_id: string;
  display_name: string;
  housing_level: number;
  housing_name: string;
  total_capacity: number;
  allocated_total: number;
  idle_count: number;
  next_housing_name?: string | null;
  next_housing_capacity?: number | null;
  next_housing_cost?: number | null;
  morale_ration_enabled: boolean;
  morale_active: boolean;
  allocations: WorkforceAllocationDto[];
}

export interface QuickActionItemDto {
  id: string;
  label: string;
  badge?: string | null;
  enabled: boolean;
}

export interface EventLogItem {
  ts_ms: number;
  text: string;
  fx_event?: string | null;
}

export interface OfflineReportDto {
  elapsed_secs: number;
  flux_gained_secs: number;
  wheat_gained_display: string;
  steps_executed: number;
  clock_skew_detected: boolean;
}

export interface DrawerQuickDto {
  hud: HudSummary;
  recent_events: EventLogItem[];
  auto_replant: boolean;
  boss_hidden: boolean;
  offline_flux_secs: number;
  last_offline_report?: OfflineReportDto | null;
  quick_actions: QuickActionItemDto[];
  next_unlock_hint?: string | null;
  workforce: WorkforceOverviewDto;
  tool_enchant_secs: number;
  breeding_catalyst_active: boolean;
}

export interface CropCatalogItemDto {
  id: string;
  name: string;
  category: string;
  category_label: string;
  grow_secs: number;
  base_yield: number;
  base_price: number;
  asset_key: string;
}

export interface WeatherViewDto {
  kind: string;
  name: string;
  effect_desc: string;
  bonus_desc: string;
  remaining_secs: number;
  protected: boolean;
  post_rain_mushroom_secs: number;
  reservoir_built: boolean;
  frost_shed_built: boolean;
  windbreak_built: boolean;
}

export interface PlotViewDto {
  plot_id: number;
  crop_id: string;
  crop_name: string;
  category: string;
  progress_pct: number;
  ready_count: number;
  fertility_pct: number;
  moisture_pct: number;
  ph: number;
  microbe_pct: number;
  rotation_streak: number;
  terrain: string;
  terrain_label: string;
  terrain_desc: string;
  land_tier: number;
  land_tier_label: string;
  upgrade_cost?: number | null;
  intercrop: string;
  intercrop_label: string;
}

export interface ReclaimViewDto {
  target_plot_id: number;
  progress_pct: number;
  remaining_secs: number;
}

export interface FarmingPanelDto {
  solar_term: string;
  season: string;
  solar_effect: string;
  unlock_cost: number;
  can_unlock_more: boolean;
  max_plots: number;
  irrigation_tier: number;
  irrigation_label: string;
  next_irrigation_cost?: number | null;
  next_irrigation_desc?: string | null;
  reclaim_active?: ReclaimViewDto | null;
  reclaim_next_duration_secs?: number | null;
  reclaim_gate_desc?: string | null;
  reclaim_gate_met: boolean;
  weather: WeatherViewDto;
  plots: PlotViewDto[];
  catalog: CropCatalogItemDto[];
}

export interface InsectViewDto {
  id: string;
  name: string;
  rarity_label: string;
  desc: string;
  discovered: boolean;
}

export interface EcologyPanelDto {
  discovered_count: number;
  total_count: number;
  total_found: number;
  bonus_mult_pct: number;
  rice_fish_harvests: number;
  understory_mushroom_harvests: number;
  trap_lamp_built: boolean;
  trap_cost: number;
  aura_slots: (string | null)[];
  aura_bonus_pct: number;
  insects: InsectViewDto[];
}

export interface FishingSpotViewDto {
  id: string;
  name: string;
  unlock_cost: number;
  cast_secs: number;
  unlocked: boolean;
  active: boolean;
}

export interface BaitViewDto {
  id: string;
  name: string;
  cost: number;
  desc: string;
  active: boolean;
}

export interface FishingPanelDto {
  active_spot_id: string;
  cast_progress_pct: number;
  bottle_count: number;
  total_catches: number;
  discovered_count: number;
  total_fish_count: number;
  active_bait_name?: string | null;
  bait_remaining_secs: number;
  journal_fragments: number;
  journal_chapters: number;
  journal_mult_pct: number;
  spots: FishingSpotViewDto[];
  baits: BaitViewDto[];
}

export interface ForageZoneViewDto {
  id: string;
  name: string;
  unlock_cost: number;
  forage_secs: number;
  desc: string;
  unlocked: boolean;
  active: boolean;
}

export interface ForagingPanelDto {
  active_zone_id: string;
  progress_pct: number;
  total_forages: number;
  discovered_count: number;
  total_item_count: number;
  zones: ForageZoneViewDto[];
}

export interface CompanionViewDto {
  id: string;
  name: string;
  role: string;
  desc: string;
  unlocked: boolean;
  unlock_cost: number;
  level: number;
  max_level: number;
  feed_cost: number;
  fetch_progress_pct: number;
  total_fetches: number;
}

export interface CompanionsPanelDto {
  farming_bonus_pct: number;
  fishing_bonus_pct: number;
  foraging_bonus_pct: number;
  weather_forecast?: string | null;
  companions: CompanionViewDto[];
}

export interface ForgeViewDto {
  tool_id: string;
  tool_name: string;
  target_tier: number;
  progress_pct: number;
  remaining_secs: number;
}

export interface ToolViewDto {
  id: string;
  name: string;
  desc: string;
  tier: number;
  tier_label: string;
  upgrade_cost?: number | null;
  forge_duration_secs?: number | null;
  reforge_cost: number;
  sharpness_pct: number;
  affix_ids: string[];
  affix_names: string[];
  locked_affixes: string[];
  affix_slots: number;
}

export interface ToolsPanelDto {
  farming_bonus_pct: number;
  fishing_bonus_pct: number;
  foraging_bonus_pct: number;
  active_forge?: ForgeViewDto | null;
  tools: ToolViewDto[];
}

export interface TotemDefViewDto {
  id: string;
  name: string;
  unlock_cost: number;
  desc: string;
  unlocked: boolean;
}

export interface TotemSlotViewDto {
  slot: number;
  totem_id?: string | null;
  totem_name?: string | null;
}

export interface TotemGridPanelDto {
  farming_bonus_pct: number;
  synergy_pairs: number;
  bagua_resonance: boolean;
  totems: TotemDefViewDto[];
  slots: TotemSlotViewDto[];
}

export interface TeaItemViewDto {
  id: string;
  name: string;
  cost: number;
  duration_mins: number;
  desc: string;
  active: boolean;
  discovered: boolean;
  dried_count: number;
}

export interface TeaPanelDto {
  active_tea_name?: string | null;
  remaining_secs: number;
  second_tea_name?: string | null;
  second_remaining_secs: number;
  auto_refill: boolean;
  drying_tea_name?: string | null;
  drying_progress_pct: number;
  total_brewed: number;
  discovered_count: number;
  total_count: number;
  teas: TeaItemViewDto[];
}

export interface CraftPanelDto {
  tools: ToolsPanelDto;
  totem_grid: TotemGridPanelDto;
  tea: TeaPanelDto;
}

export interface GeneViewDto {
  id: string;
  name: string;
  desc: string;
  unlocked: boolean;
}

export interface GraftedTreeDto {
  id: string;
  tree_a: string;
  tree_b: string;
  name: string;
  bonus_pct: number;
}

export interface GeneticsPanelDto {
  active_parent_a?: string | null;
  active_parent_b?: string | null;
  progress_pct: number;
  ready_to_claim: boolean;
  unlocked_count: number;
  total_count: number;
  bonus_mult_pct: number;
  total_breeds: number;
  grafts: GraftedTreeDto[];
  graft_cost: number;
  max_grafts: number;
  genes: GeneViewDto[];
}

export interface BonsaiSlotViewDto {
  id: string;
  name: string;
  stage: number;
  max_stage: number;
  stage_name: string;
  progress_pct: number;
  age_hours: number;
}

export interface BonsaiPanelDto {
  stage: number;
  max_stage: number;
  stage_name: string;
  progress_pct: number;
  age_hours: number;
  bonus_mult_pct: number;
  nurture_cost: number;
  winter_immunity: boolean;
  slots: BonsaiSlotViewDto[];
}

export interface PendingTravelerDto {
  id: string;
  name: string;
  intro: string;
  choice_a_label: string;
  choice_b_label: string;
}

export interface EventsPanelDto {
  pending_traveler?: PendingTravelerDto | null;
  travelers_hosted: number;
  next_traveler_secs: number;
  current_proverb: string;
  guessed_weather_name?: string | null;
  wins: number;
  streak: number;
  total_guesses: number;
}

export interface WonderPanelDto {
  genetics: GeneticsPanelDto;
  bonsai: BonsaiPanelDto;
  events: EventsPanelDto;
}

export interface CompendiumCategoryDto {
  id: string;
  name: string;
  discovered: number;
  total: number;
}

export interface ClueItemViewDto {
  id: string;
  name: string;
  source_desc: string;
  count: number;
}

export interface CompendiumEntryViewDto {
  id: string;
  category: string;
  category_label: string;
  state: "fog" | "hinted" | "discovered";
  display_name: string;
  hint_text: string;
}

export interface CompendiumPanelDto {
  discovered_total: number;
  hinted_total: number;
  total_entries: number;
  bonus_mult_pct: number;
  categories: CompendiumCategoryDto[];
  clues: ClueItemViewDto[];
  entries: CompendiumEntryViewDto[];
}

export interface FestivalRequirementDto {
  label: string;
  current: number;
  target: number;
  met: boolean;
}

export interface EndgamePanelDto {
  festival_completed: boolean;
  can_complete_festival: boolean;
  farm_manager_unlocked: boolean;
  farm_manager_enabled: boolean;
  era2_ready: boolean;
  festival_bonus_pct: number;
  festival_coin_cost: number;
  requirements: FestivalRequirementDto[];
  era2_inheritance_notes: string[];
}

export interface CompendiumEndgamePanelDto {
  compendium: CompendiumPanelDto;
  endgame: EndgamePanelDto;
}

export interface TaskViewDto {
  task_id: string;
  title: string;
  progress: number;
  target: number;
  reward_coins: number;
  claimable: boolean;
}

export interface TechViewDto {
  id: string;
  name: string;
  branch: string;
  cost: number;
  desc: string;
  unlocked: boolean;
}

export interface ProgressionPanelDto {
  mastery_global_level: number;
  mastery_global_mult_pct: number;
  unlocked_tech_count: number;
  total_tech_count: number;
  tasks: TaskViewDto[];
  techs: TechViewDto[];
}

export type ItemCategory = "crop" | "fish" | "forage" | "curio";

export interface SeedStockViewDto {
  crop_id: string;
  name: string;
  count: number;
  buy_cost_per_seed: number;
  is_perennial: boolean;
}

export interface InventoryItemViewDto {
  item_id: string;
  name: string;
  category: ItemCategory;
  category_label: string;
  quantity: number;
  unit_price: number;
  total_value: number;
  locked: boolean;
  price_mult_pct: number;
  sluggish: boolean;
}

export interface InventoryPanelDto {
  used_count: number;
  capacity: number;
  upgrade_level: number;
  upgrade_cost: number;
  auto_sell: boolean;
  total_value_display: string;
  saturation_active: boolean;
  sapling_stock: number;
  sapling_restock_secs: number;
  seeds: SeedStockViewDto[];
  items: InventoryItemViewDto[];
}

export interface MilestoneViewDto {
  id: string;
  title: string;
  progress: number;
  target: number;
  reward_coins: number;
  claimable: boolean;
  claimed: boolean;
}

export interface InspirationViewDto {
  id: string;
  name: string;
  condition_desc: string;
  effect_desc: string;
  unlocked: boolean;
}

export interface TasksPanelDto {
  tasks: TaskViewDto[];
  completed_count: number;
  claimable_count: number;
  mastery_global_level: number;
  mastery_global_mult_pct: number;
  milestones: MilestoneViewDto[];
  claimable_milestones: number;
  claimed_milestones_count: number;
}

export interface TechPanelDto {
  unlocked_tech_count: number;
  total_tech_count: number;
  mastery_global_level: number;
  mastery_global_mult_pct: number;
  techs: TechViewDto[];
  inspirations: InspirationViewDto[];
  unlocked_inspirations_count: number;
}

export type FocusSensorMode = "activity_poll" | "pure_time" | "pomodoro";

export type GameCommand =
  | { cmd: "harvest_all"; node_group: string }
  | { cmd: "plant_crop"; plot_id: number; crop_id: string }
  | { cmd: "irrigate_all" }
  | { cmd: "upgrade_irrigation" }
  | { cmd: "unlock_plot" }
  | { cmd: "buy_seed"; crop_id: string; qty: number }
  | { cmd: "select_fishing_spot"; spot_id: string }
  | { cmd: "open_bottle" }
  | { cmd: "unlock_tech"; tech_id: string }
  | { cmd: "claim_task"; task_id: string }
  | { cmd: "claim_all_tasks" }
  | { cmd: "sell_item"; item_id: string; amount: number }
  | { cmd: "sell_all"; category: string | null }
  | { cmd: "toggle_item_lock"; item_id: string }
  | { cmd: "upgrade_warehouse" }
  | { cmd: "toggle_auto_sell" }
  | { cmd: "upgrade_plot_tier"; plot_id: number }
  | { cmd: "apply_green_manure"; plot_id: number }
  | { cmd: "set_intercrop"; plot_id: number; intercrop: string }
  | { cmd: "build_weather_defense"; defense_id: string }
  | { cmd: "apply_bait"; bait_id: string }
  | { cmd: "select_forage_zone"; zone_id: string }
  | { cmd: "unlock_companion"; companion_id: string }
  | { cmd: "feed_companion"; companion_id: string }
  | { cmd: "upgrade_tool"; tool_id: string }
  | { cmd: "reforge_tool"; tool_id: string }
  | { cmd: "toggle_lock_affix"; tool_id: string; affix_id: string }
  | { cmd: "unlock_totem"; totem_id: string }
  | { cmd: "place_totem"; slot: number; totem_id: string | null }
  | { cmd: "brew_tea"; tea_id: string }
  | { cmd: "dry_tea"; tea_id: string }
  | { cmd: "toggle_tea_auto_refill" }
  | { cmd: "build_insect_trap" }
  | { cmd: "equip_insect_aura"; slot: number; insect_id: string | null }
  | { cmd: "start_breeding"; parent_a: string; parent_b: string }
  | { cmd: "claim_breeding" }
  | { cmd: "graft_trees"; tree_a: string; tree_b: string }
  | { cmd: "nurture_bonsai" }
  | { cmd: "use_clue"; clue_id: string }
  | { cmd: "resolve_traveler"; choice: number }
  | { cmd: "place_weather_guess"; weather_kind: string }
  | { cmd: "claim_milestone"; milestone_id: string }
  | { cmd: "claim_all_milestones" }
  | { cmd: "complete_harvest_festival" }
  | { cmd: "toggle_farm_manager" }
  | { cmd: "allocate_workforce"; node_id: string; delta: number }
  | { cmd: "fill_workforce"; node_id: string }
  | { cmd: "reclaim_idle_workforce" }
  | { cmd: "upgrade_housing" }
  | { cmd: "toggle_morale_ration" }
  | { cmd: "focus_reforge_tool"; tool_id: string }
  | { cmd: "focus_enchant_tools" }
  | { cmd: "catalyze_breeding" }
  | { cmd: "pulse_focus"; active_secs: number }
  | { cmd: "consume_offline_flux"; secs: number }
  | { cmd: "toggle_auto_replant" }
  | { cmd: "activate_focus_overdrive" }
  | { cmd: "toggle_disguise_skin"; skin_id: string }
  | { cmd: "set_boss_hidden"; hidden: boolean };

export interface CommandResult {
  ok: boolean;
  message: string;
  hud: HudSummary;
}

const TOKEN_STORAGE_KEY = "game1_l3_session_token";

function initSessionToken(): string | null {
  if (typeof window === "undefined") return null;
  const hash = window.location.hash;
  const qIdx = hash.indexOf("?");
  if (qIdx >= 0) {
    const params = new URLSearchParams(hash.slice(qIdx + 1));
    const tok = params.get("token");
    if (tok) {
      sessionStorage.setItem(TOKEN_STORAGE_KEY, tok);
      const cleanHash = hash.slice(0, qIdx);
      window.history.replaceState(null, "", `${window.location.pathname}${cleanHash}`);
      return tok;
    }
  }
  return sessionStorage.getItem(TOKEN_STORAGE_KEY);
}

const SESSION_TOKEN = initSessionToken();

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function httpJson<T>(path: string, init?: RequestInit): Promise<T | null> {
  if (!SESSION_TOKEN) return null;
  const res = await fetch(path, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      "X-Game1-Token": SESSION_TOKEN,
      ...(init?.headers ?? {}),
    },
  });
  if (!res.ok) return null;
  return (await res.json()) as T;
}

export async function fetchHudSummary(): Promise<HudSummary | null> {
  if (isTauriRuntime()) return invoke<HudSummary>("get_hud_summary");
  return httpJson<HudSummary>("/api/hud");
}

export async function fetchDrawerQuick(): Promise<DrawerQuickDto | null> {
  if (isTauriRuntime()) return invoke<DrawerQuickDto>("get_drawer_quick");
  return httpJson<DrawerQuickDto>("/api/drawer");
}

export async function fetchFarmingPanel(): Promise<FarmingPanelDto | null> {
  if (isTauriRuntime()) return invoke<FarmingPanelDto>("get_farming_panel");
  return httpJson<FarmingPanelDto>("/api/panel/farming");
}

export async function fetchFishingPanel(): Promise<FishingPanelDto | null> {
  if (isTauriRuntime()) return invoke<FishingPanelDto>("get_fishing_panel");
  return httpJson<FishingPanelDto>("/api/panel/fishing");
}

export async function fetchProgressionPanel(): Promise<ProgressionPanelDto | null> {
  if (isTauriRuntime()) return invoke<ProgressionPanelDto>("get_progression_panel");
  return httpJson<ProgressionPanelDto>("/api/panel/progression");
}

export async function fetchInventoryPanel(): Promise<InventoryPanelDto | null> {
  if (isTauriRuntime()) return invoke<InventoryPanelDto>("get_inventory_panel");
  return httpJson<InventoryPanelDto>("/api/panel/inventory");
}

export async function fetchTasksPanel(): Promise<TasksPanelDto | null> {
  if (isTauriRuntime()) return invoke<TasksPanelDto>("get_tasks_panel");
  return httpJson<TasksPanelDto>("/api/panel/tasks");
}

export async function fetchTechPanel(): Promise<TechPanelDto | null> {
  if (isTauriRuntime()) return invoke<TechPanelDto>("get_tech_panel");
  return httpJson<TechPanelDto>("/api/panel/tech");
}

export async function fetchEcologyPanel(): Promise<EcologyPanelDto | null> {
  if (isTauriRuntime()) return invoke<EcologyPanelDto>("get_ecology_panel");
  return httpJson<EcologyPanelDto>("/api/panel/ecology");
}

export async function fetchForagingPanel(): Promise<ForagingPanelDto | null> {
  if (isTauriRuntime()) return invoke<ForagingPanelDto>("get_foraging_panel");
  return httpJson<ForagingPanelDto>("/api/panel/foraging");
}

export async function fetchCompanionsPanel(): Promise<CompanionsPanelDto | null> {
  if (isTauriRuntime()) return invoke<CompanionsPanelDto>("get_companions_panel");
  return httpJson<CompanionsPanelDto>("/api/panel/companions");
}

export async function fetchCraftPanel(): Promise<CraftPanelDto | null> {
  if (isTauriRuntime()) return invoke<CraftPanelDto>("get_craft_panel");
  return httpJson<CraftPanelDto>("/api/panel/craft");
}

export async function fetchWonderPanel(): Promise<WonderPanelDto | null> {
  if (isTauriRuntime()) return invoke<WonderPanelDto>("get_wonder_panel");
  return httpJson<WonderPanelDto>("/api/panel/wonder");
}

export async function fetchCompendiumPanel(): Promise<CompendiumEndgamePanelDto | null> {
  if (isTauriRuntime()) return invoke<CompendiumEndgamePanelDto>("get_compendium_panel");
  return httpJson<CompendiumEndgamePanelDto>("/api/panel/compendium");
}

export async function sendGameCommand(cmd: GameCommand): Promise<CommandResult | null> {
  if (isTauriRuntime()) return invoke<CommandResult>("dispatch_command", { cmd });
  return httpJson<CommandResult>("/api/command", {
    method: "POST",
    body: JSON.stringify(cmd),
  });
}

export async function fetchSensorMode(): Promise<FocusSensorMode | null> {
  if (isTauriRuntime()) return invoke<FocusSensorMode>("get_sensor_mode");
  const res = await httpJson<{ mode: FocusSensorMode }>("/api/sensor");
  return res?.mode ?? null;
}

export async function setSensorMode(mode: FocusSensorMode): Promise<FocusSensorMode | null> {
  if (isTauriRuntime()) return invoke<FocusSensorMode>("set_sensor_mode", { mode });
  const res = await httpJson<{ mode: FocusSensorMode }>("/api/sensor", {
    method: "POST",
    body: JSON.stringify({ mode }),
  });
  return res?.mode ?? null;
}

export async function exportSaveCode(): Promise<string | null> {
  if (isTauriRuntime()) return invoke<string>("export_save_code");
  const res = await httpJson<{ code: string }>("/api/save/export");
  return res?.code ?? null;
}

export async function importSaveCode(code: string): Promise<HudSummary | null> {
  if (isTauriRuntime()) return invoke<HudSummary>("import_save_code", { code });
  const res = await httpJson<{ ok: boolean; hud: HudSummary }>("/api/save/import", {
    method: "POST",
    body: JSON.stringify({ code }),
  });
  return res?.hud ?? null;
}

export async function saveNow(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("save_now");
    return;
  }
  await httpJson<{ ok: boolean }>("/api/save/now", { method: "POST" });
}

export async function setCaptureExcluded(excluded: boolean): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_capture_excluded", { excluded });
}

export async function startL1DragAndSnap(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().startDragging();
  await invoke("snap_l1_to_edge");
}

export async function toggleL2Drawer(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("toggle_l2_drawer");
}

export async function hideL2Drawer(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("hide_l2_drawer");
}

export async function toggleBossKey(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("toggle_boss_key");
}

export async function openL3Console(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("open_l3_console");
}
