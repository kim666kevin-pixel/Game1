use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::metallurgy_hydro_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HydroFacilityState {
    pub facility_id: String,
    pub count: u32,
    pub priority: u8,
    pub load_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HydroState {
    pub facilities: HashMap<String, HydroFacilityState>,
    pub flywheel_stored_kwh: f64,
    pub flywheel_max_kwh: f64,
    pub current_season: String,
    pub effective_output_kw: u32,
    pub total_demand_kw: u32,
    pub drought_trial_cleared: bool,
    pub water_spirit_set_active: bool,
}

impl Default for HydroState {
    fn default() -> Self {
        Self {
            facilities: HashMap::new(),
            flywheel_stored_kwh: 0.0,
            flywheel_max_kwh: 0.0,
            current_season: "spring".to_string(),
            effective_output_kw: 0,
            total_demand_kw: 0,
            drought_trial_cleared: false,
            water_spirit_set_active: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3HydroFacilityDto {
    pub id: String,
    pub name: String,
    pub count: u32,
    pub priority: u8,
    pub load_pct: u8,
    pub kw_output: u32,
    pub kw_demand: u32,
    pub next_cost_town_coins: f64,
    pub is_dam: bool,
    pub is_flywheel: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3HydroPanelDto {
    pub current_season: String,
    pub effective_output_kw: u32,
    pub total_demand_kw: u32,
    pub flywheel_stored_kwh: f64,
    pub flywheel_max_kwh: f64,
    pub drought_trial_cleared: bool,
    pub water_spirit_set_active: bool,
    pub facilities: Vec<Era3HydroFacilityDto>,
}

impl HydroState {
    pub fn build_cost(
        &self,
        facility_id: &str,
        dam_flywheel_unlocked: bool,
    ) -> Result<f64, String> {
        let def = metallurgy_hydro_catalog()
            .hydro_facilities
            .iter()
            .find(|f| f.id == facility_id)
            .ok_or_else(|| format!("未知水力设施：{facility_id}"))?;
        if (def.is_dam || def.is_flywheel) && !dam_flywheel_unlocked {
            return Err(format!(
                "建造「{}」需先达成蓄水坝与飞轮能力锁（总输出 ≥300kW 且科技 ≥15 且新增通宝 ≥180k）",
                def.name
            ));
        }
        let count = self.facilities.get(facility_id).map(|f| f.count).unwrap_or(0);
        Ok((def.cost_town_coins * 1.35_f64.powi(count as i32)).round())
    }

    pub fn add_facility(&mut self, facility_id: &str) {
        let default_pri = metallurgy_hydro_catalog()
            .hydro_facilities
            .iter()
            .find(|f| f.id == facility_id)
            .map(|f| f.default_priority)
            .unwrap_or(3);
        let entry = self
            .facilities
            .entry(facility_id.to_string())
            .or_insert_with(|| HydroFacilityState {
                facility_id: facility_id.to_string(),
                count: 0,
                priority: default_pri,
                load_pct: 100,
            });
        entry.count += 1;
        entry.load_pct = 100;
    }

    pub fn set_priority(&mut self, facility_id: &str, priority: u8) -> Result<(), String> {
        let st = self
            .facilities
            .get_mut(facility_id)
            .ok_or_else(|| format!("尚未建造水力设施「{facility_id}」"))?;
        st.priority = priority.clamp(1, 5);
        Ok(())
    }

    /// Evaluates hydro network with seasonal curves, dams, 72h flywheel buffering, and priority load shedding.
    pub fn step(&mut self, dt_secs: f64, season: &str, maintenance_workers: u32) -> f64 {
        self.current_season = season.to_string();
        let cat = metallurgy_hydro_catalog();

        let total_facilities: u32 = self.facilities.values().map(|f| f.count).sum();
        if total_facilities == 0 {
            self.effective_output_kw = 0;
            self.total_demand_kw = 0;
            self.flywheel_max_kwh = 0.0;
            return 1.0;
        }

        let mut season_mult = cat
            .seasonal_hydro_multipliers
            .get(season)
            .copied()
            .unwrap_or(1.0);
        let dam_count: u32 = cat
            .hydro_facilities
            .iter()
            .filter(|d| d.is_dam)
            .map(|d| self.facilities.get(&d.id).map(|s| s.count).unwrap_or(0))
            .sum();
        if season == "winter" {
            if self.water_spirit_set_active {
                season_mult = 1.0;
            } else {
                if self.drought_trial_cleared || dam_count > 0 {
                    season_mult = season_mult.max(0.80);
                }
                season_mult = (season_mult + (dam_count as f64) * 0.20).min(1.0);
            }
        }

        let required_maint = (total_facilities / 3).max(1);
        let maint_factor = if maintenance_workers >= required_maint {
            1.0
        } else {
            ((maintenance_workers as f64) / (required_maint as f64)).max(0.50)
        };

        let mut base_output_kw = 0.0;
        let mut flywheel_kw = 0.0;
        let mut total_demand_kw = 0_u32;
        let mut consumers: Vec<(String, u8, u32)> = Vec::new();

        for def in &cat.hydro_facilities {
            let Some(st) = self.facilities.get(&def.id) else {
                continue;
            };
            if st.count == 0 {
                continue;
            }
            if def.is_flywheel {
                flywheel_kw += (def.kw_output * st.count) as f64;
            } else if def.kw_output > 0 {
                base_output_kw += (def.kw_output * st.count) as f64;
            }
            if def.kw_demand > 0 {
                let demand = def.kw_demand * st.count;
                total_demand_kw += demand;
                consumers.push((def.id.clone(), st.priority, demand));
            }
        }

        let effective_output = base_output_kw * season_mult * maint_factor;
        self.flywheel_max_kwh = flywheel_kw * 72.0;
        self.flywheel_stored_kwh = self.flywheel_stored_kwh.min(self.flywheel_max_kwh);

        let dt_hours = (dt_secs.max(0.0)) / 3600.0;
        let mut available_kw = effective_output;
        let demand_f = total_demand_kw as f64;
        if effective_output > demand_f && self.flywheel_max_kwh > 0.0 {
            let surplus = effective_output - demand_f;
            self.flywheel_stored_kwh =
                (self.flywheel_stored_kwh + surplus * dt_hours).min(self.flywheel_max_kwh);
        } else if effective_output < demand_f && self.flywheel_stored_kwh > 0.0 && dt_hours > 0.0 {
            let shortfall = demand_f - effective_output;
            let max_discharge_kw = (self.flywheel_stored_kwh / dt_hours).min(shortfall);
            self.flywheel_stored_kwh =
                (self.flywheel_stored_kwh - max_discharge_kw * dt_hours).max(0.0);
            available_kw += max_discharge_kw;
        }

        self.effective_output_kw = effective_output.round() as u32;
        self.total_demand_kw = total_demand_kw;

        // Priority shedding: priority 1 highest -> 5 lowest
        consumers.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let mut rem_kw = available_kw;
        let mut powered_ratio_sum = 0.0;
        for (fid, _, demand) in &consumers {
            let demand_f = *demand as f64;
            let load_pct = if rem_kw + 1e-6 >= demand_f {
                rem_kw -= demand_f;
                100
            } else if rem_kw + 1e-6 >= demand_f * 0.5 {
                rem_kw -= demand_f * 0.5;
                50
            } else {
                0
            };
            if let Some(st) = self.facilities.get_mut(fid) {
                st.load_pct = load_pct;
            }
            powered_ratio_sum += (load_pct as f64) / 100.0;
        }

        let distinct_owned = self.facilities.values().filter(|f| f.count > 0).count();
        let resonance = if distinct_owned >= cat.hydro_facilities.len() {
            0.30
        } else {
            0.0
        };
        1.0 + powered_ratio_sum * 0.08 + resonance
    }

    pub fn panel_dto(&self, dam_flywheel_unlocked: bool) -> Era3HydroPanelDto {
        let cat = metallurgy_hydro_catalog();
        let facilities = cat
            .hydro_facilities
            .iter()
            .map(|def| {
                let st = self.facilities.get(&def.id);
                let count = st.map(|s| s.count).unwrap_or(0);
                let priority = st.map(|s| s.priority).unwrap_or(def.default_priority);
                let load_pct = st.map(|s| s.load_pct).unwrap_or(100);
                let next_cost_town_coins = self
                    .build_cost(&def.id, dam_flywheel_unlocked)
                    .unwrap_or(def.cost_town_coins);
                Era3HydroFacilityDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    count,
                    priority,
                    load_pct,
                    kw_output: def.kw_output,
                    kw_demand: def.kw_demand,
                    next_cost_town_coins,
                    is_dam: def.is_dam,
                    is_flywheel: def.is_flywheel,
                }
            })
            .collect();
        Era3HydroPanelDto {
            current_season: self.current_season.clone(),
            effective_output_kw: self.effective_output_kw,
            total_demand_kw: self.total_demand_kw,
            flywheel_stored_kwh: self.flywheel_stored_kwh,
            flywheel_max_kwh: self.flywheel_max_kwh,
            drought_trial_cleared: self.drought_trial_cleared,
            water_spirit_set_active: self.water_spirit_set_active,
            facilities,
        }
    }
}
