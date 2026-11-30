use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const MAX_BONSAI_STAGE: u32 = 10;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BonsaiSlot {
    pub id: String,
    pub name: String,
    pub stage: u32,
    pub exp: f64,
    pub age_secs: f64,
}

impl Default for BonsaiSlot {
    fn default() -> Self {
        Self {
            id: "pine".to_string(),
            name: "迎客青松".to_string(),
            stage: 1,
            exp: 0.0,
            age_secs: 0.0,
        }
    }
}

pub fn default_bonsai_slots() -> Vec<BonsaiSlot> {
    vec![
        BonsaiSlot {
            id: "pine".into(),
            name: "迎客青松".into(),
            stage: 1,
            exp: 0.0,
            age_secs: 0.0,
        },
        BonsaiSlot {
            id: "plum".into(),
            name: "岁寒古梅".into(),
            stage: 1,
            exp: 0.0,
            age_secs: 0.0,
        },
        BonsaiSlot {
            id: "bamboo".into(),
            name: "翠影湘竹".into(),
            stage: 1,
            exp: 0.0,
            age_secs: 0.0,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BonsaiState {
    pub stage: u32,
    pub exp: f64,
    pub age_secs: f64,
    pub winter_immunity: bool,
    pub slots: Vec<BonsaiSlot>,
}

impl Default for BonsaiState {
    fn default() -> Self {
        Self {
            stage: 1,
            exp: 0.0,
            age_secs: 0.0,
            winter_immunity: false,
            slots: default_bonsai_slots(),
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

pub fn bonsai_nurture_cost(_stage: u32) -> u64 {
    // Pure companionship system: no copper coin shortcut.
    0
}

impl BonsaiState {
    pub fn ensure_slots(&mut self) {
        if self.slots.is_empty() {
            let mut defaults = default_bonsai_slots();
            defaults[0].stage = self.stage.max(1);
            defaults[0].exp = self.exp;
            defaults[0].age_secs = self.age_secs;
            self.slots = defaults;
        } else {
            for def in default_bonsai_slots() {
                if !self.slots.iter().any(|s| s.id == def.id) {
                    self.slots.push(def);
                }
            }
        }
    }

    pub fn bonus_multiplier(&self) -> f64 {
        if self.slots.is_empty() {
            return 1.0 + 0.04 * (self.stage.saturating_sub(1) as f64);
        }
        let raw: f64 = self
            .slots
            .iter()
            .map(|s| 0.03 * (s.stage.saturating_sub(1) as f64))
            .sum();
        1.0 + softcap(raw, 0.45, 0.65)
    }

    fn check_stage_up(&mut self, is_winter: bool) -> bool {
        self.ensure_slots();
        let mut staged_up = false;
        for slot in &mut self.slots {
            while slot.stage < MAX_BONSAI_STAGE {
                let need = exp_for_next_stage(slot.stage);
                if slot.exp >= need {
                    slot.exp -= need;
                    slot.stage += 1;
                    staged_up = true;
                    if is_winter || slot.stage >= 5 {
                        self.winter_immunity = true;
                    }
                } else {
                    break;
                }
            }
        }
        if let Some(first) = self.slots.first() {
            self.stage = self.slots.iter().map(|s| s.stage).max().unwrap_or(first.stage);
            self.exp = first.exp;
            self.age_secs = first.age_secs;
        }
        staged_up
    }
}

pub fn advance_bonsai(state: &mut BonsaiState, dt_secs: f64, focus_pct: f64, is_winter: bool) -> bool {
    state.ensure_slots();
    state.age_secs += dt_secs;
    let focus_mult = 1.0 + 0.5 * (focus_pct / 100.0);
    for (idx, slot) in state.slots.iter_mut().enumerate() {
        slot.age_secs += dt_secs;
        if slot.stage < MAX_BONSAI_STAGE {
            let slot_rate = if idx == 0 { 0.5 } else { 0.35 };
            slot.exp += dt_secs * slot_rate * focus_mult;
        }
    }
    state.check_stage_up(is_winter)
}

pub fn nurture_bonsai(state: &mut BonsaiState, is_winter: bool) -> bool {
    state.ensure_slots();
    // Free companionship interaction (dusting/admiring), gives gentle exp without coin cost.
    for slot in &mut state.slots {
        if slot.stage < MAX_BONSAI_STAGE {
            let need = exp_for_next_stage(slot.stage);
            slot.exp += need * 0.15;
        }
    }
    state.check_stage_up(is_winter)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BonsaiSlotViewDto {
    pub id: String,
    pub name: String,
    pub stage: u32,
    pub max_stage: u32,
    pub stage_name: String,
    pub progress_pct: u8,
    pub age_hours: f64,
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
    pub slots: Vec<BonsaiSlotViewDto>,
}

impl BonsaiState {
    pub fn to_panel(&self) -> BonsaiPanelDto {
        let slots: Vec<BonsaiSlotViewDto> = if self.slots.is_empty() {
            default_bonsai_slots()
                .into_iter()
                .map(|s| BonsaiSlotViewDto {
                    id: s.id,
                    name: s.name,
                    stage: 1,
                    max_stage: MAX_BONSAI_STAGE,
                    stage_name: bonsai_stage_name(1).to_string(),
                    progress_pct: 0,
                    age_hours: 0.0,
                })
                .collect()
        } else {
            self.slots
                .iter()
                .map(|s| {
                    let need = exp_for_next_stage(s.stage);
                    let pct = if s.stage >= MAX_BONSAI_STAGE {
                        100
                    } else {
                        ((s.exp / need) * 100.0).clamp(0.0, 100.0) as u8
                    };
                    BonsaiSlotViewDto {
                        id: s.id.clone(),
                        name: s.name.clone(),
                        stage: s.stage,
                        max_stage: MAX_BONSAI_STAGE,
                        stage_name: bonsai_stage_name(s.stage).to_string(),
                        progress_pct: pct,
                        age_hours: (s.age_secs / 3600.0 * 10.0).round() / 10.0,
                    }
                })
                .collect()
        };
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
            slots,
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
