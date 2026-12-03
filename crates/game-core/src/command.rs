use serde::{Deserialize, Serialize};

use crate::workforce::WorkforceOverviewDto;

/// Standardized JSON Command API shared by PC L1/L2/L3 and future mobile clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum GameCommand {
    HarvestAll { node_group: String },
    HarvestPlot { plot_id: u32 },
    PlantCrop { plot_id: u32, crop_id: String },
    IrrigateAll,
    UpgradeIrrigation,
    UnlockPlot,
    BuySeed { crop_id: String, qty: u64 },
    SelectFishingSpot { spot_id: String },
    OpenBottle,
    UnlockTech { tech_id: String },
    ClaimTask { task_id: String },
    ClaimAllTasks,
    SellItem { item_id: String, amount: u64 },
    SellAll { category: Option<String> },
    ToggleItemLock { item_id: String },
    UpgradeWarehouse,
    ToggleAutoSell,
    UpgradePlotTier { plot_id: u32 },
    ApplyGreenManure { plot_id: u32 },
    SetIntercrop { plot_id: u32, intercrop: String },
    BuildWeatherDefense { defense_id: String },
    ApplyBait { bait_id: String },
    SelectForageZone { zone_id: String },
    UnlockCompanion { companion_id: String },
    FeedCompanion { companion_id: String },
    UpgradeTool { tool_id: String },
    ReforgeTool { tool_id: String },
    ToggleLockAffix { tool_id: String, affix_id: String },
    UnlockTotem { totem_id: String },
    PlaceTotem { slot: u8, totem_id: Option<String> },
    BrewTea { tea_id: String },
    DryTea { tea_id: String },
    ToggleTeaAutoRefill,
    BuildInsectTrap,
    EquipInsectAura { slot: u8, insect_id: Option<String> },
    StartBreeding { parent_a: String, parent_b: String },
    ClaimBreeding,
    GraftTrees { tree_a: String, tree_b: String },
    NurtureBonsai,
    UseClue { clue_id: String },
    ResolveTraveler { choice: u8 },
    PlaceWeatherGuess { weather_kind: String },
    ClaimMilestone { milestone_id: String },
    ClaimAllMilestones,
    CompleteHarvestFestival,
    ToggleFarmManager,
    AllocateWorkforce { node_id: String, delta: i32 },
    FillWorkforce { node_id: String },
    ReclaimIdleWorkforce,
    UpgradeHousing,
    ToggleMoraleRation,
    FocusReforgeTool { tool_id: String },
    FocusEnchantTools,
    CatalyzeBreeding,
    PulseFocus { active_secs: f64 },
    ConsumeOfflineFlux { secs: f64 },
    ToggleAutoReplant,
    ActivateFocusOverdrive,
    ToggleDisguiseSkin { skin_id: String },
    SetBossHidden { hidden: bool },
    // Era 2 (M1)
    EnterEra2,
    AllocateEra2Workforce { node_id: String, delta: i32 },
    FillEra2Workforce { node_id: String },
    ReclaimEra2IdleWorkforce,
    UpgradeEra2Dorm,
    SetTrusteeshipRatios { feed_pct: u8, cellar_pct: u8, market_pct: u8 },
    SetTrusteeshipSafetyFloor { floor: u64 },
    BuildOrUpgradeBarn { barn_id: Option<u32>, target_tier: u8 },
    AssignBarnSpecies { barn_id: u32, species_id: String },
    AssignBarnFeed { barn_id: u32, feed_id: String },
    HarvestBarn { barn_id: u32 },
    HarvestAllBarns,
    SellEra2Good { good_id: String, amount: u64 },
    SellAllEra2Goods,
    StartAnimalBreeding { species_id: String, use_catalyst: bool },
    ClaimAnimalBreeding,
    UnlockMasterAniu,
    ToggleMasterAniu,
    Era2FocusOverdrive,
    Era2FocusCellarWarp,
    Era2FocusShinyCatalyst,
    Era2FocusCraftEngrave,
    // Era 2 (M2)
    SetWorkshopRecipe { workshop_id: String, queue_idx: u8, recipe_id: String },
    UpgradeWorkshopQueues { workshop_id: String },
    ToggleWorkshopLoop { workshop_id: String, queue_idx: u8 },
    LoadCellarSlot { slot_id: u32, recipe_id: String, barrel_id: Option<String>, target_tier: Option<u8> },
    UncorkCellarSlot { slot_id: u32 },
    UncorkAllReadyCellar,
    ExpandCellarSlots,
    UnlockBarrelType { barrel_id: String },
    UnlockMasterBrewer,
    ToggleMasterBrewer,
    SetMasterBrewerTargetTier { target_tier: u8 },
    // Era 2 (M3)
    SelectKitchenDish { dish_id: String },
    ToggleKitchenLoop,
    EatKitchenDish { slot: u8, dish_id: String },
    UnlockMasterChef,
    ToggleMasterChef,
    SetCraftRecipe { line: String, recipe_id: String },
    ToggleCraftLoop { line: String },
    UnlockNaturalDye { dye_id: String },
    EngraveCraftGood { item_id: String },
    SellCraftGood { item_id: String, amount: u64 },
    SellAllCraftGoods,
    UnlockMasterEmbroiderer,
    ToggleMasterEmbroiderer,
    // Era 2 (M4)
    UnlockGreenhouseZone { zone_id: String },
    SelectGreenhouseCrop { zone_id: String, crop_id: String },
    SelectFragranceRecipe { recipe_id: String },
    ToggleFragranceLoop,
    ToggleManorAura { aura_id: String },
    UpgradeColdStorage,
    BuildLogisticsFacility { facility_id: String },
    SellAllGreenhouseGoods,
    DrinkGreenhouseCoffee,
    UnlockMasterFlorist,
    ToggleMasterFlorist,
    // Era 2 (M5)
    CompleteEra2Order { order_id: String },
    CompleteNobleOrder { order_id: String },
    StartTastingSalon,
    StartPrivateAuction,
    UnlockMasterAccountant,
    ToggleMasterAccountant,
    UnlockManorRoom { room_id: String },
    BuyFurniture { furniture_id: String },
    PromoteMaster { master_id: String },
    ToggleMasterRule { rule_id: String },
    // Era 2 (M6)
    UnlockEra2Tech { tech_id: String },
    ClaimEra2Milestone { milestone_id: String },
    ClaimAllEra2Milestones,
    UseEra2Clue { clue_id: String },
    CompleteEra2Trial { trial_id: String },
    CompleteManorExpo,
    SetEra2WarehouseAutoLock { enabled: bool },
    SellAllEra2Overflow,
    // Era 3 (M1)
    EnterEra3,
    AllocateEra3Workforce { node_id: String, delta: i32 },
    FillEra3Workforce { node_id: String },
    ReclaimEra3IdleWorkforce,
    ApplyEra3WorkforcePreset { preset_id: String },
    UpgradeEra3Housing,
    StationEra3Elder { elder_id: String, stationed: bool },
    PromoteEra3Elder { elder_id: String },
    Era3FocusOverdrive,
    Era3FocusScienceBurst,
    Era3FocusRelicAccelerate,
    Era3FocusMilitiaInspire,
    Era3FocusGoldForge,
    // Era 3 (M2)
    OpenEra3Map { map_id: String },
    CollectEra3AllOutputs,
    SetEra3WorkshopRecipe { workshop_id: String, queue_idx: u8, recipe_id: String },
    UpgradeEra3WorkshopQueues { workshop_id: String },
    ToggleEra3WorkshopLoop { workshop_id: String, queue_idx: u8 },
    BuildEra3Ship { ship_id: String },
    ToggleEra3Route { route_id: String },
    SetEra3WarehouseAutoLock { enabled: bool },
    SellAllEra3Overflow,
    OpenEra3MysteryBox { box_id: String },
    SetEra3AutoBuyThreshold { pct: u8 },
    // Era 3 (M3)
    BuildEra3Hydro { facility_id: String },
    SetEra3HydroPriority { facility_id: String, priority: u8 },
    StartEra3TavernEvent { event_id: String },
    SelectEra3Tonic { tonic_id: String },
    // Era 3 (M4)
    UpgradeEra3Academy,
    SelectEra3ResearchTopic { topic_id: String },
    StartEra3RelicRepair { relic_id: String },
    ToggleEra3AutoBattle { enabled: bool },
    SetEra3CombatStage { stage: u32 },
    ClaimEra3BattleLoot,
    UpgradeEra3Defense,
    SetEra3PolicySlot { slot: usize, policy_id: Option<String> },
    SaveEra3PolicyPreset { name: String },
    ApplyEra3PolicyPreset { name: String },
    StartEra3Festival { festival_id: String },
    // Era 3 (M5)
    ToggleEra3GovernanceMaster { enabled: bool },
    ToggleEra3GovernanceRule { rule_id: String },
    UnlockEra3Tech { tech_id: String },
    ClaimEra3Milestone { milestone_id: String },
    ClaimAllEra3Milestones,
    UseEra3Clue { clue_id: String },
    CompleteEra3Trial { trial_id: String },
    CompleteEra3TownCharter,
}

/// Topic-based delta subscription to prevent unnecessary UI serialization overhead.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "topic", rename_all = "snake_case")]
pub enum SubscriptionTopic {
    HudSummary,
    DrawerQuick,
    Panel { module_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLogItem {
    pub ts_ms: i64,
    pub text: String,
    pub fx_event: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub target_tab: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineReportDto {
    pub elapsed_secs: f64,
    pub flux_gained_secs: f64,
    pub wheat_gained_display: String,
    pub steps_executed: u64,
    pub clock_skew_detected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HudSummaryDto {
    pub skin_id: String,
    pub season_label: String,
    pub rate_display: String,
    pub focus_pct: u8,
    pub pending_count: u32,
    pub coin_display: String,
    pub solar_remaining_secs: u32,
    pub warehouse_used: u64,
    pub warehouse_capacity: u64,
    pub warehouse_value_display: String,
    pub fishing_spot_name: String,
    pub fishing_progress_pct: u8,
    pub bottle_count: u32,
    pub claimable_tasks: u32,
    pub plots_count: u32,
    pub weather_label: String,
    pub insects_discovered: u32,
    pub forage_zone_name: String,
    pub forage_progress_pct: u8,
    pub active_tea_name: Option<String>,
    pub tea_remaining_secs: u32,
    pub has_traveler: bool,
    pub bonsai_stage: u32,
    pub workforce_allocated: u32,
    pub workforce_capacity: u32,
    pub workforce_idle: u32,
    pub workforce_label: String,
    pub workflow_energy: u32,
    pub workflow_energy_max: u32,
    pub overdrive_secs: u32,
    pub focus_tier_label: String,
    #[serde(default)]
    pub era2_unlocked: bool,
    #[serde(default)]
    pub silver_display: String,
    #[serde(default)]
    pub era2_rate_display: String,
    #[serde(default)]
    pub era2_pending_count: u32,
    #[serde(default)]
    pub craftsmanship_energy: u32,
    #[serde(default)]
    pub craftsmanship_energy_max: u32,
    #[serde(default)]
    pub era2_workforce_allocated: u32,
    #[serde(default)]
    pub era2_workforce_capacity: u32,
    #[serde(default)]
    pub era2_workforce_idle: u32,
    #[serde(default)]
    pub era2_reputation: u64,
    #[serde(default)]
    pub era2_nobility_title: String,
    #[serde(default)]
    pub era2_highlight_hint: Option<String>,
    #[serde(default)]
    pub era3_unlocked: bool,
    #[serde(default)]
    pub town_coins_display: String,
    #[serde(default)]
    pub era3_science_display: String,
    #[serde(default)]
    pub era3_workforce_allocated: u32,
    #[serde(default)]
    pub era3_workforce_capacity: u32,
    #[serde(default)]
    pub era3_workforce_idle: u32,
    #[serde(default)]
    pub collective_flow_energy: u32,
    #[serde(default)]
    pub collective_flow_energy_max: u32,
    #[serde(default)]
    pub era3_morale_pct: u32,
    #[serde(default)]
    pub era3_hydro_kw: u32,
    #[serde(default)]
    pub era3_combat_stage: u32,
    #[serde(default)]
    pub era3_rate_display: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickActionItemDto {
    pub id: String,
    pub label: String,
    pub badge: Option<String>,
    pub enabled: bool,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub sub_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2WarehouseItemDto {
    pub item_id: String,
    pub name: String,
    pub category: String,
    pub quantity: u64,
    pub unit_silver_price: u64,
    pub saturation_pct: u32,
    pub cold_chain_applied: bool,
    pub locked_for_orders: bool,
    pub recommend_tag: Option<String>,
    pub sell_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2WarehousePanelDto {
    pub auto_lock: bool,
    pub cold_storage_level: u8,
    pub cold_storage_name: String,
    pub cold_storage_mult_pct: u32,
    pub next_cold_storage_name: Option<String>,
    pub next_cold_storage_cost: Option<u64>,
    pub total_items: u64,
    pub overflow_sell_silver: u64,
    pub items: Vec<Era2WarehouseItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawerQuickDto {
    pub hud: HudSummaryDto,
    pub recent_events: Vec<EventLogItem>,
    pub auto_replant: bool,
    pub boss_hidden: bool,
    pub offline_flux_secs: u64,
    pub last_offline_report: Option<OfflineReportDto>,
    pub quick_actions: Vec<QuickActionItemDto>,
    pub next_unlock_hint: Option<String>,
    pub unlocked_tabs: Vec<String>,
    pub workforce: WorkforceOverviewDto,
    pub tool_enchant_secs: u32,
    pub breeding_catalyst_active: bool,
    #[serde(default)]
    pub era2_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era2_next_unlock_hint: Option<String>,
    #[serde(default)]
    pub era3_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era3_next_unlock_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
    pub hud: HudSummaryDto,
}
