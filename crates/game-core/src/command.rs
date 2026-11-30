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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickActionItemDto {
    pub id: String,
    pub label: String,
    pub badge: Option<String>,
    pub enabled: bool,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
    pub hud: HudSummaryDto,
}
