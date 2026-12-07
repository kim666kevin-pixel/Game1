use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::wilderness_shipping_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MapProgressState {
    pub unlocked: bool,
    pub explore_pct: f64,
    pub progress_secs: f64,
    pub total_cycles: u64,
    pub pending_goods: HashMap<String, u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WildernessState {
    pub maps: HashMap<String, MapProgressState>,
    pub total_cycles: u64,
    #[serde(default)]
    pub pending_milestone_fragments: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3MapViewDto {
    pub id: String,
    pub name: String,
    pub unlocked: bool,
    pub unlock_gate: String,
    pub open_cost_town_coins: f64,
    pub explore_pct: f64,
    pub milestones_reached: u8,
    pub cycle_secs: u32,
    pub progress_pct: u8,
    pub total_cycles: u64,
    pub pending_count: u64,
    pub route_protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3WildernessPanelDto {
    pub maps: Vec<Era3MapViewDto>,
    pub total_cycles: u64,
    pub total_pending_goods: u64,
}

impl WildernessState {
    pub fn take_milestone_fragments(&mut self) -> u64 {
        let out = self.pending_milestone_fragments;
        self.pending_milestone_fragments = 0;
        out
    }

    pub fn ensure_starter_maps(&mut self) {
        for mid in ["map_01", "map_02"] {
            let entry = self.maps.entry(mid.to_string()).or_default();
            entry.unlocked = true;
        }
    }

    pub fn map_explore_pct(&self, map_id: &str) -> f64 {
        self.maps.get(map_id).map(|m| m.explore_pct).unwrap_or(0.0)
    }

    pub fn can_open_map(
        &self,
        map_id: &str,
        housing_level: u32,
        iron_tools_unlocked: bool,
        academy_level: u8,
        combat_stage_cleared: u32,
        clinic_tonics_brewed: u64,
    ) -> Result<f64, String> {
        let def = wilderness_shipping_catalog()
            .maps
            .iter()
            .find(|m| m.id == map_id)
            .ok_or_else(|| format!("未知野外地图：{map_id}"))?;
        if self.maps.get(map_id).is_some_and(|m| m.unlocked) {
            return Err(format!("野外地图「{}」已开启", def.name));
        }
        let gate_ok = match def.unlock_gate.as_str() {
            "start" => true,
            "housing_lv3" => housing_level >= 3,
            "map01_60pct" => self.map_explore_pct("map_01") >= 60.0,
            "clinic_tonic_tech" => clinic_tonics_brewed >= 1,
            "iron_tools_cap" => iron_tools_unlocked,
            "academy_arch_tech" => academy_level >= 1,
            "stage20_cold_tech" => combat_stage_cleared >= 20,
            _ => false,
        };
        if !gate_ok {
            return Err(format!(
                "开启「{}」的前置能力锁（{}）尚未达成",
                def.name, def.unlock_gate
            ));
        }
        Ok(def.open_cost_town_coins)
    }

    pub fn unlock_map(&mut self, map_id: &str) {
        let entry = self.maps.entry(map_id.to_string()).or_default();
        entry.unlocked = true;
    }

    /// Advances all unlocked maps in O(1) per map; returns clue item drops.
    pub fn step(
        &mut self,
        dt_secs: f64,
        gather_workers: u32,
        speed_mult: f64,
        active_route_maps: &[String],
    ) -> HashMap<String, u64> {
        self.ensure_starter_maps();
        let mut clue_drops: HashMap<String, u64> = HashMap::new();
        if dt_secs <= 0.0 || gather_workers == 0 {
            return clue_drops;
        }
        let cat = wilderness_shipping_catalog();
        let worker_factor = 1.0 + (gather_workers as f64) * 0.18;
        let effective_dt = dt_secs * worker_factor * speed_mult.max(0.1);

        for (map_idx, map_def) in cat.maps.iter().enumerate() {
            let Some(st) = self.maps.get_mut(&map_def.id) else {
                continue;
            };
            if !st.unlocked {
                continue;
            }
            let cycle_secs = (map_def.cycle_secs as f64).max(1.0);
            st.progress_secs += effective_dt;
            let cycles = (st.progress_secs / cycle_secs).floor() as u64;
            if cycles == 0 {
                continue;
            }
            st.progress_secs -= (cycles as f64) * cycle_secs;
            let prev_cycles = st.total_cycles;
            st.total_cycles += cycles;
            self.total_cycles += cycles;

            // Explore progress (+0.5% per cycle, capped at 100%)
            let prev_explore = st.explore_pct;
            st.explore_pct = (st.explore_pct + (cycles as f64) * 0.5).min(100.0);
            if map_idx < 6 {
                if prev_explore < 60.0 && st.explore_pct >= 60.0 {
                    self.pending_milestone_fragments += 1;
                }
                if prev_explore < 100.0 && st.explore_pct >= 100.0 {
                    self.pending_milestone_fragments += 2;
                }
            }
            let master_mult = if st.explore_pct >= 100.0 { 1.30 } else { 1.0 };
            let transport_eff = if active_route_maps.iter().any(|id| id == &map_def.id) {
                0.91 // 30% base loss * (1 - 70% reduction) = 9% loss -> 91% kept
            } else {
                0.70
            };

            let res_len = map_def.resources.len().max(1);
            let base_qty = ((cycles as f64) * transport_eff * master_mult).floor() as u64;
            let qty_total = base_qty.max(1);
            let per_item = (qty_total / (res_len as u64)).max(1);
            for (idx, res) in map_def.resources.iter().enumerate() {
                if (idx as u64) < qty_total || qty_total >= (res_len as u64) {
                    *st.pending_goods.entry(res.id.clone()).or_insert(0) += per_item;
                }
            }

            let clue_count = (st.total_cycles / 5).saturating_sub(prev_cycles / 5);
            if clue_count > 0 {
                *clue_drops.entry(map_def.clue_drop_id.clone()).or_insert(0) += clue_count;
            }
        }
        clue_drops
    }

    pub fn collect_all_pending(&mut self) -> HashMap<String, u64> {
        let mut out = HashMap::new();
        for st in self.maps.values_mut() {
            for (k, v) in st.pending_goods.drain() {
                *out.entry(k).or_insert(0) += v;
            }
        }
        out
    }

    pub fn panel_dto(&self, active_route_maps: &[String]) -> Era3WildernessPanelDto {
        let cat = wilderness_shipping_catalog();
        let mut total_pending_goods = 0_u64;
        let maps = cat
            .maps
            .iter()
            .map(|def| {
                let st = self.maps.get(&def.id);
                let unlocked = st.is_some_and(|s| s.unlocked);
                let explore_pct = st.map(|s| s.explore_pct).unwrap_or(0.0);
                let milestones_reached = ((explore_pct / 20.0).floor() as u8).min(5);
                let progress_secs = st.map(|s| s.progress_secs).unwrap_or(0.0);
                let progress_pct =
                    ((progress_secs / (def.cycle_secs as f64).max(1.0)) * 100.0).clamp(0.0, 100.0)
                        as u8;
                let pending_count: u64 = st
                    .map(|s| s.pending_goods.values().copied().sum())
                    .unwrap_or(0);
                total_pending_goods += pending_count;
                Era3MapViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    unlocked,
                    unlock_gate: def.unlock_gate.clone(),
                    open_cost_town_coins: def.open_cost_town_coins,
                    explore_pct,
                    milestones_reached,
                    cycle_secs: def.cycle_secs,
                    progress_pct,
                    total_cycles: st.map(|s| s.total_cycles).unwrap_or(0),
                    pending_count,
                    route_protected: active_route_maps.iter().any(|id| id == &def.id),
                }
            })
            .collect();
        Era3WildernessPanelDto {
            maps,
            total_cycles: self.total_cycles,
            total_pending_goods,
        }
    }
}
