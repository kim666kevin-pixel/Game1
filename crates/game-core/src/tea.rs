use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const TEA_DRY_DURATION_SECS: f64 = 300.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeaDef {
    pub id: String,
    pub name: String,
    pub cost: u64,
    pub duration_secs: f64,
    pub farming_mult: f64,
    pub fishing_mult: f64,
    pub foraging_mult: f64,
    pub offline_flux_mult: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ActiveTeaDrying {
    pub tea_id: String,
    pub elapsed_secs: f64,
    pub duration_secs: f64,
}

impl Default for ActiveTeaDrying {
    fn default() -> Self {
        Self {
            tea_id: "green_tea".to_string(),
            elapsed_secs: 0.0,
            duration_secs: TEA_DRY_DURATION_SECS,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TeaState {
    pub active_tea_id: Option<String>,
    pub remaining_secs: f64,
    pub second_tea_id: Option<String>,
    pub second_remaining_secs: f64,
    pub last_brewed_tea_id: Option<String>,
    pub total_brewed: u64,
    pub discovered_teas: Vec<String>,
    pub auto_refill: bool,
    pub drying: Option<ActiveTeaDrying>,
    pub dried_stock: HashMap<String, u32>,
}

/// 16 Era 1 herbal & dried teas.
pub fn default_teas() -> Vec<TeaDef> {
    let raw = [
        ("green_tea", "清心绿茶", 80, 1800.0, 1.15, 1.0, 1.0, 1.0, "30m 农田产速 +15%"),
        ("mint_tea", "薄荷提神茶", 150, 1800.0, 1.18, 1.10, 1.0, 1.0, "30m 农田 +18%，垂钓 +10%"),
        ("chrysanthemum_tea", "野菊明目茶", 240, 2400.0, 1.15, 1.15, 1.10, 1.0, "40m 农渔采均衡提升"),
        ("honeysuckle_dew", "金银花露", 400, 2400.0, 1.22, 1.0, 1.15, 1.0, "40m 农田 +22%，采集 +15%"),
        ("goji_tea", "枸杞养生茶", 650, 3600.0, 1.25, 1.15, 1.0, 1.0, "1h 农田 +25%，垂钓 +15%"),
        ("ginger_tea", "生姜驱寒茶", 900, 3600.0, 1.28, 1.0, 1.15, 1.0, "1h 农田 +28%，耐寒御风"),
        ("hawthorn_tea", "山楂消食茶", 1_400, 3600.0, 1.20, 1.20, 1.20, 1.0, "1h 全产线 +20%"),
        ("bamboo_leaf_tea", "竹叶青露", 2_200, 3600.0, 1.15, 1.30, 1.15, 1.0, "1h 垂钓 +30%，农采 +15%"),
        ("astragalus_tea", "黄芪元气茶", 3_500, 5400.0, 1.35, 1.15, 1.15, 1.0, "1.5h 农田 +35%"),
        ("angelica_tea", "当归暖身茶", 5_500, 5400.0, 1.30, 1.25, 1.25, 1.0, "1.5h 农田 +30%，渔采 +25%"),
        ("pine_needle_tea", "松针清韵茶", 8_000, 7200.0, 1.25, 1.25, 1.35, 1.0, "2h 采集 +35%，农渔 +25%"),
        ("lingzhi_tea", "灵芝仙草茶", 15_000, 7200.0, 1.45, 1.30, 1.30, 1.0, "2h 农田 +45%，渔采 +30%"),
        ("osmanthus_honey_tea", "桂花蜜茶", 22_000, 7200.0, 1.50, 1.25, 1.25, 1.0, "2h 农田 +50%"),
        ("barley_tea", "焦糖麦芽茶", 30_000, 7200.0, 1.40, 1.40, 1.40, 1.0, "2h 全产线 +40%"),
        ("calm_offline_tea", "安神离线茶", 1_200, 28_800.0, 1.12, 1.12, 1.12, 1.35, "8h 离线时间沙漏积攒 +35%（下班专用）"),
        ("harvest_blessing_tea", "丰收瑞露茶", 60_000, 10_800.0, 1.65, 1.50, 1.50, 1.20, "3h 农田 +65%，渔采 +50%，沙漏 +20%"),
    ];
    raw.into_iter()
        .map(
            |(
                id,
                name,
                cost,
                duration_secs,
                farming_mult,
                fishing_mult,
                foraging_mult,
                offline_flux_mult,
                desc,
            )| TeaDef {
                id: id.to_string(),
                name: name.to_string(),
                cost,
                duration_secs,
                farming_mult,
                fishing_mult,
                foraging_mult,
                offline_flux_mult,
                desc: desc.to_string(),
            },
        )
        .collect()
}

pub fn advance_tea(state: &mut TeaState, dt_secs: f64) -> Vec<String> {
    let mut expired_for_refill = Vec::new();
    if state.remaining_secs > 0.0 {
        state.remaining_secs = (state.remaining_secs - dt_secs).max(0.0);
        if state.remaining_secs <= 0.0 {
            if let Some(tid) = state.active_tea_id.take() {
                if state.auto_refill {
                    expired_for_refill.push(tid);
                }
            }
        }
    }
    if state.second_remaining_secs > 0.0 {
        state.second_remaining_secs = (state.second_remaining_secs - dt_secs).max(0.0);
        if state.second_remaining_secs <= 0.0 {
            if let Some(tid) = state.second_tea_id.take() {
                if state.auto_refill {
                    expired_for_refill.push(tid);
                }
            }
        }
    }
    if let Some(mut dry) = state.drying.take() {
        dry.elapsed_secs += dt_secs;
        if dry.elapsed_secs >= dry.duration_secs {
            let entry = state.dried_stock.entry(dry.tea_id).or_insert(0);
            *entry = entry.saturating_add(1);
        } else {
            state.drying = Some(dry);
        }
    }
    expired_for_refill
}

pub fn active_tea_multipliers(state: &TeaState, teas: &[TeaDef]) -> (f64, f64, f64, f64) {
    let mut farm_bonus = 0.0;
    let mut fish_bonus = 0.0;
    let mut forage_bonus = 0.0;
    let mut flux_bonus = 0.0;

    for (id_opt, rem) in [
        (&state.active_tea_id, state.remaining_secs),
        (&state.second_tea_id, state.second_remaining_secs),
    ] {
        if rem > 0.0 {
            if let Some(tid) = id_opt.as_ref() {
                if let Some(t) = teas.iter().find(|t| &t.id == tid) {
                    farm_bonus += (t.farming_mult - 1.0).max(0.0);
                    fish_bonus += (t.fishing_mult - 1.0).max(0.0);
                    forage_bonus += (t.foraging_mult - 1.0).max(0.0);
                    flux_bonus += (t.offline_flux_mult - 1.0).max(0.0);
                }
            }
        }
    }
    (
        1.0 + softcap(farm_bonus, 0.70, 0.60),
        1.0 + softcap(fish_bonus, 0.60, 0.60),
        1.0 + softcap(forage_bonus, 0.60, 0.60),
        1.0 + softcap(flux_bonus, 0.50, 0.60),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeaItemViewDto {
    pub id: String,
    pub name: String,
    pub cost: u64,
    pub duration_mins: u32,
    pub desc: String,
    pub active: bool,
    pub discovered: bool,
    pub dried_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeaPanelDto {
    pub active_tea_name: Option<String>,
    pub remaining_secs: u32,
    pub second_tea_name: Option<String>,
    pub second_remaining_secs: u32,
    pub auto_refill: bool,
    pub drying_tea_name: Option<String>,
    pub drying_progress_pct: u8,
    pub total_brewed: u64,
    pub discovered_count: usize,
    pub total_count: usize,
    pub teas: Vec<TeaItemViewDto>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tea_catalog_has_16_entries_and_calm_tea_boosts_offline_flux() {
        let teas = default_teas();
        assert_eq!(teas.len(), 16);

        let mut state = TeaState {
            active_tea_id: Some("calm_offline_tea".into()),
            remaining_secs: 28_800.0,
            second_tea_id: Some("green_tea".into()),
            second_remaining_secs: 1_800.0,
            last_brewed_tea_id: Some("calm_offline_tea".into()),
            total_brewed: 2,
            discovered_teas: vec!["calm_offline_tea".into(), "green_tea".into()],
            auto_refill: true,
            drying: Some(ActiveTeaDrying {
                tea_id: "green_tea".into(),
                elapsed_secs: 0.0,
                duration_secs: 300.0,
            }),
            dried_stock: HashMap::new(),
        };
        let (farm, _, _, flux) = active_tea_multipliers(&state, &teas);
        assert!(farm > 1.25);
        assert!((flux - 1.35).abs() < 1e-6);

        let expired = advance_tea(&mut state, 30_000.0);
        assert!(state.active_tea_id.is_none());
        assert!(state.second_tea_id.is_none());
        assert_eq!(expired.len(), 2);
        assert_eq!(state.dried_stock.get("green_tea").copied(), Some(1));
    }
}
