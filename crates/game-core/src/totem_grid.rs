use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotemDef {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub farming_bonus: f64,
    pub fishing_bonus: f64,
    pub foraging_bonus: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TotemGridState {
    pub unlocked_totems: Vec<String>,
    pub grid: [Option<String>; 9],
}

impl Default for TotemGridState {
    fn default() -> Self {
        Self {
            unlocked_totems: Vec::new(),
            grid: Default::default(),
        }
    }
}

pub fn default_totems() -> Vec<TotemDef> {
    let raw = [
        ("sun_totem", "向阳石柱", 800, 0.10, 0.0, 0.0, "农田产速 +10%"),
        ("rain_totem", "祈雨木雕", 1_500, 0.08, 0.08, 0.0, "农田 +8%，垂钓 +8%"),
        ("earth_totem", "厚土石碑", 3_000, 0.14, 0.0, 0.05, "农田 +14%，采集 +5%"),
        ("wind_totem", "风铃木桩", 5_000, 0.06, 0.06, 0.10, "采集 +10%，农渔各 +6%"),
        ("fish_totem", "鱼跃图腾", 8_000, 0.0, 0.18, 0.0, "垂钓速度 +18%"),
        ("herb_totem", "百草神龛", 12_000, 0.06, 0.0, 0.18, "荒野采集 +18%，农田 +6%"),
        ("bee_totem", "蜂鸣木柱", 20_000, 0.16, 0.0, 0.06, "授粉共鸣：农田 +16%"),
        ("moon_totem", "望月灯笼", 32_000, 0.08, 0.14, 0.08, "夜间全能：农渔采均衡提升"),
        ("seed_totem", "丰登稻草人", 50_000, 0.22, 0.0, 0.0, "农田产速 +22%"),
        ("jade_totem", "灵玉镇石", 75_000, 0.12, 0.12, 0.12, "全领域共鸣 +12%"),
        ("tea_totem", "茶韵香炉", 95_000, 0.15, 0.05, 0.15, "茶园与药谷双增幅"),
        ("star_totem", "观星石盘", 120_000, 0.18, 0.15, 0.15, "高阶观星阵眼图腾"),
    ];
    raw.into_iter()
        .map(
            |(id, name, unlock_cost, farming_bonus, fishing_bonus, foraging_bonus, desc)| {
                TotemDef {
                    id: id.to_string(),
                    name: name.to_string(),
                    unlock_cost,
                    farming_bonus,
                    fishing_bonus,
                    foraging_bonus,
                    desc: desc.to_string(),
                }
            },
        )
        .collect()
}

#[derive(Debug, Clone)]
pub struct TotemGridBonus {
    pub farming_mult: f64,
    pub fishing_mult: f64,
    pub foraging_mult: f64,
    pub synergy_pairs: u32,
    pub bagua_resonance: bool,
}

pub fn evaluate_grid(state: &TotemGridState, defs: &[TotemDef]) -> TotemGridBonus {
    let mut farm_raw = 0.0;
    let mut fish_raw = 0.0;
    let mut forage_raw = 0.0;

    for slot in &state.grid {
        if let Some(tid) = slot {
            if let Some(def) = defs.iter().find(|d| &d.id == tid) {
                farm_raw += def.farming_bonus;
                fish_raw += def.fishing_bonus;
                forage_raw += def.foraging_bonus;
            }
        }
    }

    let mut synergy_pairs = 0u32;
    let edges = [
        (0usize, 1usize), (1, 2), (3, 4), (4, 5), (6, 7), (7, 8),
        (0, 3), (3, 6), (1, 4), (4, 7), (2, 5), (5, 8),
    ];
    for (a, b) in edges {
        if let (Some(ta), Some(tb)) = (&state.grid[a], &state.grid[b]) {
            if ta != tb {
                synergy_pairs += 1;
            }
        }
    }

    // 《九宫八卦田》: center (4) + 4 distinct orthogonal neighbors (1, 3, 5, 7)
    let bagua_resonance = match (
        &state.grid[4],
        &state.grid[1],
        &state.grid[3],
        &state.grid[5],
        &state.grid[7],
    ) {
        (Some(_), Some(n1), Some(n2), Some(n3), Some(n4)) => {
            let distinct: HashSet<&str> = [n1.as_str(), n2.as_str(), n3.as_str(), n4.as_str()]
                .into_iter()
                .collect();
            distinct.len() == 4
        }
        _ => false,
    };

    let synergy_bonus = (synergy_pairs as f64) * 0.06 + if bagua_resonance { 0.25 } else { 0.0 };
    TotemGridBonus {
        farming_mult: 1.0 + softcap(farm_raw + synergy_bonus, 0.85, 0.6),
        fishing_mult: 1.0 + softcap(fish_raw + synergy_bonus * 0.6, 0.70, 0.6),
        foraging_mult: 1.0 + softcap(forage_raw + synergy_bonus * 0.6, 0.70, 0.6),
        synergy_pairs,
        bagua_resonance,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotemDefViewDto {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub desc: String,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotemSlotViewDto {
    pub slot: u8,
    pub totem_id: Option<String>,
    pub totem_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotemGridPanelDto {
    pub farming_bonus_pct: u32,
    pub synergy_pairs: u32,
    pub bagua_resonance: bool,
    pub totems: Vec<TotemDefViewDto>,
    pub slots: Vec<TotemSlotViewDto>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totem_grid_evaluates_synergy_and_bagua_resonance() {
        let defs = default_totems();
        assert_eq!(defs.len(), 12);

        let mut state = TotemGridState::default();
        state.grid[4] = Some("seed_totem".into());
        state.grid[1] = Some("sun_totem".into());
        state.grid[3] = Some("rain_totem".into());
        state.grid[5] = Some("earth_totem".into());
        state.grid[7] = Some("wind_totem".into());

        let bonus = evaluate_grid(&state, &defs);
        assert_eq!(bonus.synergy_pairs, 4);
        assert!(bonus.bagua_resonance);
        assert!(bonus.farming_mult > 1.5);
    }
}
