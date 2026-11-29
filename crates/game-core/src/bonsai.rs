use serde::{Deserialize, Serialize};

pub const MAX_BONSAI_STAGE: u32 = 10;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BonsaiState {
    pub stage: u32,
    pub exp: f64,
    pub age_secs: f64,
    pub winter_immunity: bool,
}

impl Default for BonsaiState {
    fn default() -> Self {
        Self {
            stage: 1,
            exp: 0.0,
            age_secs: 0.0,
            winter_immunity: false,
        }
    }
}

pub fn bonsai_stage_name(stage: u32) -> &'static str {
    match stage {
        1 => "破土幼苗",
        2 => "青松初成",
        3 => "盘根迎客",
        4 => "苍劲翠枝",
        5 => "岁寒松竹",
        6 => "云雾奇石",
        7 => "悬崖古松",
        8 => "玉露青梅",
        9 => "仙风道骨",
        _ => "传世古盆",
    }
}

pub fn exp_for_next_stage(stage: u32) -> f64 {
    600.0 * 1.8_f64.powi((stage.saturating_sub(1)) as i32)
}

pub fn bonsai_nurture_cost(stage: u32) -> u64 {
    250u64.saturating_mul((stage as u64).saturating_pow(2))
}

impl BonsaiState {
    pub fn bonus_multiplier(&self) -> f64 {
        1.0 + 0.04 * (self.stage.saturating_sub(1) as f64)
    }

    fn check_stage_up(&mut self, is_winter: bool) -> bool {
        let mut staged_up = false;
        while self.stage < MAX_BONSAI_STAGE {
            let need = exp_for_next_stage(self.stage);
            if self.exp >= need {
                self.exp -= need;
                self.stage += 1;
                staged_up = true;
                if is_winter || self.stage >= 5 {
                    self.winter_immunity = true;
                }
            } else {
                break;
            }
        }
        staged_up
    }
}

pub fn advance_bonsai(state: &mut BonsaiState, dt_secs: f64, focus_pct: f64, is_winter: bool) -> bool {
    state.age_secs += dt_secs;
    if state.stage >= MAX_BONSAI_STAGE {
        return false;
    }
    let focus_mult = 1.0 + 0.5 * (focus_pct / 100.0);
    state.exp += dt_secs * 0.5 * focus_mult;
    state.check_stage_up(is_winter)
}

pub fn nurture_bonsai(state: &mut BonsaiState, is_winter: bool) -> bool {
    if state.stage >= MAX_BONSAI_STAGE {
        return false;
    }
    let need = exp_for_next_stage(state.stage);
    state.exp += need * 0.4;
    state.check_stage_up(is_winter)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BonsaiPanelDto {
    pub stage: u32,
    pub max_stage: u32,
    pub stage_name: String,
    pub progress_pct: u8,
    pub age_hours: f64,
    pub bonus_mult_pct: u32,
    pub nurture_cost: u64,
    pub winter_immunity: bool,
}

impl BonsaiState {
    pub fn to_panel(&self) -> BonsaiPanelDto {
        let need = exp_for_next_stage(self.stage);
        let pct = if self.stage >= MAX_BONSAI_STAGE {
            100
        } else {
            ((self.exp / need) * 100.0).clamp(0.0, 100.0) as u8
        };
        BonsaiPanelDto {
            stage: self.stage,
            max_stage: MAX_BONSAI_STAGE,
            stage_name: bonsai_stage_name(self.stage).to_string(),
            progress_pct: pct,
            age_hours: (self.age_secs / 3600.0 * 10.0).round() / 10.0,
            bonus_mult_pct: (self.bonus_multiplier() * 100.0).round() as u32,
            nurture_cost: bonsai_nurture_cost(self.stage),
            winter_immunity: self.winter_immunity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonsai_stages_up_and_unlocks_winter_immunity() {
        let mut bonsai = BonsaiState::default();
        assert!(!bonsai.winter_immunity);
        let up = advance_bonsai(&mut bonsai, 2000.0, 50.0, true);
        assert!(up);
        assert!(bonsai.stage >= 2);
        assert!(bonsai.winter_immunity);
    }
}
