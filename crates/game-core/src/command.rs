use serde::{Deserialize, Serialize};

/// Standardized JSON Command API shared by PC L1/L2/L3 and future mobile clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum GameCommand {
    HarvestAll { node_group: String },
    PlantCrop { plot_id: u32, crop_id: String },
    IrrigateAll,
    UnlockPlot,
    SelectFishingSpot { spot_id: String },
    OpenBottle,
    UnlockTech { tech_id: String },
    ClaimTask { task_id: String },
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawerQuickDto {
    pub hud: HudSummaryDto,
    pub recent_events: Vec<EventLogItem>,
    pub auto_replant: bool,
    pub boss_hidden: bool,
    pub offline_flux_secs: u64,
    pub last_offline_report: Option<OfflineReportDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub ok: bool,
    pub message: String,
    pub hud: HudSummaryDto,
}
