use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const MAX_COMPANION_LEVEL: u32 = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanionDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub unlock_cost: u64,
    pub fetch_interval_secs: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CompanionProgress {
    pub id: String,
    pub unlocked: bool,
    pub level: u32,
    pub fetch_progress_secs: f64,
    pub total_fetches: u64,
}

impl Default for CompanionProgress {
    fn default() -> Self {
        Self {
            id: "farm_dog".to_string(),
            unlocked: false,
            level: 1,
            fetch_progress_secs: 0.0,
            total_fetches: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CompanionsState {
    pub companions: Vec<CompanionProgress>,
}

impl Default for CompanionsState {
    fn default() -> Self {
        Self {
            companions: vec![
                CompanionProgress { id: "farm_dog".into(), unlocked: false, level: 1, fetch_progress_secs: 0.0, total_fetches: 0 },
                CompanionProgress { id: "barn_cat".into(), unlocked: false, level: 1, fetch_progress_secs: 0.0, total_fetches: 0 },
                CompanionProgress { id: "crane".into(), unlocked: false, level: 1, fetch_progress_secs: 0.0, total_fetches: 0 },
            ],
        }
    }
}

pub fn default_companions() -> Vec<CompanionDef> {
    vec![
        CompanionDef {
            id: "farm_dog".into(),
            name: "大黄（田园土狗）".into(),
            role: "巡田寻宝".into(),
            unlock_cost: 500,
            fetch_interval_secs: 180.0,
            desc: "定时巡田衔回山货奇物或铜钱；喂养升级可加快荒野采集与寻宝频率".into(),
        },
        CompanionDef {
            id: "barn_cat".into(),
            name: "狸花（护仓狸猫）".into(),
            role: "垂钓护仓".into(),
            unlock_cost: 3_000,
            fetch_interval_secs: 240.0,
            desc: "守护粮仓并伴随溪畔垂钓，提升垂钓产速，并定时衔回水产或奇物".into(),
        },
        CompanionDef {
            id: "crane".into(),
            name: "白鹭（溪畔灵禽）".into(),
            role: "生态共鸣".into(),
            unlock_cost: 15_000,
            fetch_interval_secs: 300.0,
            desc: "盘旋农田上空，显著提升农田综合产速，并衔回稀有草药或奇石".into(),
        },
    ]
}

pub fn companion_feed_cost(level: u32) -> u64 {
    120u64.saturating_mul((level as u64).saturating_pow(2))
}

impl CompanionsState {
    pub fn ensure_all(&mut self) {
        for def in default_companions() {
            if !self.companions.iter().any(|c| c.id == def.id) {
                self.companions.push(CompanionProgress {
                    id: def.id,
                    unlocked: false,
                    level: 1,
                    fetch_progress_secs: 0.0,
                    total_fetches: 0,
                });
            }
        }
    }

    fn level_of(&self, id: &str) -> Option<u32> {
        self.companions
            .iter()
            .find(|c| c.id == id && c.unlocked)
            .map(|c| c.level)
    }

    pub fn farming_multiplier(&self) -> f64 {
        let base = self.level_of("crane").map(|lv| 0.12 + 0.03 * lv as f64).unwrap_or(0.0);
        1.0 + softcap(base, 0.50, 0.65)
    }

    pub fn fishing_multiplier(&self) -> f64 {
        let base = self.level_of("barn_cat").map(|lv| 0.12 + 0.03 * lv as f64).unwrap_or(0.0);
        1.0 + softcap(base, 0.50, 0.65)
    }

    pub fn foraging_multiplier(&self) -> f64 {
        let base = self.level_of("farm_dog").map(|lv| 0.12 + 0.03 * lv as f64).unwrap_or(0.0);
        1.0 + softcap(base, 0.50, 0.65)
    }
}

#[derive(Debug, Clone)]
pub struct CompanionFetch {
    pub companion_name: String,
    pub item_id: String,
    pub item_name: String,
    pub coins_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanionViewDto {
    pub id: String,
    pub name: String,
    pub role: String,
    pub desc: String,
    pub unlocked: bool,
    pub unlock_cost: u64,
    pub level: u32,
    pub max_level: u32,
    pub feed_cost: u64,
    pub fetch_progress_pct: u8,
    pub total_fetches: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanionsPanelDto {
    pub farming_bonus_pct: u32,
    pub fishing_bonus_pct: u32,
    pub foraging_bonus_pct: u32,
    pub companions: Vec<CompanionViewDto>,
}

pub fn advance_companions(
    state: &mut CompanionsState,
    defs: &[CompanionDef],
    focus_pct: f64,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Vec<CompanionFetch> {
    let focus_mult = 1.0 + 0.5 * (focus_pct / 100.0);
    let mut fetches = Vec::new();
    let pool = [
        ("wild_berry", "野莓", 25.0),
        ("wood_ear", "黑木耳", 35.0),
        ("ore_shard", "矿屑", 40.0),
        ("odd_stone", "奇石", 65.0),
        ("wild_mushroom", "野生菌菇", 55.0),
    ];

    for prog in &mut state.companions {
        if !prog.unlocked {
            continue;
        }
        let Some(def) = defs.iter().find(|d| d.id == prog.id) else {
            continue;
        };
        let lv_speed = 1.0 + 0.05 * (prog.level.saturating_sub(1) as f64);
        prog.fetch_progress_secs += dt_secs * focus_mult * lv_speed;

        while prog.fetch_progress_secs >= def.fetch_interval_secs {
            prog.fetch_progress_secs -= def.fetch_interval_secs;
            prog.total_fetches += 1;
            let idx = (rng.next_u32() as usize) % pool.len();
            let (item_id, item_name, base_coins) = pool[idx];
            fetches.push(CompanionFetch {
                companion_name: def.name.clone(),
                item_id: item_id.to_string(),
                item_name: item_name.to_string(),
                coins_bonus: base_coins * (prog.level as f64),
            });
        }
    }

    fetches
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn companion_multipliers_and_fetches_work() {
        let mut state = CompanionsState::default();
        state.companions[0].unlocked = true;
        state.companions[2].unlocked = true;
        state.companions[2].level = 5;

        assert!(state.foraging_multiplier() > 1.0);
        assert!(state.farming_multiplier() > 1.2);

        let defs = default_companions();
        let mut rng = ChaCha8Rng::from_seed([4u8; 32]);
        let fetches = advance_companions(&mut state, &defs, 100.0, 300.0, &mut rng);
        assert!(!fetches.is_empty());
    }
}
