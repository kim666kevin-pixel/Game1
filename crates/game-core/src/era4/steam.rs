use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::steam_luxury_chains_catalog;

pub const MAX_FACTORY_QUEUES: u8 = 3;
pub const RELIEF_VALVE_COST: f64 = 35_000.0;
pub const COOLING_TOWER_COST: f64 = 55_000.0;
pub const BASE_STEAM_BAR: u32 = 60;
pub const WATT_ENGINE_BAR_PER_QUEUE: u32 = 120;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SteamFactoryState {
    pub built: bool,
    pub queues: u8,
    pub progress_secs: Vec<f64>,
    pub pending_output: u64,
    pub total_batches: u64,
}

impl Default for SteamFactoryState {
    fn default() -> Self {
        Self {
            built: false,
            queues: 1,
            progress_secs: vec![0.0],
            pending_output: 0,
            total_batches: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SteamState {
    pub coal_stock: f64,
    pub boiler_tier_id: String,
    pub auto_relief_valve: bool,
    pub cooling_tower: bool,
    pub extreme_overclock_unlocked: bool,
    pub overpressure_cooldown_secs: f64,
    pub factories: HashMap<String, SteamFactoryState>,
    pub total_batches_completed: u64,
}

impl Default for SteamState {
    fn default() -> Self {
        Self {
            coal_stock: 50.0,
            boiler_tier_id: "standard_100".to_string(),
            auto_relief_valve: false,
            cooling_tower: false,
            extreme_overclock_unlocked: false,
            overpressure_cooldown_secs: 0.0,
            factories: HashMap::new(),
            total_batches_completed: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4SteamFactoryDto {
    pub id: String,
    pub name: String,
    pub steam_bar_demand: u32,
    pub coal_per_batch: u32,
    pub cycle_secs: u32,
    pub base_value: f64,
    pub build_cost_guild_gold: f64,
    pub next_queue_cost: Option<f64>,
    pub feeds_era1_farm_mult: f64,
    pub built: bool,
    pub queues: u8,
    pub max_queues: u8,
    pub pending_output: u64,
    pub total_batches: u64,
    pub avg_progress_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4BoilerTierDto {
    pub id: String,
    pub name: String,
    pub pressure_pct: u32,
    pub speed_mult: f64,
    pub coal_mult: f64,
    pub overpressure_risk: f64,
    pub unlocked: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4SteamPanelDto {
    pub coal_stock: f64,
    pub boiler_tier_id: String,
    pub steam_bar_supply: u32,
    pub steam_bar_demand: u32,
    pub steam_ratio: f64,
    pub auto_relief_valve: bool,
    pub cooling_tower: bool,
    pub extreme_overclock_unlocked: bool,
    pub overpressure_cooldown_secs: u32,
    pub era1_farm_feedback_mult: f64,
    pub installed_count: usize,
    pub total_batches_completed: u64,
    pub boiler_tiers: Vec<Era4BoilerTierDto>,
    pub factories: Vec<Era4SteamFactoryDto>,
}

impl SteamState {
    pub fn installed_count(&self) -> usize {
        self.factories.values().filter(|f| f.built).count()
    }

    pub fn era1_farm_feedback_multiplier(&self) -> f64 {
        if self
            .factories
            .get("steam_fertilizer")
            .is_some_and(|f| f.built)
        {
            10.0
        } else {
            1.0
        }
    }

    pub fn steam_bar_supply(&self) -> u32 {
        let watt_queues = self
            .factories
            .get("steam_watt_engine")
            .filter(|f| f.built)
            .map(|f| f.queues.max(1) as u32)
            .unwrap_or(0);
        BASE_STEAM_BAR + watt_queues * WATT_ENGINE_BAR_PER_QUEUE
    }

    pub fn steam_bar_demand(&self) -> u32 {
        let cat = steam_luxury_chains_catalog();
        let mut total = 0u32;
        for def in &cat.steam_factories {
            if let Some(st) = self.factories.get(&def.id) {
                if st.built {
                    total = total.saturating_add(def.steam_bar_demand * (st.queues.max(1) as u32));
                }
            }
        }
        total
    }

    pub fn validate_build_factory(&self, factory_id: &str) -> Result<(String, f64), String> {
        let def = steam_luxury_chains_catalog()
            .steam_factories
            .iter()
            .find(|f| f.id == factory_id)
            .ok_or_else(|| format!("未知蒸汽工厂：{factory_id}"))?;
        if self.factories.get(factory_id).is_some_and(|f| f.built) {
            return Err(format!("蒸汽工厂「{}」已建成", def.name));
        }
        Ok((def.name.clone(), def.build_cost_guild_gold))
    }

    pub fn commit_build_factory(&mut self, factory_id: &str) {
        self.factories.insert(
            factory_id.to_string(),
            SteamFactoryState {
                built: true,
                queues: 1,
                progress_secs: vec![0.0],
                pending_output: 0,
                total_batches: 0,
            },
        );
    }

    pub fn validate_upgrade_queues(&self, factory_id: &str) -> Result<(String, u8, f64), String> {
        let def = steam_luxury_chains_catalog()
            .steam_factories
            .iter()
            .find(|f| f.id == factory_id)
            .ok_or_else(|| format!("未知蒸汽工厂：{factory_id}"))?;
        let st = self
            .factories
            .get(factory_id)
            .filter(|f| f.built)
            .ok_or_else(|| format!("请先建造「{}」", def.name))?;
        if st.queues >= MAX_FACTORY_QUEUES {
            return Err(format!("「{}」已扩至最大 {MAX_FACTORY_QUEUES} 条并行队列", def.name));
        }
        let next_q = st.queues + 1;
        let cost = def.build_cost_guild_gold * (st.queues as f64) * 1.5;
        Ok((def.name.clone(), next_q, cost))
    }

    pub fn commit_upgrade_queues(&mut self, factory_id: &str) {
        if let Some(st) = self.factories.get_mut(factory_id) {
            if st.built && st.queues < MAX_FACTORY_QUEUES {
                st.queues += 1;
                while st.progress_secs.len() < st.queues as usize {
                    st.progress_secs.push(0.0);
                }
            }
        }
    }

    pub fn set_boiler_tier(&mut self, tier_id: &str) -> Result<String, String> {
        let def = steam_luxury_chains_catalog()
            .boiler_tiers
            .iter()
            .find(|b| b.id == tier_id)
            .ok_or_else(|| format!("未知锅炉压力档位：{tier_id}"))?;
        if tier_id == "overclock_120_150" && (!self.auto_relief_valve || !self.cooling_tower) {
            return Err("高负荷超频（120%–150%）需先建成【自动泄压阀】与【冷却塔】".to_string());
        }
        if tier_id == "extreme_160"
            && (!self.auto_relief_valve || !self.cooling_tower || !self.extreme_overclock_unlocked)
        {
            return Err(
                "极限超频（160%）需先建成【自动泄压阀】、【冷却塔】并触发隐藏灵感《防患未然》"
                    .to_string(),
            );
        }
        self.boiler_tier_id = tier_id.to_string();
        Ok(def.name.clone())
    }

    pub fn step(
        &mut self,
        dt_secs: f64,
        steam_workers: u32,
        focus_energy: f64,
        steam_overclock_secs: f64,
    ) -> u64 {
        if dt_secs <= 0.0 {
            return 0;
        }
        if self.overpressure_cooldown_secs > 0.0 {
            self.overpressure_cooldown_secs =
                (self.overpressure_cooldown_secs - dt_secs).max(0.0);
            return 0;
        }
        // Passive baseline coal trickle so factories never soft-lock.
        self.coal_stock += 0.25 * dt_secs;

        let cat = steam_luxury_chains_catalog();
        let boiler = cat
            .boiler_tiers
            .iter()
            .find(|b| b.id == self.boiler_tier_id)
            .unwrap_or(&cat.boiler_tiers[0]);

        let supply = self.steam_bar_supply();
        let demand = self.steam_bar_demand();
        let steam_ratio = if demand == 0 {
            1.0
        } else {
            (supply as f64 / demand as f64).clamp(0.25, 1.0)
        };
        let worker_factor = 1.0 + (steam_workers as f64) * 0.015;
        let focus_mult = if focus_energy >= 70.0 { 3.0 } else { 1.0 };
        let overclock_mult = if steam_overclock_secs > 0.0 { 2.0 } else { 1.0 };
        let eff_speed =
            boiler.speed_mult * steam_ratio * worker_factor * focus_mult * overclock_mult;

        let mut new_batches = 0u64;
        for def in &cat.steam_factories {
            let Some(st) = self.factories.get_mut(&def.id) else {
                continue;
            };
            if !st.built {
                continue;
            }
            let q_count = st.queues.max(1) as usize;
            while st.progress_secs.len() < q_count {
                st.progress_secs.push(0.0);
            }
            let cycle = (def.cycle_secs as f64).max(1.0);
            for prog in st.progress_secs.iter_mut().take(q_count) {
                *prog += dt_secs * eff_speed;
                if *prog >= cycle {
                    let raw_batches = (*prog / cycle).floor() as u64;
                    let coal_cost_per_batch = (def.coal_per_batch as f64) * boiler.coal_mult;
                    let completed = if coal_cost_per_batch <= 0.0 {
                        raw_batches
                    } else {
                        let affordable = (self.coal_stock / coal_cost_per_batch).floor() as u64;
                        let actual = raw_batches.min(affordable);
                        self.coal_stock =
                            (self.coal_stock - (actual as f64) * coal_cost_per_batch).max(0.0);
                        actual
                    };
                    if completed > 0 {
                        *prog -= (completed as f64) * cycle;
                        st.pending_output += completed;
                        st.total_batches += completed;
                        self.total_batches_completed += completed;
                        new_batches += completed;
                        if def.id == "steam_coal_shaft" {
                            self.coal_stock += (completed as f64) * 12.0;
                        } else if def.id == "steam_coker" {
                            self.coal_stock += (completed as f64) * 8.0;
                        }
                    } else {
                        *prog = cycle;
                    }
                }
            }
        }
        new_batches
    }

    pub fn collect_all(&mut self, goods: &mut HashMap<String, u64>) -> u64 {
        let mut total = 0u64;
        for (id, st) in &mut self.factories {
            if st.pending_output > 0 {
                *goods.entry(id.clone()).or_insert(0) += st.pending_output;
                total += st.pending_output;
                st.pending_output = 0;
            }
        }
        total
    }

    pub fn panel_dto(&self) -> Era4SteamPanelDto {
        let cat = steam_luxury_chains_catalog();
        let supply = self.steam_bar_supply();
        let demand = self.steam_bar_demand();
        let steam_ratio = if demand == 0 {
            1.0
        } else {
            (supply as f64 / demand as f64).clamp(0.25, 1.0)
        };

        let boiler_tiers = cat
            .boiler_tiers
            .iter()
            .map(|b| {
                let unlocked = match b.id.as_str() {
                    "standard_100" => true,
                    "overclock_120_150" => self.auto_relief_valve && self.cooling_tower,
                    "extreme_160" => {
                        self.auto_relief_valve
                            && self.cooling_tower
                            && self.extreme_overclock_unlocked
                    }
                    _ => false,
                };
                Era4BoilerTierDto {
                    id: b.id.clone(),
                    name: b.name.clone(),
                    pressure_pct: b.pressure_pct,
                    speed_mult: b.speed_mult,
                    coal_mult: b.coal_mult,
                    overpressure_risk: b.overpressure_risk,
                    unlocked,
                    active: self.boiler_tier_id == b.id,
                }
            })
            .collect();

        let factories = cat
            .steam_factories
            .iter()
            .map(|def| {
                let st = self.factories.get(&def.id);
                let built = st.is_some_and(|s| s.built);
                let queues = st.map(|s| s.queues).unwrap_or(1);
                let next_queue_cost = if built && queues < MAX_FACTORY_QUEUES {
                    Some(def.build_cost_guild_gold * (queues as f64) * 1.5)
                } else {
                    None
                };
                let avg_progress_pct = st
                    .filter(|s| s.built && !s.progress_secs.is_empty())
                    .map(|s| {
                        let sum: f64 = s.progress_secs.iter().sum();
                        ((sum / (s.progress_secs.len() as f64)) / (def.cycle_secs as f64).max(1.0)
                            * 100.0)
                            .clamp(0.0, 100.0)
                    })
                    .unwrap_or(0.0);
                Era4SteamFactoryDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    steam_bar_demand: def.steam_bar_demand,
                    coal_per_batch: def.coal_per_batch,
                    cycle_secs: def.cycle_secs,
                    base_value: def.base_value,
                    build_cost_guild_gold: def.build_cost_guild_gold,
                    next_queue_cost,
                    feeds_era1_farm_mult: def.feeds_era1_farm_mult,
                    built,
                    queues,
                    max_queues: MAX_FACTORY_QUEUES,
                    pending_output: st.map(|s| s.pending_output).unwrap_or(0),
                    total_batches: st.map(|s| s.total_batches).unwrap_or(0),
                    avg_progress_pct,
                }
            })
            .collect();

        Era4SteamPanelDto {
            coal_stock: self.coal_stock,
            boiler_tier_id: self.boiler_tier_id.clone(),
            steam_bar_supply: supply,
            steam_bar_demand: demand,
            steam_ratio,
            auto_relief_valve: self.auto_relief_valve,
            cooling_tower: self.cooling_tower,
            extreme_overclock_unlocked: self.extreme_overclock_unlocked,
            overpressure_cooldown_secs: self.overpressure_cooldown_secs.ceil() as u32,
            era1_farm_feedback_mult: self.era1_farm_feedback_multiplier(),
            installed_count: self.installed_count(),
            total_batches_completed: self.total_batches_completed,
            boiler_tiers,
            factories,
        }
    }
}
