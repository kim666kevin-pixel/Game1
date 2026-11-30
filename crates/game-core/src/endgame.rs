use serde::{Deserialize, Serialize};

pub const FESTIVAL_REQUIRED_PLOTS: usize = 12;
pub const FESTIVAL_REQUIRED_TECHS: usize = 36;
pub const FESTIVAL_REQUIRED_COMPENDIUM: usize = 100;
pub const FESTIVAL_COIN_COST: u64 = 5_000_000;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EndgameState {
    pub festival_completed: bool,
    pub farm_manager_unlocked: bool,
    pub farm_manager_enabled: bool,
    pub era2_ready: bool,
    pub auto_manage_accum_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FestivalRequirementDto {
    pub label: String,
    pub current: usize,
    pub target: usize,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndgamePanelDto {
    pub festival_completed: bool,
    pub can_complete_festival: bool,
    pub farm_manager_unlocked: bool,
    pub farm_manager_enabled: bool,
    pub era2_ready: bool,
    pub festival_bonus_pct: u32,
    pub festival_coin_cost: u64,
    pub requirements: Vec<FestivalRequirementDto>,
    pub era2_inheritance_notes: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endgame_defaults_are_locked() {
        let state = EndgameState::default();
        assert!(!state.festival_completed);
        assert!(!state.farm_manager_unlocked);
        assert!(!state.era2_ready);
    }
}
