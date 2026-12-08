use serde::{Deserialize, Serialize};

use crate::workforce::WorkforceOverviewDto;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FocusSensorMode {
    #[default]
    #[serde(alias = "Standard", alias = "activity_poll", alias = "pure_time")]
    Standard,
    #[serde(alias = "Pomodoro")]
    Pomodoro,
}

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
    // P1: Offline Digest & Heirloom Chronicle
    DismissOfflineDigest,
    SealHeirloom { slot_id: String, custom_name: String },
    RenameCompanionLineage { companion_id: String, family_name: String },
    // Era 4 (M1)
    EnterEra4,
    AllocateEra4Workforce { node_id: String, delta: i32 },
    FillEra4Workforce { node_id: String },
    ReclaimEra4IdleWorkforce,
    ApplyEra4WorkforcePreset { preset_id: String },
    PlaceEra4Building { x: u8, y: u8, building_id: String },
    UpgradeEra4Building { x: u8, y: u8 },
    DemolishEra4Building { x: u8, y: u8 },
    ExpandEra4Grid,
    SaveEra4GridPreset { slot: usize, name: String },
    ApplyEra4GridPreset { slot: usize },
    // Era 4 (M2)
    BuildEra4SteamFactory { factory_id: String },
    UpgradeEra4SteamFactoryQueues { factory_id: String },
    BuildEra4SteamSafety { kind: String },
    SetEra4BoilerTier { tier_id: String },
    CollectEra4SteamOutputs,
    UnlockEra4CityState { city_id: String },
    BuyEra4Caravan { caravan_id: String },
    AssignEra4CaravanRoute {
        caravan_id: String,
        origin_city_id: String,
        target_city_id: String,
        insured: bool,
    },
    UnlockEra4CityTech { tech_id: String },
    SetEra4WarehouseAutoLock { enabled: bool },
    SellAllEra4Overflow,
    CollectEra4CaravanProfits,
    Era4BankDepositDemand { amount: f64 },
    Era4BankWithdrawDemand { amount: f64 },
    Era4BankOpenTermDeposit { tier_id: String, amount: f64 },
    Era4BankClaimMatured,
    Era4BankBuyCityBond { city_id: String, units: u32 },
    Era4BankTakeLoan,
    Era4BankRepayLoan,
    Era4FocusSteamOverclock,
    Era4FocusCaravanWarp,
    Era4FocusBankTimeWarp,
    // Era 4 (M3)
    ExecuteEra4Reincarnation { terrain_id: String },
    UnlockEra4BlueprintNode { node_id: String },
    ToggleEra4ScriptingMaster { enabled: bool },
    ExpandEra4ScriptSlot,
    SetEra4ScriptRule {
        slot_idx: usize,
        name: String,
        enabled: bool,
        cond_a_id: String,
        cond_a_threshold: f64,
        logic_op: Option<String>,
        cond_b_id: Option<String>,
        cond_b_threshold: f64,
        action_id: String,
    },
    ImportEra4ScriptCode { code: String },
    // Era 4 (M4)
    FulfillEra4GuildOrder { order_id: String },
    RefreshEra4GuildOrders,
    UnlockEra4MasterRecipe { recipe_id: String },
    CraftEra4MasterRecipe { recipe_id: String },
    HireEra4Notable { notable_id: String },
    StationEra4Notable { notable_id: String, stationed: bool },
    EquipEra4NotableItem {
        notable_id: String,
        slot: usize,
        item_name: String,
    },
    PublishEra4Edition { pub_id: String },
    SetEra4PublicOpinion { opinion_id: String },
    SetEra4LuxuryQueue { queue_idx: usize, recipe_id: String },
    CollectEra4LuxuryOutputs,
    SupplyEra4Tier4Luxury,
    Era4FocusNotableEpiphany { notable_id: String },
    // Era 4 (M5)
    RecruitEra4ArmyUnit { unit_id: String },
    SetEra4FormationSlot { slot: usize, unit_id: Option<String> },
    ToggleEra4AutoExpedition { enabled: bool },
    SetEra4ExpeditionStage { stage: u32 },
    ClaimEra4BattleLoot,
    BuildEra4CivicFacility { facility_id: String },
    SetEra4CouncilLaw { slot: usize, law_id: Option<String> },
    Era4FocusExpeditionVolley,
    UnlockEra4Tech { tech_id: String },
    ClaimEra4Milestone { milestone_id: String },
    UseEra4Clue { clue_id: String },
    CompleteEra4Trial { trial_id: String },
    CompleteEra4FoundingExpo,
    // Era 5 (M1)
    EnterEra5,
    AllocateEra5Workforce { node_id: String, delta: i32 },
    FillEra5Workforce { node_id: String },
    ReclaimEra5IdleWorkforce,
    ApplyEra5WorkforcePreset { preset_id: String },
    OpenEra5Province { province_id: String },
    UpgradeEra5Province { province_id: String },
    BuildEra5ProvinceFacility { province_id: String },
    HarvestEra5Provinces,
    // Era 5 (M2)
    SetEra5WarehouseAutoLock { enabled: bool },
    SellAllEra5Overflow,
    OpenEra5Futures {
        contract_id: String,
        is_long: bool,
        leverage: u8,
        margin_pounds: f64,
        take_profit_pct: Option<f64>,
        stop_loss_pct: Option<f64>,
    },
    CloseEra5Futures { position_id: u64 },
    SetEra5QuantGrid {
        enabled: bool,
        contract_id: String,
        buy_below_pct: f64,
        sell_above_pct: f64,
        margin_per_trade: f64,
        leverage: u8,
    },
    Era5FocusFuturesInsiderLock,
    SetEra5IndustryRecipe {
        line_id: String,
        queue_idx: usize,
        recipe_id: String,
    },
    UpgradeEra5IndustryQueues { line_id: String },
    BuildEra5Railway { railway_id: String },
    BuyEra5Train { train_id: String },
    AssignEra5Governor { province_id: String, template_id: String },
    // Era 5 (M3)
    SwitchEra5Regime { regime_id: String },
    UnlockEra5Policy { policy_id: String },
    EquipEra5Policy { policy_id: String, equip: bool },
    SaveEra5RegimePreset { slot: usize, name: String },
    ApplyEra5RegimePreset { slot: usize },
    HireEra5Notable { notable_id: String },
    AppointEra5Minister { ministry: String, notable_id: String },
    Era5DiplomacyAction { neighbor_id: String, action: String },
    StartEra5SpyMission { mission_id: String, neighbor_id: String },
    Era5FocusSpyLightning,
    DisplayEra5MuseumWing { wing_id: String },
    // Era 5 (M4)
    BuildEra5Ship { ship_id: String },
    DispatchEra5Fleet { ship_id: String, sea_id: String },
    CollectEra5VoyageRewards,
    Era5FocusFleetSurge,
    RecruitEra5ArmyUnit { unit_id: String },
    ToggleEra5FrontierPush { enabled: bool },
    CollectEra5FrontierRewards,
    Era5FocusArmyBarrage,
    // Era 5 (M5)
    StartEra5MegaprojectStage { project_id: String },
    StartEra5WonderStage { wonder_id: String },
    Era5FocusWonderRush,
    UnlockEra5Tech { tech_id: String },
    ClaimEra5Milestone { milestone_id: String },
    UseEra5Clue { clue_id: String },
    CompleteEra5Trial { trial_id: String },
    CompleteEra5ElectrificationExpo,
    // Era 6 (M1)
    EnterEra6,
    AllocateEra6Workforce { node_id: String, delta: i32 },
    FillEra6Workforce { node_id: String },
    ReclaimEra6IdleWorkforce,
    ApplyEra6WorkforcePreset { preset_id: String },
    BuildEra6PowerPlant { plant_id: String },
    BuildEra6CarbonCaptureTower,
    ElectrifyEra6LegacyFactory,
    UpgradeEra6ComputeCenter,
    ConfigureEra6ScriptSlot {
        slot_idx: usize,
        enabled: bool,
        condition: String,
        action: String,
        subroutine_id: Option<String>,
    },
    ToggleEra6AiOptimizer { enabled: bool },
    Era6FocusSynchronousWarp,
    Era6FocusQuantumOverclock,
    Era6FocusGeneLosslessFusion,
    Era6FocusOrbitalStrike,
    Era6FocusDecodeSignal,
    // Era 6 (M2)
    SetEra6WarehouseAutoLock { enabled: bool },
    SellAllEra6Overflow,
    SetEra6InterestRate { rate_pct: f64 },
    OpenEra6Derivative {
        derivative_id: String,
        is_long: bool,
        leverage: u8,
        margin_credits: f64,
        take_profit_pct: Option<f64>,
        stop_loss_pct: Option<f64>,
    },
    CloseEra6Derivative { position_id: u64 },
    SetEra6QuantRule {
        enabled: bool,
        derivative_id: String,
        buy_below_pct: f64,
        sell_above_pct: f64,
        margin_per_trade: f64,
        leverage: u8,
        #[serde(default)]
        margin_pct_of_credits: Option<f64>,
    },
    ExpandEra6VerticalFarm,
    StartEra6GeneFusion { crop_id: String, affix_ids: Vec<String> },
    ClaimEra6GeneFusion,
    StartEra6FrontierTopic { topic_id: String },
    // Era 6 (M3)
    ToggleEra6Challenge { challenge_id: String, selected: bool },
    UnlockEra6GeneNode { node_id: String },
    ReincarnateEra6 { doctrine_id: String },
    StartEra6SubTimeline { slot: u8, doctrine_id: String },
    StopEra6SubTimeline { slot: u8 },
    // Era 6 (M4)
    PassEra6Covenant { covenant_id: String },
    EquipEra6Covenant { covenant_id: String, equip: bool },
    RecruitEra6DefenseUnit { unit_id: String },
    ToggleEra6ExpeditionPush { enabled: bool },
    CollectEra6ExpeditionRewards,
    // Era 6 (M5)
    StartEra6WonderStage { wonder_id: String },
    ToggleEra6AutoContinueWonders { enabled: bool },
    StartEra6SparkTowerStage,
    DecodeEra6MultiverseCoord { coord_id: String },
    UnlockEra6Tech { tech_id: String },
    ClaimEra6Milestone { milestone_id: String },
    UseEra6Clue { clue_id: String },
    CompleteEra6Trial { trial_id: String },
    CompleteEra6SparkEndgame,
    SetFocusSensorMode { mode: FocusSensorMode },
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
pub struct OfflineHighlightDto {
    pub text: String,
    pub target_era: String,
    pub target_tab: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineReportDto {
    pub elapsed_secs: f64,
    pub flux_gained_secs: f64,
    pub wheat_gained_display: String,
    pub steps_executed: u64,
    pub clock_skew_detected: bool,
    #[serde(default)]
    pub era_label: String,
    #[serde(default)]
    pub currency_label: String,
    #[serde(default)]
    pub currency_gained_display: String,
    #[serde(default)]
    pub highlights: Vec<OfflineHighlightDto>,
    #[serde(default)]
    pub show_digest: bool,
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
    #[serde(default)]
    pub offline_digest_pending_label: Option<String>,
    #[serde(default)]
    pub ready_heirloom_count: usize,
    #[serde(default)]
    pub era4_unlocked: bool,
    #[serde(default)]
    pub guild_gold_display: String,
    #[serde(default)]
    pub era4_culture_display: String,
    #[serde(default)]
    pub era4_workforce_allocated: u32,
    #[serde(default)]
    pub era4_workforce_capacity: u32,
    #[serde(default)]
    pub era4_workforce_idle: u32,
    #[serde(default)]
    pub overclock_energy: u32,
    #[serde(default)]
    pub overclock_energy_max: u32,
    #[serde(default)]
    pub era4_morale_pct: u32,
    #[serde(default)]
    pub era4_expedition_stage: u32,
    #[serde(default)]
    pub era4_rate_display: String,
    #[serde(default)]
    pub era4_preview_legacy_points: u32,
    #[serde(default)]
    pub era5_unlocked: bool,
    #[serde(default)]
    pub treasury_pounds_display: String,
    #[serde(default)]
    pub era5_soft_power_display: String,
    #[serde(default)]
    pub era5_workforce_allocated: u32,
    #[serde(default)]
    pub era5_workforce_capacity: u32,
    #[serde(default)]
    pub era5_workforce_idle: u32,
    #[serde(default)]
    pub executive_energy: u32,
    #[serde(default)]
    pub executive_energy_max: u32,
    #[serde(default)]
    pub era5_frontier_stage: u32,
    #[serde(default)]
    pub era5_rate_display: String,
    #[serde(default)]
    pub era6_unlocked: bool,
    #[serde(default)]
    pub global_credits_display: String,
    #[serde(default)]
    pub era6_flops_display: String,
    #[serde(default)]
    pub era6_workforce_allocated: u32,
    #[serde(default)]
    pub era6_workforce_capacity: u32,
    #[serde(default)]
    pub era6_workforce_idle: u32,
    #[serde(default)]
    pub singularity_pulse: u32,
    #[serde(default)]
    pub singularity_pulse_max: u32,
    #[serde(default)]
    pub era6_rate_display: String,
    #[serde(default)]
    pub focus_inertia_phase: String,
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
pub struct UnlockConditionDto {
    pub label: String,
    pub met: bool,
    #[serde(default)]
    pub source_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnlockRoadmapItemDto {
    pub tab_id: String,
    pub tab_name: String,
    pub unlocked: bool,
    pub conditions: Vec<UnlockConditionDto>,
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
    pub era1_unlock_roadmap: Vec<UnlockRoadmapItemDto>,
    #[serde(default)]
    pub era2_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era2_next_unlock_hint: Option<String>,
    #[serde(default)]
    pub era2_unlock_roadmap: Vec<UnlockRoadmapItemDto>,
    #[serde(default)]
    pub era3_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era3_next_unlock_hint: Option<String>,
    #[serde(default)]
    pub era3_unlock_roadmap: Vec<UnlockRoadmapItemDto>,
    #[serde(default)]
    pub era4_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era4_next_unlock_hint: Option<String>,
    #[serde(default)]
    pub era4_unlock_roadmap: Vec<UnlockRoadmapItemDto>,
    #[serde(default)]
    pub era5_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era5_next_unlock_hint: Option<String>,
    #[serde(default)]
    pub era5_unlock_roadmap: Vec<UnlockRoadmapItemDto>,
    #[serde(default)]
    pub era6_unlocked_tabs: Vec<String>,
    #[serde(default)]
    pub era6_next_unlock_hint: Option<String>,
    #[serde(default)]
    pub era6_unlock_roadmap: Vec<UnlockRoadmapItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
    pub hud: HudSummaryDto,
}

#[cfg(test)]
mod tests {
    use super::FocusSensorMode;

    #[test]
    fn focus_sensor_mode_serde_aliases_and_snake_case() {
        for raw in [
            "\"standard\"",
            "\"Standard\"",
            "\"activity_poll\"",
            "\"pure_time\"",
        ] {
            let parsed: FocusSensorMode =
                serde_json::from_str(raw).expect("Standard alias should deserialize");
            assert_eq!(parsed, FocusSensorMode::Standard, "raw={raw}");
        }

        for raw in ["\"pomodoro\"", "\"Pomodoro\""] {
            let parsed: FocusSensorMode =
                serde_json::from_str(raw).expect("Pomodoro alias should deserialize");
            assert_eq!(parsed, FocusSensorMode::Pomodoro, "raw={raw}");
        }

        assert_eq!(
            serde_json::to_string(&FocusSensorMode::Standard).unwrap(),
            "\"standard\""
        );
        assert_eq!(
            serde_json::to_string(&FocusSensorMode::Pomodoro).unwrap(),
            "\"pomodoro\""
        );
    }
}
