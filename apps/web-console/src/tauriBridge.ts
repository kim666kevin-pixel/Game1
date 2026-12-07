import { invoke } from "@tauri-apps/api/core";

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
  era2_unlocked?: boolean;
  silver_display?: string;
  era2_rate_display?: string;
  era2_pending_count?: number;
  craftsmanship_energy?: number;
  craftsmanship_energy_max?: number;
  era2_workforce_allocated?: number;
  era2_workforce_capacity?: number;
  era2_workforce_idle?: number;
  era2_reputation?: number;
  era2_nobility_title?: string;
  era2_highlight_hint?: string | null;
  era3_unlocked?: boolean;
  town_coins_display?: string;
  era3_science_display?: string;
  era3_workforce_allocated?: number;
  era3_workforce_capacity?: number;
  era3_workforce_idle?: number;
  collective_flow_energy?: number;
  collective_flow_energy_max?: number;
  era3_morale_pct?: number;
  era3_hydro_kw?: number;
  era3_combat_stage?: number;
  era3_rate_display?: string;
  offline_digest_pending_label?: string | null;
  ready_heirloom_count?: number;
  era4_unlocked?: boolean;
  guild_gold_display?: string;
  era4_culture_display?: string;
  era4_workforce_allocated?: number;
  era4_workforce_capacity?: number;
  era4_workforce_idle?: number;
  overclock_energy?: number;
  overclock_energy_max?: number;
  era4_morale_pct?: number;
  era4_expedition_stage?: number;
  era4_rate_display?: string;
  era4_preview_legacy_points?: number;
  era5_unlocked?: boolean;
  treasury_pounds_display?: string;
  era5_soft_power_display?: string;
  era5_workforce_allocated?: number;
  era5_workforce_capacity?: number;
  era5_workforce_idle?: number;
  executive_energy?: number;
  executive_energy_max?: number;
  era5_frontier_stage?: number;
  era5_rate_display?: string;
  era6_unlocked?: boolean;
  global_credits_display?: string;
  era6_flops_display?: string;
  era6_workforce_allocated?: number;
  era6_workforce_capacity?: number;
  era6_workforce_idle?: number;
  singularity_pulse?: number;
  singularity_pulse_max?: number;
  era6_rate_display?: string;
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
  priority?: "primary" | "normal" | string | null;
  sub_label?: string | null;
}

export interface EventLogItem {
  ts_ms: number;
  text: string;
  fx_event?: string | null;
  level?: "gold" | "sage" | "blue" | "muted" | string | null;
  target_tab?: string | null;
}

export interface Era2WarehouseItemDto {
  item_id: string;
  name: string;
  category: string;
  quantity: number;
  unit_silver_price: number;
  saturation_pct: number;
  cold_chain_applied: boolean;
  locked_for_orders: boolean;
  recommend_tag?: string | null;
  sell_kind: string;
}

export interface Era2WarehousePanelDto {
  auto_lock: boolean;
  cold_storage_level: number;
  cold_storage_name: string;
  cold_storage_mult_pct: number;
  next_cold_storage_name?: string | null;
  next_cold_storage_cost?: number | null;
  total_items: number;
  overflow_sell_silver: number;
  items: Era2WarehouseItemDto[];
}

export interface OfflineHighlightDto {
  text: string;
  target_era: string;
  target_tab: string;
}

export interface OfflineReportDto {
  elapsed_secs: number;
  flux_gained_secs: number;
  wheat_gained_display: string;
  steps_executed: number;
  clock_skew_detected: boolean;
  era_label?: string;
  currency_label?: string;
  currency_gained_display?: string;
  highlights?: OfflineHighlightDto[];
  show_digest?: boolean;
}

export interface UnlockConditionDto {
  label: string;
  met: boolean;
  source_hint?: string | null;
}

export interface UnlockRoadmapItemDto {
  tab_id: string;
  tab_name: string;
  unlocked: boolean;
  conditions: UnlockConditionDto[];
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
  unlocked_tabs: string[];
  workforce: WorkforceOverviewDto;
  tool_enchant_secs: number;
  breeding_catalyst_active: boolean;
  era1_unlock_roadmap?: UnlockRoadmapItemDto[];
  era2_unlocked_tabs?: string[];
  era2_next_unlock_hint?: string | null;
  era2_unlock_roadmap?: UnlockRoadmapItemDto[];
  era3_unlocked_tabs?: string[];
  era3_next_unlock_hint?: string | null;
  era3_unlock_roadmap?: UnlockRoadmapItemDto[];
  era4_unlocked_tabs?: string[];
  era4_next_unlock_hint?: string | null;
  era4_unlock_roadmap?: UnlockRoadmapItemDto[];
  era5_unlocked_tabs?: string[];
  era5_next_unlock_hint?: string | null;
  era5_unlock_roadmap?: UnlockRoadmapItemDto[];
  era6_unlocked_tabs?: string[];
  era6_next_unlock_hint?: string | null;
  era6_unlock_roadmap?: UnlockRoadmapItemDto[];
}

export interface Era2OverviewPanelDto {
  unlocked: boolean;
  silver_display: string;
  silver_raw: number;
  reputation: number;
  nobility_title: string;
  craftsmanship_energy: number;
  craftsmanship_energy_max: number;
  workshop_overdrive_secs: number;
  breeding_shiny_catalyst_active: boolean;
  craft_engrave_charges: number;
  cellar_warp_count: number;
  workforce: WorkforceOverviewDto;
  unlocked_tabs: string[];
}

export interface TrusteeshipPanelDto {
  feed_ratio_pct: number;
  cellar_kitchen_ratio_pct: number;
  market_sell_ratio_pct: number;
  safety_stock_floor: number;
  raw_feed_supply_pool: number;
  raw_craft_supply_pool: number;
  manure_buff_active: boolean;
  manure_countdown_secs: number;
  total_manure_cycles: number;
  era1_plots_count: number;
  silver_from_trusteeship_rate: number;
  farm_manager_zero_cost: boolean;
}

export interface LivestockSpeciesDef {
  id: string;
  name: string;
  tier: number;
  cycle_secs: number;
  product_id: string;
  product_name: string;
  base_yield: number;
  base_silver_price: number;
}

export interface FeedDef {
  id: string;
  name: string;
  speed_bonus: number;
  yield_bonus: number;
  breed_bonus: number;
  raw_feed_cost: number;
  silver_fallback_cost: number;
  desc: string;
}

export interface BarnSlotViewDto {
  barn_id: number;
  tier: number;
  tier_name: string;
  species_id: string;
  species_name: string;
  feed_id: string;
  feed_name: string;
  product_name: string;
  progress_pct: number;
  ready_count: number;
  tended: boolean;
  pureblood: boolean;
  next_tier_cost?: number | null;
  next_tier_name?: string | null;
}

export interface Era2GoodStockDto {
  good_id: string;
  name: string;
  quantity: number;
  unit_silver_price: number;
  saturation_pct: number;
}

export interface LivestockPanelDto {
  barns: BarnSlotViewDto[];
  max_barns: number;
  can_build_new_barn: boolean;
  new_barn_cost: number;
  active_build_desc?: string | null;
  active_build_pct: number;
  tended_barns_count: number;
  tend_capacity: number;
  species_catalog: LivestockSpeciesDef[];
  feed_catalog: FeedDef[];
  species_mastery: Record<string, number>;
  traits_discovered_count: number;
  traits_total: number;
  shinies_discovered_count: number;
  shinies_total: number;
  pureblood_certified: string[];
  active_breeding_species?: string | null;
  active_breeding_pct: number;
  master_aniu_unlocked: boolean;
  master_aniu_enabled: boolean;
  master_aniu_cost: number;
  goods: Era2GoodStockDto[];
  total_animal_harvests: number;
}

export interface WorkshopRecipeDef {
  id: string;
  name: string;
  workshop: string;
  cycle_secs: number;
  raw_craft_cost: number;
  base_silver_price: number;
  oil_cake_return: number;
}

export interface WorkshopQueueViewDto {
  queue_idx: number;
  recipe_id: string;
  recipe_name: string;
  progress_pct: number;
  loop_enabled: boolean;
  powered: boolean;
}

export interface WorkshopBuildingViewDto {
  workshop_id: string;
  name: string;
  unlocked_queues: number;
  max_queues: number;
  next_queue_cost?: number | null;
  mastery_level: number;
  queues: WorkshopQueueViewDto[];
}

export interface WorkshopsPanelDto {
  buildings: WorkshopBuildingViewDto[];
  recipes: WorkshopRecipeDef[];
  total_batches: number;
  fine_batches: number;
  perfect_batches: number;
  total_oil_cake_returned: number;
  overdrive_crit_ready: boolean;
  active_powered_queues: number;
  total_unlocked_queues: number;
}

export interface CellarRecipeDef {
  id: string;
  name: string;
  category: string;
  base_silver_value: number;
  raw_craft_cost: number;
}

export interface BarrelTypeDef {
  id: string;
  name: string;
  silver_cost: number;
  value_mult: number;
  speed_mult: number;
  affix_mult: number;
  condiment_bonus: number;
  desc: string;
}

export interface CellarSlotViewDto {
  slot_id: number;
  recipe_id?: string | null;
  recipe_name?: string | null;
  barrel_id: string;
  barrel_name: string;
  elapsed_hours: number;
  current_tier: number;
  current_tier_name: string;
  value_mult: number;
  target_tier: number;
  estimated_silver: number;
  powered: boolean;
  ready_to_uncork: boolean;
}

export interface CellarPanelDto {
  slot_capacity: number;
  max_slots: number;
  next_expand_cost?: number | null;
  next_expand_rep?: number | null;
  slots: CellarSlotViewDto[];
  recipes: CellarRecipeDef[];
  barrels: BarrelTypeDef[];
  unlocked_barrels: string[];
  master_brewer_unlocked: boolean;
  master_brewer_enabled: boolean;
  master_brewer_target_tier: number;
  master_brewer_cost: number;
  powered_slots_cap: number;
  total_uncorked: number;
  legendary_uncorked: number;
}

export interface DishDef {
  id: string;
  name: string;
  cuisine: string;
  cook_secs: number;
  buff_duration_secs: number;
  speed_bonus: number;
  silver_bonus: number;
  raw_craft_cost: number;
}

export interface ComboSetDef {
  id: string;
  name: string;
  dish_a: string;
  dish_b: string;
  needs_tea: boolean;
  bonus_mult: number;
  desc: string;
}

export interface ActiveBuffViewDto {
  slot: number;
  dish_id: string;
  dish_name: string;
  remaining_secs: number;
}

export interface DishStockDto {
  dish_id: string;
  name: string;
  quantity: number;
}

export interface KitchenPanelDto {
  selected_recipe_id: string;
  cook_progress_pct: number;
  loop_cook: boolean;
  dishes: DishDef[];
  combo_sets: ComboSetDef[];
  discovered_count: number;
  active_buffs: ActiveBuffViewDto[];
  active_combo_name?: string | null;
  active_combo_mult: number;
  combined_speed_mult: number;
  combined_silver_mult: number;
  cooked_stock: DishStockDto[];
  master_chef_unlocked: boolean;
  master_chef_enabled: boolean;
  master_chef_cost: number;
  total_cooked: number;
}

export interface NaturalDyeDef {
  id: string;
  name: string;
  silver_cost: number;
  textile_bonus_pct: number;
}

export interface CraftRecipeDef {
  id: string;
  name: string;
  line: string;
  craft_secs: number;
  base_silver_price: number;
  raw_craft_cost: number;
}

export interface CraftQueueViewDto {
  line_id: string;
  line_name: string;
  recipe_id: string;
  recipe_name: string;
  progress_pct: number;
  loop_enabled: boolean;
  powered: boolean;
}

export interface CraftStockViewDto {
  item_id: string;
  name: string;
  normal_qty: number;
  engraved_qty: number;
  unit_silver_price: number;
}

export interface CraftsPanelDto {
  queues: CraftQueueViewDto[];
  recipes: CraftRecipeDef[];
  dyes: NaturalDyeDef[];
  unlocked_dyes: string[];
  dye_bonus_pct: number;
  stock: CraftStockViewDto[];
  master_embroiderer_unlocked: boolean;
  master_embroiderer_enabled: boolean;
  master_embroiderer_cost: number;
  total_crafted: number;
  total_engraved: number;
  engrave_charges: number;
}

export interface GreenhouseCropDef {
  id: string;
  name: string;
  zone: string;
  grow_secs: number;
  base_silver_price: number;
}

export interface HoneyProductDef {
  id: string;
  name: string;
  base_silver_price: number;
}

export interface FragranceDef {
  id: string;
  name: string;
  distill_secs: number;
  base_silver_price: number;
  raw_craft_cost: number;
}

export interface ManorAuraDef {
  id: string;
  name: string;
  desc: string;
}

export interface LogisticsDef {
  id: string;
  name: string;
  silver_cost: number;
  speed_bonus_pct: number;
}

export interface GreenhouseZoneViewDto {
  zone_id: string;
  zone_name: string;
  unlocked: boolean;
  unlock_cost: number;
  unlock_rep: number;
  crop_id: string;
  crop_name: string;
  progress_pct: number;
  powered: boolean;
}

export interface GreenhouseStockItemDto {
  id: string;
  category: string;
  name: string;
  quantity: number;
  unit_silver_price: number;
}

export interface GreenhousePanelDto {
  zones: GreenhouseZoneViewDto[];
  crops: GreenhouseCropDef[];
  honey_products: HoneyProductDef[];
  fragrances: FragranceDef[];
  auras: ManorAuraDef[];
  active_auras: string[];
  max_active_auras: number;
  distill_recipe_id: string;
  distill_progress_pct: number;
  distill_loop: boolean;
  cold_storage_tier: number;
  cold_storage_name: string;
  cold_storage_mult_pct: number;
  next_cold_storage_cost?: number | null;
  next_cold_storage_name?: string | null;
  logistics: LogisticsDef[];
  unlocked_logistics: string[];
  logistics_speed_pct: number;
  total_stock_count: number;
  stock_items: GreenhouseStockItemDto[];
  coffee_bean_count: number;
  master_florist_unlocked: boolean;
  master_florist_enabled: boolean;
  master_florist_cost: number;
  total_greenhouse_harvests: number;
  total_fragrances_distilled: number;
  continuous_fuel_secs: number;
}

export interface ActiveOrderDto {
  order_id: string;
  title: string;
  is_urgent: boolean;
  req_qty: number;
  silver_reward: number;
  rep_reward: number;
  remaining_secs: number;
}

export interface ActiveNobleOrderDto {
  order_id: string;
  title: string;
  vip_id: string;
  tier_label: string;
  silver_reward: number;
  rep_reward: number;
}

export interface VipStatusDto {
  id: string;
  name: string;
  role: string;
  affinity: number;
  bonus_pct: number;
}

export interface CommercePanelDto {
  active_orders: ActiveOrderDto[];
  active_noble_orders: ActiveNobleOrderDto[];
  vips: VipStatusDto[];
  vip_maxed_count: number;
  salon_ready: boolean;
  salon_theme_name: string;
  salon_countdown_secs: number;
  fame_buff_secs: number;
  salons_completed: number;
  last_salon_result?: string | null;
  auction_ready: boolean;
  auction_theme_name: string;
  auction_countdown_secs: number;
  auctions_completed: number;
  last_auction_log: string[];
  master_accountant_unlocked: boolean;
  master_accountant_enabled: boolean;
  master_accountant_cost: number;
  total_orders_completed: number;
  total_noble_orders_completed: number;
}

export interface RoomDef {
  id: string;
  name: string;
  silver_cost: number;
}

export interface StyleSetDef {
  id: string;
  name: string;
  bonus_desc: string;
}

export interface FurnitureDef {
  id: string;
  name: string;
  room_id: string;
  style_id: string;
  silver_cost: number;
  comfort_points: number;
}

export interface MasterRankViewDto {
  master_id: string;
  name: string;
  rank: number;
  rank_label: string;
  next_promote_cost?: number | null;
}

export interface AutomationRuleDef {
  id: string;
  master_id: string;
  master_name: string;
  label: string;
}

export interface PartnerSynergyDef {
  id: string;
  name: string;
  master_a: string;
  master_b: string;
  desc: string;
}

export interface ManorPanelDto {
  rooms: RoomDef[];
  unlocked_rooms: string[];
  style_sets: StyleSetDef[];
  active_style_sets: string[];
  furniture: FurnitureDef[];
  owned_furniture: string[];
  comfort_total: number;
  worker_bonus_pct: number;
  flux_bonus_pct: number;
  masters: MasterRankViewDto[];
  rules: AutomationRuleDef[];
  enabled_rules: string[];
  partner_synergies: PartnerSynergyDef[];
  active_synergies: string[];
}

export interface Era2TechViewDto {
  id: string;
  name: string;
  branch: string;
  branch_label: string;
  silver_cost: number;
  speed_bonus_pct: number;
  unlocked: boolean;
}

export interface Era2InspirationDef {
  id: string;
  name: string;
  condition_desc: string;
  bonus_desc: string;
  bonus_pct: number;
}

export interface Era2MilestoneViewDto {
  id: string;
  title: string;
  progress: number;
  target: number;
  reward_silver: number;
  reward_rep: number;
  claimed: boolean;
  claimable: boolean;
}

export interface Era2TechPanelDto {
  techs: Era2TechViewDto[];
  unlocked_tech_count: number;
  total_tech_count: number;
  inspirations: Era2InspirationDef[];
  unlocked_inspirations: string[];
  milestones: Era2MilestoneViewDto[];
  claimed_milestone_count: number;
  total_milestone_count: number;
  tech_speed_mult_pct: number;
}

export interface Era2ClueDef {
  id: string;
  name: string;
  count: number;
}

export interface Era2TrialDef {
  id: string;
  name: string;
  desc: string;
  reward_desc: string;
  completed: boolean;
  can_complete: boolean;
}

export interface ExpoRequirementDto {
  label: string;
  current: number;
  target: number;
  met: boolean;
}

export interface Era2CompendiumCategoryDto {
  id: string;
  name: string;
  discovered: number;
  total: number;
}

export interface Era2CompendiumPanelDto {
  discovered_total: number;
  hinted_total: number;
  total_entries: number;
  bonus_pct: number;
  categories: Era2CompendiumCategoryDto[];
  clues: Era2ClueDef[];
  trials: Era2TrialDef[];
  expo_completed: boolean;
  can_complete_expo: boolean;
  expo_silver_cost: number;
  era3_ready: boolean;
  requirements: ExpoRequirementDto[];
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
  tended: boolean;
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
  tended_plots_count: number;
  tend_capacity: number;
  auto_harvest_secs_per_plot: number;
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
  prereq_id?: string | null;
  prereq_name?: string | null;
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
  total_milestones_count?: number;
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
  | { cmd: "harvest_plot"; plot_id: number }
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
  | { cmd: "set_boss_hidden"; hidden: boolean }
  | { cmd: "enter_era2" }
  | { cmd: "allocate_era2_workforce"; node_id: string; delta: number }
  | { cmd: "fill_era2_workforce"; node_id: string }
  | { cmd: "reclaim_era2_idle_workforce" }
  | { cmd: "upgrade_era2_dorm" }
  | { cmd: "set_trusteeship_ratios"; feed_pct: number; cellar_pct: number; market_pct: number }
  | { cmd: "set_trusteeship_safety_floor"; floor: number }
  | { cmd: "build_or_upgrade_barn"; barn_id: number | null; target_tier: number }
  | { cmd: "assign_barn_species"; barn_id: number; species_id: string }
  | { cmd: "assign_barn_feed"; barn_id: number; feed_id: string }
  | { cmd: "harvest_barn"; barn_id: number }
  | { cmd: "harvest_all_barns" }
  | { cmd: "sell_era2_good"; good_id: string; amount: number }
  | { cmd: "sell_all_era2_goods" }
  | { cmd: "start_animal_breeding"; species_id: string; use_catalyst: boolean }
  | { cmd: "claim_animal_breeding" }
  | { cmd: "unlock_master_aniu" }
  | { cmd: "toggle_master_aniu" }
  | { cmd: "era2_focus_overdrive" }
  | { cmd: "era2_focus_cellar_warp" }
  | { cmd: "era2_focus_shiny_catalyst" }
  | { cmd: "era2_focus_craft_engrave" }
  | { cmd: "set_workshop_recipe"; workshop_id: string; queue_idx: number; recipe_id: string }
  | { cmd: "upgrade_workshop_queues"; workshop_id: string }
  | { cmd: "toggle_workshop_loop"; workshop_id: string; queue_idx: number }
  | { cmd: "load_cellar_slot"; slot_id: number; recipe_id: string; barrel_id: string | null; target_tier: number | null }
  | { cmd: "uncork_cellar_slot"; slot_id: number }
  | { cmd: "uncork_all_ready_cellar" }
  | { cmd: "expand_cellar_slots" }
  | { cmd: "unlock_barrel_type"; barrel_id: string }
  | { cmd: "unlock_master_brewer" }
  | { cmd: "toggle_master_brewer" }
  | { cmd: "set_master_brewer_target_tier"; target_tier: number }
  | { cmd: "select_kitchen_dish"; dish_id: string }
  | { cmd: "toggle_kitchen_loop" }
  | { cmd: "eat_kitchen_dish"; slot: number; dish_id: string }
  | { cmd: "unlock_master_chef" }
  | { cmd: "toggle_master_chef" }
  | { cmd: "set_craft_recipe"; line: string; recipe_id: string }
  | { cmd: "toggle_craft_loop"; line: string }
  | { cmd: "unlock_natural_dye"; dye_id: string }
  | { cmd: "engrave_craft_good"; item_id: string }
  | { cmd: "sell_craft_good"; item_id: string; amount: number }
  | { cmd: "sell_all_craft_goods" }
  | { cmd: "unlock_master_embroiderer" }
  | { cmd: "toggle_master_embroiderer" }
  | { cmd: "unlock_greenhouse_zone"; zone_id: string }
  | { cmd: "select_greenhouse_crop"; zone_id: string; crop_id: string }
  | { cmd: "select_fragrance_recipe"; recipe_id: string }
  | { cmd: "toggle_fragrance_loop" }
  | { cmd: "toggle_manor_aura"; aura_id: string }
  | { cmd: "upgrade_cold_storage" }
  | { cmd: "build_logistics_facility"; facility_id: string }
  | { cmd: "sell_all_greenhouse_goods" }
  | { cmd: "drink_greenhouse_coffee" }
  | { cmd: "unlock_master_florist" }
  | { cmd: "toggle_master_florist" }
  | { cmd: "complete_era2_order"; order_id: string }
  | { cmd: "complete_noble_order"; order_id: string }
  | { cmd: "start_tasting_salon" }
  | { cmd: "start_private_auction" }
  | { cmd: "unlock_master_accountant" }
  | { cmd: "toggle_master_accountant" }
  | { cmd: "unlock_manor_room"; room_id: string }
  | { cmd: "buy_furniture"; furniture_id: string }
  | { cmd: "promote_master"; master_id: string }
  | { cmd: "toggle_master_rule"; rule_id: string }
  | { cmd: "unlock_era2_tech"; tech_id: string }
  | { cmd: "claim_era2_milestone"; milestone_id: string }
  | { cmd: "claim_all_era2_milestones" }
  | { cmd: "use_era2_clue"; clue_id: string }
  | { cmd: "complete_era2_trial"; trial_id: string }
  | { cmd: "complete_manor_expo" }
  | { cmd: "set_era2_warehouse_auto_lock"; enabled: boolean }
  | { cmd: "sell_all_era2_overflow" }
  | { cmd: "dismiss_offline_digest" }
  | { cmd: "seal_heirloom"; slot_id: string; custom_name: string }
  | { cmd: "rename_companion_lineage"; companion_id: string; family_name: string };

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

export async function fetchEra2OverviewPanel(): Promise<Era2OverviewPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era2OverviewPanelDto>("get_era2_overview_panel");
  return httpJson<Era2OverviewPanelDto>("/api/panel/era2_overview");
}

export async function fetchEra2TrusteeshipPanel(): Promise<TrusteeshipPanelDto | null> {
  if (isTauriRuntime()) return invoke<TrusteeshipPanelDto>("get_era2_trusteeship_panel");
  return httpJson<TrusteeshipPanelDto>("/api/panel/era2_trusteeship");
}

export async function fetchEra2LivestockPanel(): Promise<LivestockPanelDto | null> {
  if (isTauriRuntime()) return invoke<LivestockPanelDto>("get_era2_livestock_panel");
  return httpJson<LivestockPanelDto>("/api/panel/era2_livestock");
}

export async function fetchEra2WorkshopsPanel(): Promise<WorkshopsPanelDto | null> {
  if (isTauriRuntime()) return invoke<WorkshopsPanelDto>("get_era2_workshops_panel");
  return httpJson<WorkshopsPanelDto>("/api/panel/era2_workshops");
}

export async function fetchEra2CellarPanel(): Promise<CellarPanelDto | null> {
  if (isTauriRuntime()) return invoke<CellarPanelDto>("get_era2_cellar_panel");
  return httpJson<CellarPanelDto>("/api/panel/era2_cellar");
}

export async function fetchEra2KitchenPanel(): Promise<KitchenPanelDto | null> {
  if (isTauriRuntime()) return invoke<KitchenPanelDto>("get_era2_kitchen_panel");
  return httpJson<KitchenPanelDto>("/api/panel/era2_kitchen");
}

export async function fetchEra2CraftsPanel(): Promise<CraftsPanelDto | null> {
  if (isTauriRuntime()) return invoke<CraftsPanelDto>("get_era2_crafts_panel");
  return httpJson<CraftsPanelDto>("/api/panel/era2_crafts");
}

export async function fetchEra2GreenhousePanel(): Promise<GreenhousePanelDto | null> {
  if (isTauriRuntime()) return invoke<GreenhousePanelDto>("get_era2_greenhouse_panel");
  return httpJson<GreenhousePanelDto>("/api/panel/era2_greenhouse");
}

export async function fetchEra2WarehousePanel(): Promise<Era2WarehousePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era2WarehousePanelDto>("get_era2_warehouse_panel");
  return httpJson<Era2WarehousePanelDto>("/api/panel/era2_warehouse");
}

export async function fetchEra2CommercePanel(): Promise<CommercePanelDto | null> {
  if (isTauriRuntime()) return invoke<CommercePanelDto>("get_era2_commerce_panel");
  return httpJson<CommercePanelDto>("/api/panel/era2_commerce");
}

export async function fetchEra2ManorPanel(): Promise<ManorPanelDto | null> {
  if (isTauriRuntime()) return invoke<ManorPanelDto>("get_era2_manor_panel");
  return httpJson<ManorPanelDto>("/api/panel/era2_manor");
}

export async function fetchEra2TechPanel(): Promise<Era2TechPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era2TechPanelDto>("get_era2_tech_panel");
  return httpJson<Era2TechPanelDto>("/api/panel/era2_tech");
}

export async function fetchEra2CompendiumPanel(): Promise<Era2CompendiumPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era2CompendiumPanelDto>("get_era2_compendium_panel");
  return httpJson<Era2CompendiumPanelDto>("/api/panel/era2_compendium");
}

export interface Era3ElderDto {
  id: string;
  name: string;
  tab_id: string;
  synergy_group: string;
  effect_key: string;
  base_bonus: number;
  unlocked: boolean;
  stationed: boolean;
  rank: number;
  max_rank: number;
  promote_cost?: number | null;
  workforce_cost: number;
}

export interface Era3TraitSummaryDto {
  id: string;
  name: string;
  rarity: string;
  count: number;
  bonus_value: number;
}

export interface Era3SecondaryGates {
  merchant_tier: number;
  max_merchants_unlocked: number;
  dam_flywheel_unlocked: boolean;
  archaeology_relic_room_unlocked: boolean;
  festivals_unlocked: boolean;
  town_charter_ready: boolean;
}

export interface Era3OverviewPanelDto {
  unlocked: boolean;
  town_coins_display: string;
  town_coins_raw: number;
  era3_earned_display: string;
  era3_rate_display: string;
  science_points: number;
  collective_flow_energy: number;
  collective_flow_energy_max: number;
  village_overdrive_secs: number;
  militia_inspire_secs: number;
  guaranteed_gold_forge_charges: number;
  active_preset: string;
  active_synergy_count: number;
  elder_mult: number;
  trait_mult: number;
  compendium_mult: number;
  total_trait_holders: number;
  trait_summary: Era3TraitSummaryDto[];
  workforce: WorkforceOverviewDto;
  elders: Era3ElderDto[];
  unlocked_tabs: string[];
  next_unlock_hint?: string | null;
  secondary_gates: Era3SecondaryGates;
}

export interface Era3MapViewDto {
  id: string;
  name: string;
  unlocked: boolean;
  unlock_gate: string;
  open_cost_town_coins: number;
  explore_pct: number;
  milestones_reached: number;
  cycle_secs: number;
  progress_pct: number;
  total_cycles: number;
  pending_count: number;
  route_protected: boolean;
}

export interface Era3WildernessPanelDto {
  maps: Era3MapViewDto[];
  total_cycles: number;
  total_pending_goods: number;
}

export interface Era3HeavyWorkshopDto {
  id: string;
  name: string;
  unlocked_queues: number;
  next_queue_cost?: number | null;
  total_batches: number;
  queues: { recipe_id?: string | null; progress_secs: number; looping: boolean }[];
}

export interface Era3RecipeViewDto {
  id: string;
  workshop_id: string;
  name: string;
  cycle_secs: number;
  base_value: number;
  equip_tier: number;
  feeds_era2_cellar: boolean;
}

export interface Era3MetallurgyPanelDto {
  workshops: Era3HeavyWorkshopDto[];
  recipes: Era3RecipeViewDto[];
  highest_equip_tier: number;
  gold_gear_count: number;
  smithy_gear_crafted: number;
  total_batches: number;
  ceramic_jars_fed_to_era2: number;
  pending_goods_count: number;
}

export interface Era3ShipViewDto {
  id: string;
  name: string;
  cost_town_coins: number;
  crew_needed: number;
  morale_bonus: number;
  owned: boolean;
}

export interface Era3RouteViewDto {
  id: string;
  name: string;
  map_id: string;
  required_ship_id: string;
  crew_needed: number;
  active: boolean;
}

export interface Era3ShippingPanelDto {
  owned_ships: string[];
  active_routes: string[];
  active_route_map_ids: string[];
  pleasure_boat_morale_bonus: number;
  total_catches: number;
  antiques_salvaged: number;
  pending_fish_count: number;
  ships: Era3ShipViewDto[];
  routes: Era3RouteViewDto[];
}

export interface Era3WarehouseItemDto {
  item_id: string;
  name: string;
  category: string;
  quantity: number;
  unit_price: number;
  saturation_pct: number;
  locked_reserve: boolean;
}

export interface Era3MerchantViewDto {
  id: string;
  name: string;
  unlock_tier: number;
}

export interface Era3MysteryBoxViewDto {
  id: string;
  name: string;
  cost_town_coins: number;
  unlock_tier: number;
  clue_id: string;
}

export interface Era3MarketPanelDto {
  warehouse_auto_lock: boolean;
  total_items: number;
  overflow_sell_town_coins: number;
  items: Era3WarehouseItemDto[];
  active_merchant_ids: string[];
  active_merchants: Era3MerchantViewDto[];
  mystery_boxes: Era3MysteryBoxViewDto[];
  market_remaining_secs: number;
  boxes_opened: number;
  auto_buy_threshold_pct: number;
}

export interface Era3HydroFacilityDto {
  id: string;
  name: string;
  count: number;
  priority: number;
  load_pct: number;
  kw_output: number;
  kw_demand: number;
  next_cost_town_coins: number;
  is_dam: boolean;
  is_flywheel: boolean;
}

export interface Era3HydroPanelDto {
  current_season: string;
  effective_output_kw: number;
  total_demand_kw: number;
  flywheel_stored_kwh: number;
  flywheel_max_kwh: number;
  drought_trial_cleared: boolean;
  water_spirit_set_active: boolean;
  facilities: Era3HydroFacilityDto[];
}

export interface Era3TavernEventViewDto {
  id: string;
  name: string;
  duration_secs: number;
  morale_bonus: number;
  era2_vintage_cost: number;
  cost_town_coins: number;
}

export interface Era3TonicViewDto {
  id: string;
  name: string;
  duration_secs: number;
  effect_type: string;
  cost_town_coins: number;
}

export interface Era3CivicPanelDto {
  diet_score: number;
  hygiene_score: number;
  entertainment_score: number;
  morale_pct: number;
  peak_morale_pct: number;
  morale_output_multiplier: number;
  active_event?: { event_id: string; name: string; remaining_secs: number; morale_bonus: number } | null;
  era2_vintages_consumed: number;
  wanderers_attracted: number;
  selected_tonic_id?: string | null;
  total_tonics_brewed: number;
  cold_immune_secs: number;
  injury_immune_secs: number;
  epidemic_immune_secs: number;
  battle_heal_charges: number;
  tavern_events: Era3TavernEventViewDto[];
  tonics: Era3TonicViewDto[];
}

export interface Era3TopicViewDto {
  id: string;
  name: string;
  duration_secs: number;
  science_reward: number;
  completed: boolean;
  active: boolean;
}

export interface Era3RelicViewDto {
  id: string;
  name: string;
  fragments_needed: number;
  repair_secs: number;
  repaired: boolean;
  repairing: boolean;
}

export interface Era3RelicSetViewDto {
  id: string;
  name: string;
  bonus_key: string;
  set_bonus: number;
  completed: boolean;
  relics: Era3RelicViewDto[];
}

export interface Era3ResearchPanelDto {
  academy_level: number;
  academy_name: string;
  next_academy_name?: string | null;
  next_academy_cost?: number | null;
  next_academy_min_pop?: number | null;
  active_topic_id?: string | null;
  topic_progress_pct: number;
  completed_topics: string[];
  fragments_total: number;
  repairing_relic_id?: string | null;
  repair_progress_pct: number;
  repaired_relics: string[];
  completed_sets: string[];
  topics: Era3TopicViewDto[];
  relic_sets: Era3RelicSetViewDto[];
}

export interface Era3PolicyViewDto {
  id: string;
  name: string;
  positive_key: string;
  positive_val: number;
  negative_key: string;
  negative_val: number;
}

export interface Era3FestivalViewDto {
  id: string;
  name: string;
  season: string;
  duration_secs: number;
  cost_town_coins: number;
  multiplier: number;
}

export interface Era3MilitiaPanelDto {
  auto_battle_enabled: boolean;
  current_stage: number;
  current_stage_name: string;
  current_stage_enemy_power: number;
  battle_progress_pct: number;
  max_stage_cleared: number;
  squad_hp_pct: number;
  squad_power: number;
  recovering_in_clinic: boolean;
  pending_loot_coins: number;
  pending_loot_fragments: number;
  total_kills: number;
  town_medal_owned: boolean;
  defense_level: number;
  defense_name: string;
  next_defense_cost?: number | null;
  raids_repelled: number;
  active_policies: string[];
  policy_presets: string[];
  active_festival?: { festival_id: string; name: string; remaining_secs: number; multiplier: number } | null;
  festivals_held: number;
  policies: Era3PolicyViewDto[];
  festivals: Era3FestivalViewDto[];
}

export interface Era3GovernanceRuleViewDto {
  id: string;
  group: string;
  name: string;
  enabled: boolean;
}

export interface Era3GovernancePanelDto {
  master_enabled: boolean;
  enabled_rules: string[];
  total_rules_count: number;
  total_auto_actions: number;
  stable_run_secs: number;
  rules: Era3GovernanceRuleViewDto[];
}

export interface Era3TechViewDto {
  id: string;
  branch: string;
  name: string;
  science_cost: number;
  town_coins_cost: number;
  unlocked: boolean;
}

export interface Era3ClueViewDto {
  id: string;
  name: string;
  count: number;
}

export interface Era3CompendiumCatDto {
  category: string;
  label: string;
  discovered: number;
  hinted: number;
  total: number;
  multiplier: number;
}

export interface Era3TrialViewDto {
  id: string;
  name: string;
  reward_title: string;
  requirement_text: string;
  ready: boolean;
  completed: boolean;
}

export interface Era3CharterCheckDto {
  label: string;
  current_text: string;
  target_text: string;
  met: boolean;
}

export interface Era3ProgressionPanelDto {
  unlocked_techs_count: number;
  total_techs_count: number;
  unlocked_inspirations_count: number;
  total_inspirations_count: number;
  claimed_milestones_count: number;
  total_milestones_count: number;
  hinted_compendium_count: number;
  discovered_compendium_count: number;
  total_compendium_count: number;
  completed_trials: string[];
  town_charter_completed: boolean;
  armillary_relic_owned: boolean;
  era4_gate_lit: boolean;
  tech_output_multiplier: number;
  techs: Era3TechViewDto[];
  clues: Era3ClueViewDto[];
  compendium_categories: Era3CompendiumCatDto[];
  trials: Era3TrialViewDto[];
  town_charter_checks: Era3CharterCheckDto[];
}

export async function fetchEra3OverviewPanel(): Promise<Era3OverviewPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3OverviewPanelDto>("get_era3_overview_panel");
  return httpJson<Era3OverviewPanelDto>("/api/panel/era3_overview");
}
export async function fetchEra3WildernessPanel(): Promise<Era3WildernessPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3WildernessPanelDto>("get_era3_wilderness_panel");
  return httpJson<Era3WildernessPanelDto>("/api/panel/era3_wilderness");
}
export async function fetchEra3MetallurgyPanel(): Promise<Era3MetallurgyPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3MetallurgyPanelDto>("get_era3_metallurgy_panel");
  return httpJson<Era3MetallurgyPanelDto>("/api/panel/era3_metallurgy");
}
export async function fetchEra3ShippingPanel(): Promise<Era3ShippingPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3ShippingPanelDto>("get_era3_shipping_panel");
  return httpJson<Era3ShippingPanelDto>("/api/panel/era3_shipping");
}
export async function fetchEra3MarketPanel(): Promise<Era3MarketPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3MarketPanelDto>("get_era3_market_panel");
  return httpJson<Era3MarketPanelDto>("/api/panel/era3_market");
}
export async function fetchEra3HydroPanel(): Promise<Era3HydroPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3HydroPanelDto>("get_era3_hydro_panel");
  return httpJson<Era3HydroPanelDto>("/api/panel/era3_hydro");
}
export async function fetchEra3CivicPanel(): Promise<Era3CivicPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3CivicPanelDto>("get_era3_civic_panel");
  return httpJson<Era3CivicPanelDto>("/api/panel/era3_civic");
}
export async function fetchEra3ResearchPanel(): Promise<Era3ResearchPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3ResearchPanelDto>("get_era3_research_panel");
  return httpJson<Era3ResearchPanelDto>("/api/panel/era3_research");
}
export async function fetchEra3MilitiaPanel(): Promise<Era3MilitiaPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3MilitiaPanelDto>("get_era3_militia_panel");
  return httpJson<Era3MilitiaPanelDto>("/api/panel/era3_militia");
}
export async function fetchEra3GovernancePanel(): Promise<Era3GovernancePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3GovernancePanelDto>("get_era3_governance_panel");
  return httpJson<Era3GovernancePanelDto>("/api/panel/era3_governance");
}
export interface HeirloomSlotViewDto {
  slot_id: string;
  era: number;
  title: string;
  default_name: string;
  condition_desc: string;
  status: "locked" | "ready" | "sealed";
  custom_name?: string | null;
  sealed_at_ts?: number | null;
  metadata_summary?: string | null;
  resonance_tags: string[];
}

export interface HeirloomResonanceViewDto {
  id: string;
  name: string;
  inscription: string;
  effect_desc: string;
  required_slot_ids: string[];
  active: boolean;
}

export interface CompanionLineageDto {
  companion_id: string;
  family_name: string;
  generation: number;
}

export interface ChronicleEntryDto {
  ts_ms: number;
  era: number;
  tag: string;
  text: string;
}

export interface HeirloomChroniclePanelDto {
  slots: HeirloomSlotViewDto[];
  resonances: HeirloomResonanceViewDto[];
  active_resonance_count: number;
  warm_bonus_pct: number;
  manor_comfort_bonus: number;
  ready_to_seal_count: number;
  lineages: CompanionLineageDto[];
  chronicles: ChronicleEntryDto[];
}

export async function fetchEra3ProgressionPanel(): Promise<Era3ProgressionPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era3ProgressionPanelDto>("get_era3_progression_panel");
  return httpJson<Era3ProgressionPanelDto>("/api/panel/era3_progression");
}

export async function fetchHeirloomChroniclePanel(): Promise<HeirloomChroniclePanelDto | null> {
  if (isTauriRuntime()) return invoke<HeirloomChroniclePanelDto>("get_heirloom_chronicle_panel");
  return httpJson<HeirloomChroniclePanelDto>("/api/panel/heirloom_chronicle");
}

export interface Era4SecondaryGatesDto {
  grid_9x9_ready: boolean;
  grid_10x10_ready: boolean;
  high_pressure_ready: boolean;
  extreme_pressure_ready: boolean;
  all_8_cities_ready: boolean;
  bank_48h_leverage_ready: boolean;
  council_6_slots_ready: boolean;
  morale_300_ready: boolean;
  founding_expo_ready: boolean;
}

export interface Era4OverviewPanelDto {
  unlocked: boolean;
  guild_gold_display: string;
  guild_gold_raw: number;
  era4_earned_display: string;
  era4_rate_display: string;
  culture_points: number;
  total_culture_earned: number;
  legacy_points: number;
  overclock_energy: number;
  overclock_energy_max: number;
  steam_overclock_secs: number;
  expedition_volley_secs: number;
  active_preset: string;
  grid_size: number;
  grid_buildings_built: number;
  grid_net_pollution: number;
  workforce: WorkforceOverviewDto;
  unlocked_tabs: string[];
  next_unlock_hint?: string | null;
  secondary_gates: Era4SecondaryGatesDto;
}

export interface CityTileEvalDto {
  x: number;
  y: number;
  building_id: string;
  name: string;
  zone: string;
  level: number;
  land_value_mult: number;
  output_mult: number;
  pollution_delta: number;
  morale_penalty_pct: number;
  active_rules: string[];
  park_isolated: boolean;
}

export interface CityBuildingOptionDto {
  id: string;
  name: string;
  zone: string;
  grid_tier: number;
  cost_guild_gold: number;
  population_bonus: number;
  land_value_base: number;
  pollution: number;
  tax_per_sec: number;
  culture_per_sec: number;
  is_park: boolean;
  unlocked_at_current_size: boolean;
}

export interface CityGridPanelDto {
  size: number;
  max_tiles: number;
  built_count: number;
  next_expand_size?: number | null;
  next_expand_cost?: number | null;
  next_expand_hint?: string | null;
  full_refund_unlocked: boolean;
  evaluation: {
    built_count: number;
    population_capacity: number;
    total_tax_per_sec: number;
    total_culture_per_sec: number;
    net_pollution: number;
    morale_penalty_pct: number;
    peak_single_tile_land_mult: number;
    distinct_building_types_built: number;
    has_waterworks: boolean;
    has_police_station: boolean;
  };
  tiles: CityTileEvalDto[];
  available_buildings: CityBuildingOptionDto[];
  saved_preset_names: string[];
}

export interface Era4SteamPanelDto {
  coal_stock: number;
  boiler_tier_id: string;
  steam_bar_supply: number;
  steam_bar_demand: number;
  steam_ratio: number;
  auto_relief_valve: boolean;
  cooling_tower: boolean;
  extreme_overclock_unlocked: boolean;
  overpressure_cooldown_secs: number;
  era1_farm_feedback_mult: number;
  installed_count: number;
  total_batches_completed: number;
  boiler_tiers: Array<{
    id: string;
    name: string;
    pressure_pct: number;
    speed_mult: number;
    coal_mult: number;
    overpressure_risk: number;
    unlocked: boolean;
    active: boolean;
  }>;
  factories: Array<{
    id: string;
    name: string;
    steam_bar_demand: number;
    coal_per_batch: number;
    cycle_secs: number;
    base_value: number;
    build_cost_guild_gold: number;
    next_queue_cost?: number | null;
    feeds_era1_farm_mult: number;
    built: boolean;
    queues: number;
    max_queues: number;
    pending_output: number;
    total_batches: number;
    avg_progress_pct: number;
  }>;
}

export interface Era4TradePanelDto {
  auto_lock_orders: boolean;
  quote_refresh_remaining_secs: number;
  quote_epoch: number;
  active_city_routes: number;
  total_arbitrage_trips: number;
  pending_caravan_gold: number;
  overflow_sell_preview_gold: number;
  warehouse_items: Array<{
    item_id: string;
    name: string;
    category: string;
    quantity: number;
    unit_value: number;
    saturation_pct: number;
    sluggish: boolean;
    locked_qty: number;
    sellable_qty: number;
  }>;
  cities: Array<{
    id: string;
    name: string;
    exports: string[];
    imports: string[];
    base_travel_secs: number;
    unlock_order: number;
    unlock_cost: number;
    unlocked: boolean;
    affinity: number;
    price_index_pct: number;
  }>;
  caravans: Array<{
    id: string;
    name: string;
    tier: number;
    capacity: number;
    speed_mult: number;
    cost_guild_gold: number;
    crew_needed: number;
    owned: boolean;
    active: boolean;
    insured: boolean;
    origin_city_id: string;
    target_city_id: string;
    progress_pct: number;
    completed_trips: number;
    pending_gold: number;
  }>;
  city_techs: Array<{
    id: string;
    city_id: string;
    name: string;
    required_affinity: number;
    effect_key: string;
    effect_value: number;
    unlocked: boolean;
  }>;
}

export interface Era4BankPanelDto {
  demand_balance: number;
  demand_accrued_interest: number;
  term_settlements_count: number;
  total_interest_earned: number;
  unlocked_48h_and_leverage: boolean;
  max_loan_limit: number;
  active_loan?: { principal: number; remaining: number; interest_rate: number } | null;
  term_deposits: Array<{
    id: number;
    tier_id: string;
    tier_name: string;
    principal: number;
    accrued_interest: number;
    progress_pct: number;
    remaining_secs: number;
    rate_mult: number;
    matured: boolean;
  }>;
  bonds: Array<{
    city_id: string;
    city_name: string;
    unit_cost: number;
    units: number;
    total_invested: number;
    pending_dividend: number;
  }>;
}

export interface Era4PrestigePanelDto {
  reincarnation_count: number;
  current_legacy_points: number;
  total_legacy_points_earned: number;
  preview_legacy_points: number;
  can_reincarnate: boolean;
  active_terrain_id?: string | null;
  completed_badges_count: number;
  all_terrains_mastered: boolean;
  unlocked_blueprints_count: number;
  blueprints: Array<{
    id: string;
    school: string;
    tier: number;
    name: string;
    cost_legacy_points: number;
    effect_key: string;
    effect_value: number;
    unlocked: boolean;
    can_unlock: boolean;
  }>;
  terrains: Array<{
    id: string;
    name: string;
    bonus_summary: string;
    effect_key: string;
    effect_value: number;
    active: boolean;
    badge_earned: boolean;
  }>;
}

export interface Era4ScriptingPanelDto {
  master_enabled: boolean;
  unlocked_slots: number;
  max_slots: number;
  next_slot_cost?: number | null;
  total_triggers: number;
  last_alert_message?: string | null;
  exported_code: string;
  slots: Array<{
    slot_idx: number;
    name: string;
    enabled: boolean;
    cond_a_id: string;
    cond_a_threshold: number;
    logic_op?: string | null;
    cond_b_id?: string | null;
    cond_b_threshold: number;
    action_id: string;
    cooldown_remaining_secs: number;
    trigger_count: number;
  }>;
  conditions: Array<{ id: string; name: string; category: string; value_unit: string }>;
  actions: Array<{ id: string; name: string; category: string; cooldown_secs: number }>;
}

export interface Era4GuildsPanelDto {
  total_orders_completed: number;
  total_master_crafts: number;
  refresh_remaining_secs: number;
  average_guild_level: number;
  guilds: Array<{
    id: string;
    name: string;
    domain: string;
    level: number;
    rep: number;
    next_level_rep?: number | null;
    completed_orders: number;
  }>;
  active_orders: Array<{
    order_id: string;
    guild_id: string;
    title: string;
    item_id: string;
    required_qty: number;
    reward_guild_gold: number;
    reward_rep: number;
    completed: boolean;
  }>;
  master_recipes: Array<{
    id: string;
    guild_id: string;
    name: string;
    required_guild_level: number;
    base_value: number;
    cross_era_tag?: string | null;
    unlocked: boolean;
    unlock_cost: number;
  }>;
}

export interface Era4NotablesPanelDto {
  hired_count: number;
  stationed_count: number;
  active_synergies_count: number;
  output_multiplier: number;
  notables: Array<{
    id: string;
    name: string;
    tab_id: string;
    workforce_cost: number;
    max_level: number;
    synergy_group: string;
    effect_key: string;
    base_bonus: number;
    hire_cost_guild_gold: number;
    hired: boolean;
    stationed: boolean;
    level: number;
    exp: number;
    next_level_exp: number;
    talents_unlocked: number;
    equip_slots: string[];
  }>;
  synergies: Array<{
    id: string;
    name: string;
    required_group: string;
    min_stationed: number;
    bonus_key: string;
    bonus_value: number;
    active: boolean;
  }>;
}

export interface Era4PrintLuxuryPanelDto {
  active_opinion_id: string;
  published_count: number;
  luxury_tier4_supplied: boolean;
  effective_morale_pct: number;
  morale_cap_pct: number;
  total_luxury_crafted: number;
  opinions: Array<{
    id: string;
    name: string;
    effect_key: string;
    effect_value: number;
    active: boolean;
  }>;
  publications: Array<{
    id: string;
    name: string;
    culture_cost: number;
    perm_bonus_key: string;
    perm_bonus_val: number;
    published: boolean;
  }>;
  queues: Array<{
    queue_idx: number;
    recipe_id: string;
    recipe_name: string;
    category: string;
    cycle_secs: number;
    base_value: number;
    progress_pct: number;
    pending_output: number;
    total_crafted: number;
  }>;
}

export interface Era4MilitaryCouncilPanelDto {
  escort_enabled: boolean;
  auto_expedition: boolean;
  target_stage: number;
  max_stage_cleared: number;
  army_power: number;
  target_enemy_power: number;
  pending_loot_gold: number;
  has_jade_seal_fragment: boolean;
  hospital_recoveries: number;
  formation: Array<string | null>;
  net_pollution: number;
  hygiene_pct: number;
  order_pct: number;
  model_eco_port_active: boolean;
  unlocked_council_slots: number;
  active_law_slots: Array<string | null>;
  army_units: Array<{
    id: string;
    name: string;
    row_pref: string;
    base_hp: number;
    base_atk: number;
    crew_needed: number;
    cost_guild_gold: number;
    recruited_count: number;
  }>;
  civic_facilities: Array<{
    id: string;
    name: string;
    cost_guild_gold: number;
    pollution_reduce: number;
    hygiene_gain: number;
    order_gain: number;
    night_offline_bonus: number;
    built: boolean;
  }>;
  factions: Array<{
    id: string;
    name: string;
    bonus_desc: string;
    satisfaction: number;
    bonus_active: boolean;
  }>;
  laws: Array<{
    id: string;
    name: string;
    culture_cost: number;
    bonus_key: string;
    bonus_val: number;
    active: boolean;
  }>;
}

export interface Era4ProgressionPanelDto {
  unlocked_techs_count: number;
  total_techs_count: number;
  unlocked_inspirations_count: number;
  claimed_milestones_count: number;
  total_milestones_count?: number;
  discovered_compendium_count: number;
  hinted_compendium_count: number;
  total_compendium_count: number;
  compendium_mult: number;
  tech_mult: number;
  trial_mult: number;
  founding_expo_completed: boolean;
  founding_expo_ready: boolean;
  founding_checks: Array<{
    label: string;
    current: string;
    target: string;
    met: boolean;
  }>;
  techs: Array<{
    id: string;
    branch: string;
    tier: number;
    name: string;
    science_cost: number;
    culture_cost: number;
    guild_gold_cost: number;
    unlocked: boolean;
  }>;
  milestones: Array<{
    id: string;
    category: string;
    name: string;
    reward_guild_gold: number;
    claimed: boolean;
  }>;
  compendium_categories: Array<{
    category: string;
    total: number;
    hinted: number;
    discovered: number;
  }>;
  trials: Array<{
    id: string;
    name: string;
    reward_title: string;
    completed: boolean;
  }>;
  clue_counts: Record<string, number>;
}

export async function fetchEra4OverviewPanel(): Promise<Era4OverviewPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4OverviewPanelDto>("get_era4_overview_panel");
  return httpJson<Era4OverviewPanelDto>("/api/panel/era4_overview");
}

export async function fetchEra4GridPanel(): Promise<CityGridPanelDto | null> {
  if (isTauriRuntime()) return invoke<CityGridPanelDto>("get_era4_grid_panel");
  return httpJson<CityGridPanelDto>("/api/panel/era4_grid");
}

export async function fetchEra4SteamPanel(): Promise<Era4SteamPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4SteamPanelDto>("get_era4_steam_panel");
  return httpJson<Era4SteamPanelDto>("/api/panel/era4_steam");
}

export async function fetchEra4TradePanel(): Promise<Era4TradePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4TradePanelDto>("get_era4_trade_panel");
  return httpJson<Era4TradePanelDto>("/api/panel/era4_trade");
}

export async function fetchEra4BankPanel(): Promise<Era4BankPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4BankPanelDto>("get_era4_bank_panel");
  return httpJson<Era4BankPanelDto>("/api/panel/era4_bank");
}

export async function fetchEra4PrestigePanel(): Promise<Era4PrestigePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4PrestigePanelDto>("get_era4_prestige_panel");
  return httpJson<Era4PrestigePanelDto>("/api/panel/era4_prestige");
}

export async function fetchEra4ScriptingPanel(): Promise<Era4ScriptingPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4ScriptingPanelDto>("get_era4_scripting_panel");
  return httpJson<Era4ScriptingPanelDto>("/api/panel/era4_scripting");
}

export async function fetchEra4GuildsPanel(): Promise<Era4GuildsPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4GuildsPanelDto>("get_era4_guilds_panel");
  return httpJson<Era4GuildsPanelDto>("/api/panel/era4_guilds");
}

export async function fetchEra4NotablesPanel(): Promise<Era4NotablesPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4NotablesPanelDto>("get_era4_notables_panel");
  return httpJson<Era4NotablesPanelDto>("/api/panel/era4_notables");
}

export async function fetchEra4PrintLuxuryPanel(): Promise<Era4PrintLuxuryPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4PrintLuxuryPanelDto>("get_era4_print_luxury_panel");
  return httpJson<Era4PrintLuxuryPanelDto>("/api/panel/era4_print_luxury");
}

export async function fetchEra4MilitaryCouncilPanel(): Promise<Era4MilitaryCouncilPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4MilitaryCouncilPanelDto>("get_era4_military_council_panel");
  return httpJson<Era4MilitaryCouncilPanelDto>("/api/panel/era4_military_council");
}

export async function fetchEra4ProgressionPanel(): Promise<Era4ProgressionPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era4ProgressionPanelDto>("get_era4_progression_panel");
  return httpJson<Era4ProgressionPanelDto>("/api/panel/era4_progression");
}

// ---------------------------------------------------------------------------
// Era 5 (Iron-Blooded Nations) DTOs & Fetchers
// ---------------------------------------------------------------------------
export interface Era5SecondaryGates {
  high_tier_provinces_ready: boolean;
  futures_5x_ready: boolean;
  peaceful_assimilation_ready: boolean;
  world_wonders_ready: boolean;
  electrification_expo_ready: boolean;
}

export interface Era5OverviewPanelDto {
  unlocked: boolean;
  treasury_pounds_display: string;
  treasury_pounds_raw: number;
  era5_earned_display: string;
  era5_rate_display: string;
  soft_power: number;
  total_soft_power_earned: number;
  executive_energy: number;
  executive_energy_max: number;
  active_preset: string;
  opened_provinces_count: number;
  workforce: WorkforceOverviewDto;
  unlocked_tabs: string[];
  next_unlock_hint?: string | null;
  secondary_gates: Era5SecondaryGates;
}

export interface Era5ProvinceSpecialtyDto {
  id: string;
  name: string;
  kind: string;
  base_price_pounds: number;
  pending_qty: number;
}

export interface Era5ProvinceViewDto {
  id: string;
  name: string;
  climate: string;
  unlocked: boolean;
  tier: number;
  max_tier: number;
  open_cost_pounds: number;
  unlock_gate_desc: string;
  can_open: boolean;
  next_upgrade_cost?: number | null;
  debuff_name: string;
  debuff_active: boolean;
  debuff_penalty_pct: number;
  counter_facility_name: string;
  counter_facility_cost: number;
  counter_facility_built: boolean;
  governor_template_id?: string | null;
  profession_id: string;
  assigned_workforce: number;
  accumulated_pounds: number;
  research_bonus_pct: number;
  specialties: Era5ProvinceSpecialtyDto[];
}

export interface Era5ProvincesPanelDto {
  opened_count: number;
  total_count: number;
  total_pending_pounds: number;
  total_specialties_harvested: number;
  active_research_bonus_pct: number;
  provinces: Era5ProvinceViewDto[];
}

export interface Era5WarehouseItemDto {
  item_id: string;
  name: string;
  category: string;
  quantity: number;
  unit_price_pounds: number;
  saturation_pct: number;
  sluggish: boolean;
  locked_qty: number;
  sellable_qty: number;
}

export interface Era5FuturesContractDto {
  id: string;
  name: string;
  tier: number;
  unlocked: boolean;
  base_price: number;
  current_price: number;
  history: number[];
  max_leverage: number;
  direction_hint?: number | null;
}

export interface Era5FuturesPositionDto {
  id: number;
  contract_id: string;
  contract_name: string;
  is_long: boolean;
  leverage: number;
  margin_pounds: number;
  entry_price: number;
  current_price: number;
  unrealized_pnl: number;
  take_profit_pct?: number | null;
  stop_loss_pct?: number | null;
}

export interface Era5QuantGridRule {
  enabled: boolean;
  contract_id: string;
  buy_below_pct: number;
  sell_above_pct: number;
  margin_per_trade: number;
  leverage: number;
}

export interface Era5FuturesWarehousePanelDto {
  auto_lock_materials: boolean;
  total_warehouse_items: number;
  overflow_sell_pounds: number;
  quote_epoch: number;
  next_quote_in_secs: number;
  insider_lock_secs: number;
  profitable_closes: number;
  total_closes: number;
  liquidations_count: number;
  realized_net_profit: number;
  max_allowed_leverage: number;
  unlocked_contract_tier: number;
  quant_rule: Era5QuantGridRule;
  warehouse_items: Era5WarehouseItemDto[];
  contracts: Era5FuturesContractDto[];
  positions: Era5FuturesPositionDto[];
}

export interface Era5IndustryRecipeDto {
  id: string;
  name: string;
  line: string;
  duration_secs: number;
  cost_pounds: number;
  output_good_id: string;
  output_value_pounds: number;
  tier: number;
  era1_farm_mult?: number | null;
}

export interface Era5IndustryLineDto {
  line_id: string;
  line_name: string;
  queues: number;
  max_queues: number;
  next_queue_cost?: number | null;
  active_recipe_ids: string[];
  progress_pcts: number[];
  total_batches: number;
  recipes: Era5IndustryRecipeDto[];
}

export interface Era5HeavyIndustryPanelDto {
  total_heavy_batches: number;
  ordnance_sets_produced: number;
  synthetic_fertilizer_batches: number;
  era1_farm_feedback_mult: number;
  assigned_workforce: number;
  lines: Era5IndustryLineDto[];
}

export interface Era5RailwayViewDto {
  id: string;
  name: string;
  from_province: string;
  to_province: string;
  cost_pounds: number;
  workforce_req: number;
  throughput_bonus_pct: number;
  built: boolean;
}

export interface Era5TrainViewDto {
  id: string;
  name: string;
  cost_pounds: number;
  bonus_key: string;
  bonus_val: number;
  owned: boolean;
}

export interface Era5GovernorTemplateDto {
  id: string;
  name: string;
  focus_key: string;
  output_bonus_pct: number;
  research_bonus_pct: number;
  disaster_guard_pct: number;
}

export interface Era5RailwaysGovernorsPanelDto {
  built_railways_count: number;
  total_railways_count: number;
  owned_trains_count: number;
  total_trains_count: number;
  zero_loss_network_active: boolean;
  logistics_output_mult: number;
  assigned_workforce: number;
  railways: Era5RailwayViewDto[];
  trains: Era5TrainViewDto[];
  governor_templates: Era5GovernorTemplateDto[];
  province_governors: Record<string, string>;
}

export interface Era5CabinetPolicyPanelDto {
  active_regime_id: string;
  max_policy_slots: number;
  active_policy_count: number;
  hired_notables_count: number;
  active_synergies_count: number;
  global_output_mult: number;
  regimes: { id: string; name: string; desc: string; active: boolean }[];
  policies: {
    id: string;
    name: string;
    category: string;
    soft_power_cost: number;
    bonus_key: string;
    bonus_val: number;
    unlocked: boolean;
    equipped: boolean;
  }[];
  presets: { slot: number; name: string; regime_id: string; policy_ids: string[] }[];
  notables: {
    id: string;
    name: string;
    ministry: string;
    hire_cost_pounds: number;
    bonus_key: string;
    bonus_val: number;
    hired: boolean;
    appointed: boolean;
  }[];
  cabinet_seats: Record<string, string>;
  synergies: {
    id: string;
    name: string;
    required_notables: string[];
    bonus_val: number;
    active: boolean;
  }[];
}

export interface Era5DiplomacyMuseumPanelDto {
  spy_workforce: number;
  spy_cooldown_secs: number;
  completed_spy_missions: number;
  futures_insider_steals: number;
  boss_hp_debuff_active: boolean;
  displayed_wings_count: number;
  total_wings_count: number;
  assimilated_neighbors_count: number;
  neighbors: {
    id: string;
    name: string;
    specialty_future_id: string;
    assimilation_soft_power: number;
    tribute_pounds_per_sec: number;
    affinity: number;
    tariff_pact: boolean;
    student_exchange: boolean;
    assimilated: boolean;
  }[];
  spy_missions: {
    id: string;
    name: string;
    duration_secs: number;
    cost_pounds: number;
    effect_key: string;
    risk_pct: number;
  }[];
  active_spy_missions: {
    mission_id: string;
    target_neighbor_id: string;
    remaining_secs: number;
    total_secs: number;
  }[];
  museum_wings: {
    id: string;
    name: string;
    source_era: string;
    soft_power_per_item: number;
    item_count: number;
    displayed: boolean;
    soft_power_per_sec: number;
  }[];
}

export interface Era5OceanVoyagePanelDto {
  fleet_workforce: number;
  active_fleets_count: number;
  max_fleets: number;
  discovered_islands_count: number;
  total_islands_count: number;
  completed_voyages: number;
  ocean_relics_count: number;
  pending_voyage_pounds: number;
  ships: {
    id: string;
    name: string;
    cost_pounds: number;
    speed: number;
    cargo: number;
    power: number;
    workforce_req: number;
    owned_count: number;
  }[];
  seas: {
    id: string;
    name: string;
    duration_secs: number;
    min_power: number;
    discovered_islands_in_sea: number;
    total_islands_in_sea: number;
  }[];
  active_fleets: {
    fleet_idx: number;
    ship_id: string;
    sea_id: string;
    remaining_secs: number;
    total_secs: number;
  }[];
}

export interface Era5FrontierPanelDto {
  army_workforce: number;
  frontier_auto_push: boolean;
  current_stage: number;
  max_stage_cleared: number;
  max_stage: number;
  stage_progress_pct: number;
  current_army_power: number;
  required_stage_power: number;
  boss_hp_debuff_active: boolean;
  barrage_buff_secs: number;
  has_unification_emblem: boolean;
  pending_frontier_pounds: number;
  retreats_healed_count: number;
  active_theater_name: string;
  active_boss_name: string;
  units: {
    id: string;
    name: string;
    cost_pounds: number;
    attack: number;
    defense: number;
    workforce_req: number;
    owned_count: number;
  }[];
}

export interface Era5ConstructionViewDto {
  id: string;
  name: string;
  kind: string;
  completed_stages: number;
  total_stages: number;
  in_progress: boolean;
  stage_progress_pct: number;
  next_stage_cost?: number | null;
  effect_desc: string;
}

export interface Era5WondersPanelDto {
  eng_workforce: number;
  rush_buff_secs: number;
  completed_megaprojects_count: number;
  total_megaprojects_count: number;
  completed_wonders_count: number;
  total_wonders_count: number;
  world_wonders_ready: boolean;
  hanging_gardens_completed: boolean;
  great_library_completed: boolean;
  canal_stage: number;
  megaprojects: Era5ConstructionViewDto[];
  wonders: Era5ConstructionViewDto[];
}

export interface Era5TechPanelDto {
  research_points: number;
  culture_points: number;
  unlocked_techs_count: number;
  total_techs_count: number;
  tech_output_mult: number;
  unlocked_inspirations_count: number;
  total_inspirations_count: number;
  techs: {
    id: string;
    branch: string;
    tier: number;
    name: string;
    prereq_id?: string | null;
    cost_research: number;
    cost_culture: number;
    cost_pounds: number;
    bonus_key: string;
    bonus_val: number;
    unlocked: boolean;
  }[];
  milestones: {
    id: string;
    category: string;
    name: string;
    target_value: number;
    current_value: number;
    claimable: boolean;
    reward_pounds: number;
    claimed: boolean;
  }[];
  claimed_milestones_count: number;
  total_milestones_count: number;
}

export interface Era5CompendiumPanelDto {
  discovered_count: number;
  hinted_count: number;
  total_count: number;
  compendium_mult: number;
  clues: { id: string; name: string; qty: number }[];
  trials: { id: string; name: string; reward_title: string; completed: boolean }[];
  electrification_charter_completed: boolean;
  era6_ready: boolean;
  electrification_requirements: string[];
  entries: { id: string; category: string; name: string; state: "fog" | "hinted" | "discovered" }[];
}

export async function fetchEra5OverviewPanel(): Promise<Era5OverviewPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5OverviewPanelDto>("get_era5_overview_panel");
  return httpJson<Era5OverviewPanelDto>("/api/panel/era5_overview");
}

export async function fetchEra5ProvincesPanel(): Promise<Era5ProvincesPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5ProvincesPanelDto>("get_era5_provinces_panel");
  return httpJson<Era5ProvincesPanelDto>("/api/panel/era5_provinces");
}

export async function fetchEra5FuturesWarehousePanel(): Promise<Era5FuturesWarehousePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5FuturesWarehousePanelDto>("get_era5_futures_warehouse_panel");
  return httpJson<Era5FuturesWarehousePanelDto>("/api/panel/era5_futures_warehouse");
}

export async function fetchEra5HeavyIndustryPanel(): Promise<Era5HeavyIndustryPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5HeavyIndustryPanelDto>("get_era5_heavy_industry_panel");
  return httpJson<Era5HeavyIndustryPanelDto>("/api/panel/era5_heavy_industry");
}

export async function fetchEra5RailwaysGovernorsPanel(): Promise<Era5RailwaysGovernorsPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5RailwaysGovernorsPanelDto>("get_era5_railways_governors_panel");
  return httpJson<Era5RailwaysGovernorsPanelDto>("/api/panel/era5_railways_governors");
}

export async function fetchEra5CabinetPolicyPanel(): Promise<Era5CabinetPolicyPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5CabinetPolicyPanelDto>("get_era5_cabinet_policy_panel");
  return httpJson<Era5CabinetPolicyPanelDto>("/api/panel/era5_cabinet_policy");
}

export async function fetchEra5DiplomacyMuseumPanel(): Promise<Era5DiplomacyMuseumPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5DiplomacyMuseumPanelDto>("get_era5_diplomacy_museum_panel");
  return httpJson<Era5DiplomacyMuseumPanelDto>("/api/panel/era5_diplomacy_museum");
}

export async function fetchEra5OceanVoyagePanel(): Promise<Era5OceanVoyagePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5OceanVoyagePanelDto>("get_era5_ocean_voyage_panel");
  return httpJson<Era5OceanVoyagePanelDto>("/api/panel/era5_ocean_voyage");
}

export async function fetchEra5FrontierPanel(): Promise<Era5FrontierPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5FrontierPanelDto>("get_era5_frontier_panel");
  return httpJson<Era5FrontierPanelDto>("/api/panel/era5_frontier");
}

export async function fetchEra5WondersPanel(): Promise<Era5WondersPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5WondersPanelDto>("get_era5_wonders_panel");
  return httpJson<Era5WondersPanelDto>("/api/panel/era5_wonders");
}

export async function fetchEra5TechPanel(): Promise<Era5TechPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5TechPanelDto>("get_era5_tech_panel");
  return httpJson<Era5TechPanelDto>("/api/panel/era5_tech");
}

export async function fetchEra5CompendiumPanel(): Promise<Era5CompendiumPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era5CompendiumPanelDto>("get_era5_compendium_panel");
  return httpJson<Era5CompendiumPanelDto>("/api/panel/era5_compendium");
}

// ============================================================
// Era 6: 人类文明（Day 71–Day 84+）DTO 与面板查询接口
// ============================================================

export interface Era6SecondaryGates {
  tokamak_zero_carbon_ready: boolean;
  scripts_36_ai_ready: boolean;
  final_wonders_ready: boolean;
  timeline_slot_3_ready: boolean;
  timeline_slot_4_ready: boolean;
  spark_tower_endgame_ready: boolean;
}

export interface Era6OverviewPanelDto {
  unlocked: boolean;
  global_credits_display: string;
  global_credits_raw: number;
  era6_earned_display: string;
  era6_rate_display: string;
  flops_display: string;
  flops_rate_display: string;
  singularity_pulse: number;
  singularity_pulse_max: number;
  civilization_genes: number;
  soft_power: number;
  active_preset: string;
  workforce: WorkforceOverviewDto;
  unlocked_tabs: string[];
  next_unlock_hint: string | null;
  secondary_gates: Era6SecondaryGates;
}

export interface Era6PowerPlantViewDto {
  id: string;
  name: string;
  stage: string;
  count: number;
  next_cost_credits: number;
  mw_per_unit: number;
  carbon_per_unit: number;
  unlocked: boolean;
  requires_tech: string | null;
  desc: string;
}

export interface Era6GridComputePanelDto {
  power_plants: Era6PowerPlantViewDto[];
  total_mw: number;
  demand_mw: number;
  redundancy_pct: number;
  superconduct_active: boolean;
  clean_energy_pct: number;
  carbon_capture_towers: number;
  next_capture_tower_cost: number;
  era1_orchard_carbon_sink: number;
  gross_carbon_emission: number;
  net_carbon_emission: number;
  zero_carbon_streak_secs: number;
  zero_carbon_target_secs: number;
  zero_carbon_utopia_active: boolean;
  electrified_legacy_factories: number;
  next_electrify_cost: number;
  compute_tier: number;
  compute_center_name: string;
  next_compute_name: string | null;
  next_compute_cost: number | null;
  flops_display: string;
  flops_rate_display: string;
  unlocked_script_slots: number;
  active_script_slots: number;
  script_poll_interval_secs: number;
  script_total_executions: number;
  ai_optimizer_unlocked: boolean;
  ai_optimizer_enabled: boolean;
  quantum_overclock_remaining_secs: number;
  grid_workforce: number;
  compute_workforce: number;
}

export interface Era6WarehouseItemDto {
  item_id: string;
  name: string;
  category: string;
  quantity: number;
  unit_price_credits: number;
  saturation_pct: number;
  sluggish: boolean;
  locked_qty: number;
  sellable_qty: number;
}

export interface Era6DerivativeDto {
  id: string;
  name: string;
  current_price: number;
  base_price: number;
  max_leverage: number;
  cycle_affinity: string;
  price_history: number[];
}

export interface Era6DerivativePositionDto {
  id: number;
  derivative_id: string;
  derivative_name: string;
  is_long: boolean;
  leverage: number;
  margin_credits: number;
  entry_price: number;
  current_price: number;
  unrealized_pnl: number;
  take_profit_pct: number | null;
  stop_loss_pct: number | null;
}

export interface DerivativeQuantRule {
  enabled: boolean;
  derivative_id: string;
  buy_below_pct: number;
  sell_above_pct: number;
  margin_per_trade: number;
  leverage: number;
}

export interface Era6CentralBankWarehousePanelDto {
  auto_lock_materials: boolean;
  warehouse_items: Era6WarehouseItemDto[];
  total_overflow_value_credits: number;
  base_interest_rate_pct: number;
  build_speed_multiplier: number;
  compound_rate_pct_per_min: number;
  current_cycle_id: string;
  current_cycle_name: string;
  cycle_remaining_secs: number;
  derivatives: Era6DerivativeDto[];
  positions: Era6DerivativePositionDto[];
  quant_rule: DerivativeQuantRule;
  profitable_closes: number;
  total_closes: number;
  realized_net_profit: number;
  commerce_blocked_by_challenge: boolean;
}

export interface ActiveGeneFusion {
  crop_id: string;
  crop_name: string;
  affix_ids: string[];
  elapsed_secs: number;
  duration_secs: number;
  lossless_guaranteed: boolean;
}

export interface ActiveFrontierTopic {
  topic_id: string;
  matrix_id: string;
  name: string;
  elapsed_secs: number;
  duration_secs: number;
}

export interface Era6FrontierTopicViewDto {
  id: string;
  matrix_id: string;
  name: string;
  tier: number;
  duration_secs: number;
  cost_credits: number;
  cost_research: number;
  bonus_key: string;
  bonus_val: number;
  completed: boolean;
  active: boolean;
  progress_pct: number;
}

export interface Era6FarmUniversityPanelDto {
  vertical_farm_layers: number;
  max_layers: number;
  next_layer_cost_credits: number | null;
  layer_milestone_tier: number;
  vertical_farm_rate_per_sec: number;
  active_fusion: ActiveGeneFusion | null;
  fused_super_crops_count: number;
  total_super_crops_count: number;
  era2_culinary_cellar_mult: number;
  super_crop_carbon_sink: number;
  notable_level_cap: number;
  completed_topics_count: number;
  info_ai_topics_completed: number;
  active_topics: ActiveFrontierTopic[];
  frontier_topics: Era6FrontierTopicViewDto[];
  farm_workforce: number;
  research_workforce: number;
}

export interface Era6GeneNodeViewDto {
  id: string;
  name: string;
  branch: string;
  tier: number;
  level: number;
  max_level: number;
  cost_genes: number;
  prereq_met: boolean;
  bonus_key: string;
  bonus_val: number;
}

export interface Era6ChallengeViewDto {
  id: string;
  name: string;
  rule_key: string;
  rule_desc: string;
  current_stars: number;
  max_stars: number;
  active: boolean;
  reward_desc: string;
}

export interface Era6TimelineViewDto {
  slot: number;
  name: string;
  unlocked: boolean;
  active: boolean;
  doctrine_id: string;
  flops_cost_per_sec: number;
  essence_return_ratio: number;
  elapsed_secs: number;
}

export interface Era6PrestigeTimelinesPanelDto {
  reincarnation_count: number;
  available_genes: number;
  total_genes_earned: number;
  preview_genes: number;
  active_doctrine_id: string | null;
  completed_doctrines_count: number;
  active_challenges: string[];
  total_challenge_stars: number;
  completed_challenges_count: number;
  gene_tree: Era6GeneNodeViewDto[];
  challenges: Era6ChallengeViewDto[];
  timelines: Era6TimelineViewDto[];
  timeline_workforce: number;
}

export interface Era6CovenantViewDto {
  id: string;
  name: string;
  category: string;
  soft_power_cost: number;
  credits_cost: number;
  bonus_key: string;
  bonus_val: number;
  unlocked: boolean;
  active: boolean;
}

export interface Era6DefenseUnitViewDto {
  id: string;
  name: string;
  domain: string;
  count: number;
  cost_credits: number;
  attack: number;
  defense: number;
}

export interface Era6CouncilExpeditionPanelDto {
  covenant_slots_max: number;
  active_covenants_count: number;
  unlocked_covenants_count: number;
  covenants: Era6CovenantViewDto[];
  units: Era6DefenseUnitViewDto[];
  total_combat_power: number;
  orbital_strike_active: boolean;
  expedition_push_enabled: boolean;
  max_stage_cleared: number;
  total_stages: number;
  next_stage_required_power: number | null;
  expedition_progress_pct: number;
  pending_reward_credits: number;
  has_multiverse_full_coords: boolean;
  last_battle_retreated: boolean;
  defense_workforce: number;
}

export interface Era6WonderViewDto {
  id: string;
  name: string;
  tier_group: string;
  completed_stages: number;
  total_stages: number;
  in_progress: boolean;
  stage_progress_pct: number;
  next_stage_cost: number | null;
  locked_by_gate: boolean;
  effect_desc: string;
}

export interface Era6MultiverseCoordViewDto {
  id: string;
  name: string;
  signal_count_req: number;
  decode_pulse_cost: number;
  expansion_tag: string;
  preview_desc: string;
  decoded: boolean;
}

export interface Era6WondersSparkPanelDto {
  wonders: Era6WonderViewDto[];
  spark_tower_stage: number;
  spark_tower_total_stages: number;
  spark_tower_in_progress: boolean;
  spark_tower_progress_pct: number;
  spark_tower_next_cost: number | null;
  completed_mid_wonders_count: number;
  completed_new_wonders_count: number;
  final_wonders_ready: boolean;
  singularity_rank_score: number;
  captured_signals: number;
  decoded_coordinates: string[];
  multiverse_gateway_active: boolean;
  coordinates: Era6MultiverseCoordViewDto[];
  eng_workforce: number;
}

export interface Era6TechViewDto {
  id: string;
  branch: string;
  tier: number;
  name: string;
  prereq_id: string | null;
  cost_research: number;
  cost_culture: number;
  cost_flops: number;
  cost_credits: number;
  bonus_key: string;
  bonus_val: number;
  unlocked: boolean;
  can_unlock: boolean;
}

export interface Era6MilestoneViewDto {
  id: string;
  category: string;
  name: string;
  target_value: number;
  current_value: number;
  reward_credits: number;
  claimed: boolean;
  claimable: boolean;
}

export interface Era6TrialViewDto {
  id: string;
  name: string;
  reward_title: string;
  completed: boolean;
}

export interface Era6TechPanelDto {
  unlocked_count: number;
  total_count: number;
  research_points: number;
  culture_points: number;
  flops_reserve: number;
  techs: Era6TechViewDto[];
  milestones: Era6MilestoneViewDto[];
  claimed_milestones_count: number;
  total_milestones_count: number;
  unlocked_inspirations_count: number;
  total_inspirations_count: number;
}

export interface Era6CompendiumPanelDto {
  discovered_count: number;
  hinted_count: number;
  total_count: number;
  bonus_per_entry_pct: number;
  compendium_multiplier: number;
  clues: Record<string, number>;
  trials: Era6TrialViewDto[];
  completed_trials_count: number;
  multiverse_endgame_completed: boolean;
}

export async function fetchEra6OverviewPanel(): Promise<Era6OverviewPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era6OverviewPanelDto>("get_era6_overview_panel");
  return httpJson<Era6OverviewPanelDto>("/api/panel/era6_overview");
}

export async function fetchEra6GridComputePanel(): Promise<Era6GridComputePanelDto | null> {
  if (isTauriRuntime()) return invoke<Era6GridComputePanelDto>("get_era6_grid_compute_panel");
  return httpJson<Era6GridComputePanelDto>("/api/panel/era6_grid_compute");
}

export async function fetchEra6BankWarehousePanel(
  categoryFilter?: string,
): Promise<Era6CentralBankWarehousePanelDto | null> {
  if (isTauriRuntime()) {
    return invoke<Era6CentralBankWarehousePanelDto>("get_era6_bank_warehouse_panel", {
      categoryFilter: categoryFilter ?? null,
    });
  }
  const q = categoryFilter ? `?category=${encodeURIComponent(categoryFilter)}` : "";
  return httpJson<Era6CentralBankWarehousePanelDto>(`/api/panel/era6_bank_warehouse${q}`);
}

export async function fetchEra6FarmUniversityPanel(): Promise<Era6FarmUniversityPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era6FarmUniversityPanelDto>("get_era6_farm_university_panel");
  return httpJson<Era6FarmUniversityPanelDto>("/api/panel/era6_farm_university");
}

export async function fetchEra6PrestigeTimelinesPanel(): Promise<Era6PrestigeTimelinesPanelDto | null> {
  if (isTauriRuntime()) {
    return invoke<Era6PrestigeTimelinesPanelDto>("get_era6_prestige_timelines_panel");
  }
  return httpJson<Era6PrestigeTimelinesPanelDto>("/api/panel/era6_prestige_timelines");
}

export async function fetchEra6CouncilExpeditionPanel(): Promise<Era6CouncilExpeditionPanelDto | null> {
  if (isTauriRuntime()) {
    return invoke<Era6CouncilExpeditionPanelDto>("get_era6_council_expedition_panel");
  }
  return httpJson<Era6CouncilExpeditionPanelDto>("/api/panel/era6_council_expedition");
}

export async function fetchEra6WondersSparkPanel(): Promise<Era6WondersSparkPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era6WondersSparkPanelDto>("get_era6_wonders_spark_panel");
  return httpJson<Era6WondersSparkPanelDto>("/api/panel/era6_wonders_spark");
}

export async function fetchEra6TechPanel(): Promise<Era6TechPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era6TechPanelDto>("get_era6_tech_panel");
  return httpJson<Era6TechPanelDto>("/api/panel/era6_tech");
}

export async function fetchEra6CompendiumPanel(): Promise<Era6CompendiumPanelDto | null> {
  if (isTauriRuntime()) return invoke<Era6CompendiumPanelDto>("get_era6_compendium_panel");
  return httpJson<Era6CompendiumPanelDto>("/api/panel/era6_compendium");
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

export async function setCaptureExcluded(excluded: boolean): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_capture_excluded", { excluded });
}

export async function getL1Position(): Promise<[number, number] | null> {
  if (!isTauriRuntime()) return null;
  return invoke<[number, number]>("get_l1_position");
}

export async function moveL1To(x: number, y: number): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("move_l1_to", { x, y });
}

export async function snapL1ToEdge(): Promise<void> {
  if (!isTauriRuntime()) return;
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

export async function openL3Console(era?: string, tab?: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("open_l3_console", { era: era ?? null, tab: tab ?? null });
}
