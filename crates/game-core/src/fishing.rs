use std::collections::HashSet;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishingSpotDef {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub cast_secs: f64,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishDef {
    pub id: String,
    pub name: String,
    pub spot_id: String,
    pub weight: u32,
    pub value: f64,
    pub is_bottle: bool,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FishingState {
    pub active_spot_id: String,
    pub unlocked_spots: Vec<String>,
    pub cast_progress_secs: f64,
    pub bottle_count: u32,
    pub total_catches: u64,
    pub discovered_fish: Vec<String>,
}

impl Default for FishingState {
    fn default() -> Self {
        Self {
            active_spot_id: "creek".to_string(),
            unlocked_spots: vec!["creek".to_string()],
            cast_progress_secs: 0.0,
            bottle_count: 0,
            total_catches: 0,
            discovered_fish: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FishCatch {
    pub fish_id: String,
    pub fish_name: String,
    pub value: f64,
    pub is_bottle: bool,
    pub newly_discovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishingSpotViewDto {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub cast_secs: f64,
    pub unlocked: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishingPanelDto {
    pub active_spot_id: String,
    pub cast_progress_pct: u8,
    pub bottle_count: u32,
    pub total_catches: u64,
    pub discovered_count: usize,
    pub total_fish_count: usize,
    pub spots: Vec<FishingSpotViewDto>,
}

pub fn default_spots() -> Vec<FishingSpotDef> {
    vec![
        FishingSpotDef { id: "creek".into(), name: "浅滩小溪".into(), unlock_cost: 0, cast_secs: 45.0, asset_key: "fishing/spot_creek".into() },
        FishingSpotDef { id: "reed_pond".into(), name: "芦苇浅塘".into(), unlock_cost: 12_000, cast_secs: 75.0, asset_key: "fishing/spot_reed_pond".into() },
        FishingSpotDef { id: "deep_pool".into(), name: "柳荫深潭".into(), unlock_cost: 250_000, cast_secs: 120.0, asset_key: "fishing/spot_deep_pool".into() },
    ]
}

pub fn default_fish() -> Vec<FishDef> {
    vec![
        FishDef { id: "crucian".into(), name: "鲫鱼".into(), spot_id: "creek".into(), weight: 35, value: 3.0, is_bottle: false, asset_key: "fishing/fish_crucian".into() },
        FishDef { id: "chub".into(), name: "溪哥".into(), spot_id: "creek".into(), weight: 30, value: 4.0, is_bottle: false, asset_key: "fishing/fish_chub".into() },
        FishDef { id: "river_shrimp".into(), name: "河虾".into(), spot_id: "creek".into(), weight: 18, value: 6.0, is_bottle: false, asset_key: "fishing/fish_shrimp".into() },
        FishDef { id: "river_mussel".into(), name: "河蚌".into(), spot_id: "creek".into(), weight: 10, value: 8.0, is_bottle: false, asset_key: "fishing/fish_mussel".into() },
        FishDef { id: "loach".into(), name: "花泥鳅".into(), spot_id: "creek".into(), weight: 5, value: 10.0, is_bottle: false, asset_key: "fishing/fish_loach".into() },
        FishDef { id: "creek_bottle".into(), name: "溪流漂流瓶".into(), spot_id: "creek".into(), weight: 2, value: 8.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        FishDef { id: "carp".into(), name: "鲤鱼".into(), spot_id: "reed_pond".into(), weight: 32, value: 15.0, is_bottle: false, asset_key: "fishing/fish_carp".into() },
        FishDef { id: "hairy_crab".into(), name: "大闸蟹".into(), spot_id: "reed_pond".into(), weight: 24, value: 25.0, is_bottle: false, asset_key: "fishing/fish_crab".into() },
        FishDef { id: "pond_snail".into(), name: "田螺".into(), spot_id: "reed_pond".into(), weight: 20, value: 18.0, is_bottle: false, asset_key: "fishing/fish_snail".into() },
        FishDef { id: "grass_carp".into(), name: "草鱼".into(), spot_id: "reed_pond".into(), weight: 12, value: 32.0, is_bottle: false, asset_key: "fishing/fish_grass_carp".into() },
        FishDef { id: "old_wood_box".into(), name: "水底旧木箱".into(), spot_id: "reed_pond".into(), weight: 7, value: 55.0, is_bottle: false, asset_key: "fishing/curio_wood_box".into() },
        FishDef { id: "pond_bottle".into(), name: "芦塘漂流瓶".into(), spot_id: "reed_pond".into(), weight: 5, value: 25.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        FishDef { id: "mandarin_fish".into(), name: "鳜鱼".into(), spot_id: "deep_pool".into(), weight: 30, value: 80.0, is_bottle: false, asset_key: "fishing/fish_mandarin".into() },
        FishDef { id: "snakehead".into(), name: "黑鱼".into(), spot_id: "deep_pool".into(), weight: 25, value: 110.0, is_bottle: false, asset_key: "fishing/fish_snakehead".into() },
        FishDef { id: "pearl_mussel".into(), name: "珍珠蚌".into(), spot_id: "deep_pool".into(), weight: 18, value: 160.0, is_bottle: false, asset_key: "fishing/curio_pearl_mussel".into() },
        FishDef { id: "century_turtle".into(), name: "百年老龟".into(), spot_id: "deep_pool".into(), weight: 12, value: 240.0, is_bottle: false, asset_key: "fishing/curio_turtle".into() },
        FishDef { id: "jade_stone".into(), name: "天然玉髓石".into(), spot_id: "deep_pool".into(), weight: 8, value: 320.0, is_bottle: false, asset_key: "fishing/curio_jade".into() },
        FishDef { id: "deep_bottle".into(), name: "深潭漂流瓶".into(), spot_id: "deep_pool".into(), weight: 7, value: 120.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },
    ]
}

pub fn advance_fishing(
    state: &mut FishingState,
    spots: &[FishingSpotDef],
    fish: &[FishDef],
    speed_mult: f64,
    focus_pct: f64,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Vec<FishCatch> {
    let Some(spot) = spots.iter().find(|s| s.id == state.active_spot_id) else {
        return Vec::new();
    };
    let pool: Vec<&FishDef> = fish.iter().filter(|f| f.spot_id == spot.id).collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let focus_bonus = 1.0 + 0.5 * (focus_pct / 100.0);
    let capped_speed = softcap(speed_mult, 2.5, 0.5);
    state.cast_progress_secs += dt_secs * capped_speed * focus_bonus;

    let mut catches = Vec::new();
    let total_weight: u32 = pool.iter().map(|f| f.weight).sum();
    let mut known: HashSet<String> = state.discovered_fish.iter().cloned().collect();

    while state.cast_progress_secs >= spot.cast_secs {
        state.cast_progress_secs -= spot.cast_secs;
        state.total_catches += 1;

        let mut roll = (rng.next_u32() % total_weight.max(1)) + 1;
        let mut chosen = pool[0];
        for f in &pool {
            if roll <= f.weight {
                chosen = f;
                break;
            }
            roll -= f.weight;
        }

        if chosen.is_bottle {
            state.bottle_count = state.bottle_count.saturating_add(1);
        }
        let newly_discovered = known.insert(chosen.id.clone());
        if newly_discovered {
            state.discovered_fish.push(chosen.id.clone());
        }
        catches.push(FishCatch {
            fish_id: chosen.id.clone(),
            fish_name: chosen.name.clone(),
            value: chosen.value,
            is_bottle: chosen.is_bottle,
            newly_discovered,
        });
    }

    catches
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn auto_fishing_catches_and_discovers_fish() {
        let mut state = FishingState::default();
        let spots = default_spots();
        let fish = default_fish();
        let mut rng = ChaCha8Rng::from_seed([3u8; 32]);

        let catches = advance_fishing(&mut state, &spots, &fish, 1.0, 50.0, 120.0, &mut rng);
        assert!(!catches.is_empty());
        assert_eq!(state.total_catches as usize, catches.len());
        assert!(!state.discovered_fish.is_empty());
    }
}
