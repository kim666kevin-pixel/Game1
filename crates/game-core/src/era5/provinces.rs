use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::workforce::WorkforcePool;

use super::catalog::{provinces_railways_catalog, E5ProvinceDef};
use super::{Era5UnlockMetrics, ERA5_BASE_WORKFORCE, MAX_ERA5_IMPERIAL_CAPACITY};

pub const MAX_PROVINCE_TIER: u8 = 6;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProvinceInstance {
    pub province_id: String,
    pub unlocked: bool,
    pub tier: u8,
    pub counter_facility_built: bool,
    pub governor_template_id: Option<String>,
    pub accumulated_pounds: f64,
    pub accumulated_goods: HashMap<String, u64>,
    pub goods_fractional: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProvincesState {
    pub provinces: Vec<ProvinceInstance>,
    pub total_specialties_harvested: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ProvinceTickResult {
    pub pounds_per_sec: f64,
    pub pounds_generated: f64,
    pub active_research_bonus_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvinceSpecialtyViewDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub base_price_pounds: f64,
    pub pending_qty: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvinceViewDto {
    pub id: String,
    pub name: String,
    pub climate: String,
    pub unlocked: bool,
    pub tier: u8,
    pub max_tier: u8,
    pub open_cost_pounds: f64,
    pub unlock_gate_desc: String,
    pub can_open: bool,
    pub next_upgrade_cost: Option<f64>,
    pub debuff_name: String,
    pub debuff_active: bool,
    pub debuff_penalty_pct: u32,
    pub counter_facility_name: String,
    pub counter_facility_cost: f64,
    pub counter_facility_built: bool,
    pub governor_template_id: Option<String>,
    pub profession_id: String,
    pub assigned_workforce: u32,
    pub accumulated_pounds: f64,
    pub research_bonus_pct: u32,
    pub specialties: Vec<ProvinceSpecialtyViewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5ProvincesPanelDto {
    pub opened_count: usize,
    pub total_count: usize,
    pub total_pending_pounds: f64,
    pub total_specialties_harvested: u64,
    pub active_research_bonus_pct: u32,
    pub provinces: Vec<ProvinceViewDto>,
}

pub fn profession_id_for_province(province_id: &str) -> &'static str {
    match province_id {
        "great_plains" => "prof_great_plains",
        "equatorial_rainforest" => "prof_rainforest",
        "golden_desert" => "prof_desert",
        "polar_tundra" => "prof_polar",
        "volcanic_islands" => "prof_volcanic",
        "azure_archipelago" => "prof_azure",
        _ => "prof_great_plains",
    }
}

pub fn find_province_def(province_id: &str) -> Option<&'static E5ProvinceDef> {
    provinces_railways_catalog()
        .provinces
        .iter()
        .find(|p| p.id == province_id)
}

impl ProvincesState {
    pub fn ensure_initialized(&mut self) {
        let cat = provinces_railways_catalog();
        for def in &cat.provinces {
            if !self.provinces.iter().any(|p| p.province_id == def.id) {
                let is_starter = def.unlock_gate_key == "starter";
                self.provinces.push(ProvinceInstance {
                    province_id: def.id.clone(),
                    unlocked: is_starter,
                    tier: if is_starter { 1 } else { 0 },
                    counter_facility_built: false,
                    governor_template_id: None,
                    accumulated_pounds: 0.0,
                    accumulated_goods: HashMap::new(),
                    goods_fractional: 0.0,
                });
            }
        }
    }

    pub fn instance(&self, province_id: &str) -> Option<&ProvinceInstance> {
        self.provinces.iter().find(|p| p.province_id == province_id)
    }

    pub fn instance_mut(&mut self, province_id: &str) -> Option<&mut ProvinceInstance> {
        self.provinces
            .iter_mut()
            .find(|p| p.province_id == province_id)
    }

    pub fn tier_of(&self, province_id: &str) -> u8 {
        self.instance(province_id)
            .filter(|p| p.unlocked)
            .map(|p| p.tier)
            .unwrap_or(0)
    }

    pub fn is_unlocked(&self, province_id: &str) -> bool {
        self.instance(province_id)
            .map(|p| p.unlocked)
            .unwrap_or(false)
    }

    pub fn can_open_province(
        &self,
        province_id: &str,
        metrics: &Era5UnlockMetrics,
    ) -> Result<f64, String> {
        let def = find_province_def(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        if self.is_unlocked(province_id) {
            return Err(format!("行省「{}」已开拓", def.name));
        }

        let gate_ok = match def.unlock_gate_key.as_str() {
            "starter" => true,
            "desert_gate" => {
                self.tier_of("great_plains") >= 3
                    && (metrics.railway_tech_unlocked || metrics.unlocked_techs_count >= 5)
            }
            "polar_gate" => {
                metrics.frontier_stage_cleared >= 20 && metrics.petro_refining_unlocked
            }
            "volcanic_gate" => {
                self.tier_of("polar_tundra") >= 3 && metrics.special_metallurgy_unlocked
            }
            "azure_gate" => metrics.canal_stage >= 2,
            _ => false,
        };

        if !gate_ok {
            return Err(format!(
                "尚未满足开拓「{}」的永久能力锁：{}",
                def.name, def.unlock_gate_desc
            ));
        }
        Ok(def.open_cost_pounds)
    }

    pub fn commit_open_province(&mut self, province_id: &str) -> Result<String, String> {
        self.ensure_initialized();
        let def = find_province_def(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        let inst = self
            .instance_mut(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        inst.unlocked = true;
        inst.tier = inst.tier.max(1);
        Ok(def.name.clone())
    }

    pub fn upgrade_province_cost(&self, province_id: &str) -> Result<(u8, f64), String> {
        let def = find_province_def(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        let inst = self
            .instance(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        if !inst.unlocked {
            return Err(format!("请先开拓行省「{}」", def.name));
        }
        if inst.tier >= MAX_PROVINCE_TIER {
            return Err(format!("行省「{}」已达最高 {MAX_PROVINCE_TIER} 阶", def.name));
        }
        let next_tier = inst.tier + 1;
        let cost = (def.tier_base_cost_pounds * 2.6_f64.powi((inst.tier - 1) as i32)).round();
        Ok((next_tier, cost))
    }

    pub fn commit_upgrade_province(&mut self, province_id: &str) -> Result<(String, u8), String> {
        let def = find_province_def(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        let inst = self
            .instance_mut(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        inst.tier = (inst.tier + 1).min(MAX_PROVINCE_TIER);
        Ok((def.name.clone(), inst.tier))
    }

    pub fn counter_facility_cost(&self, province_id: &str) -> Result<(String, f64), String> {
        let def = find_province_def(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        let inst = self
            .instance(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        if !inst.unlocked {
            return Err(format!("请先开拓行省「{}」", def.name));
        }
        if inst.counter_facility_built {
            return Err(format!(
                "行省「{}」已建成「{}」",
                def.name, def.counter_facility_name
            ));
        }
        Ok((
            def.counter_facility_name.clone(),
            def.counter_facility_cost_pounds,
        ))
    }

    pub fn commit_counter_facility(&mut self, province_id: &str) -> Result<String, String> {
        let def = find_province_def(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        let inst = self
            .instance_mut(province_id)
            .ok_or_else(|| format!("未知生态行省：{province_id}"))?;
        inst.counter_facility_built = true;
        Ok(def.counter_facility_name.clone())
    }

    pub fn total_population_capacity(&self, railways_built_count: usize) -> u32 {
        let mut cap = ERA5_BASE_WORKFORCE;
        for inst in &self.provinces {
            if !inst.unlocked || inst.tier == 0 {
                continue;
            }
            if let Some(def) = find_province_def(&inst.province_id) {
                cap = cap.saturating_add((inst.tier as u32) * def.population_per_tier);
            }
        }
        // Each cross-province railway also expands imperial logistics capacity by +15.
        cap = cap.saturating_add((railways_built_count as u32) * 15);
        cap.min(MAX_ERA5_IMPERIAL_CAPACITY)
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        workforce: &WorkforcePool,
        global_mult: f64,
        governors: &HashMap<String, String>,
        polar_port_completed: bool,
    ) -> ProvinceTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return ProvinceTickResult::default();
        }
        self.ensure_initialized();
        let mut total_rate = 0.0;
        let mut total_generated = 0.0;
        let mut active_research_bonus_pct = 0_u32;

        for inst in &mut self.provinces {
            if !inst.unlocked || inst.tier == 0 {
                continue;
            }
            let Some(def) = find_province_def(&inst.province_id) else {
                continue;
            };
            let prof_id = profession_id_for_province(&inst.province_id);
            let assigned = workforce.allocated_on(prof_id);
            let worker_mult = 0.5 + (assigned as f64) * 0.08;
            let tier_mult = 1.0 + (inst.tier as f64 - 1.0) * 0.75;
            let polar_immune = inst.province_id == "polar_tundra" && polar_port_completed;
            let debuff_mult = if inst.counter_facility_built || def.debuff_penalty_pct == 0 || polar_immune {
                1.0
            } else {
                (1.0 - (def.debuff_penalty_pct as f64) / 100.0).max(0.2)
            };
            let gov_mult = governors
                .get(&inst.province_id)
                .and_then(|tid| super::industry_railway::find_governor_template(tid))
                .map(|tpl| 1.0 + (tpl.output_bonus_pct as f64 / 100.0))
                .unwrap_or(1.0);
            let rate = def.base_pounds_per_sec
                * tier_mult
                * worker_mult
                * debuff_mult
                * global_mult
                * gov_mult;
            let gain = rate * dt_secs;
            // Pounds are credited directly via `pounds_generated` in advance_era5_with_museum;
            // do NOT also accumulate into `inst.accumulated_pounds` to avoid double-counting on harvest.
            inst.accumulated_pounds = 0.0;
            total_rate += rate;
            total_generated += gain;

            // Produce specialty goods into province buffer (collected via HarvestEra5Provinces).
            inst.goods_fractional += (dt_secs / 60.0) * tier_mult * worker_mult * debuff_mult * gov_mult;
            if inst.goods_fractional >= 1.0 && !def.specialties.is_empty() {
                let units = inst.goods_fractional.floor() as u64;
                inst.goods_fractional -= units as f64;
                let idx = (units as usize + inst.tier as usize) % def.specialties.len();
                let spec_id = &def.specialties[idx].id;
                *inst.accumulated_goods.entry(spec_id.clone()).or_insert(0) += units;
            }

            if def.research_bonus_pct > 0
                && (inst.counter_facility_built || def.debuff_penalty_pct == 0 || polar_immune)
            {
                let res_bonus = if polar_immune {
                    def.research_bonus_pct.saturating_mul(2)
                } else {
                    def.research_bonus_pct
                };
                active_research_bonus_pct = active_research_bonus_pct.saturating_add(res_bonus);
            }
        }

        ProvinceTickResult {
            pounds_per_sec: total_rate,
            pounds_generated: total_generated,
            active_research_bonus_pct,
        }
    }

    pub fn harvest_all(&mut self) -> (f64, HashMap<String, u64>, u64) {
        let mut pounds = 0.0;
        let mut goods: HashMap<String, u64> = HashMap::new();
        let mut goods_count = 0_u64;
        for inst in &mut self.provinces {
            if !inst.unlocked {
                continue;
            }
            if inst.accumulated_pounds > 0.0 {
                pounds += inst.accumulated_pounds;
                inst.accumulated_pounds = 0.0;
            }
            for (k, v) in inst.accumulated_goods.drain() {
                if v > 0 {
                    *goods.entry(k).or_insert(0) += v;
                    goods_count += v;
                }
            }
        }
        self.total_specialties_harvested += goods_count;
        (pounds, goods, goods_count)
    }

    pub fn to_panel_dto(
        &self,
        workforce: &WorkforcePool,
        metrics: &Era5UnlockMetrics,
        polar_port_completed: bool,
    ) -> Era5ProvincesPanelDto {
        let cat = provinces_railways_catalog();
        let mut opened_count = 0_usize;
        let mut total_pending_pounds = 0.0_f64;
        let mut active_research_bonus_pct = 0_u32;
        let mut views = Vec::with_capacity(cat.provinces.len());

        for def in &cat.provinces {
            let inst = self.instance(&def.id);
            let unlocked = inst.map(|i| i.unlocked).unwrap_or(false);
            let tier = inst.map(|i| i.tier).unwrap_or(0);
            let counter_built = inst.map(|i| i.counter_facility_built).unwrap_or(false);
            let acc_pounds = inst.map(|i| i.accumulated_pounds).unwrap_or(0.0);
            if unlocked {
                opened_count += 1;
                total_pending_pounds += acc_pounds;
                if def.research_bonus_pct > 0
                    && (counter_built
                        || def.debuff_penalty_pct == 0
                        || (def.id == "polar_tundra" && polar_port_completed))
                {
                    let res_b = if def.id == "polar_tundra" && polar_port_completed {
                        def.research_bonus_pct.saturating_mul(2)
                    } else {
                        def.research_bonus_pct
                    };
                    active_research_bonus_pct = active_research_bonus_pct.saturating_add(res_b);
                }
            }
            let can_open = if unlocked {
                false
            } else {
                self.can_open_province(&def.id, metrics).is_ok()
            };
            let next_upgrade_cost = if unlocked && tier < MAX_PROVINCE_TIER {
                self.upgrade_province_cost(&def.id).ok().map(|(_, c)| c)
            } else {
                None
            };
            let prof_id = profession_id_for_province(&def.id);
            let specialties = def
                .specialties
                .iter()
                .map(|s| ProvinceSpecialtyViewDto {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    kind: s.kind.clone(),
                    base_price_pounds: s.base_price_pounds,
                    pending_qty: inst
                        .and_then(|i| i.accumulated_goods.get(&s.id).copied())
                        .unwrap_or(0),
                })
                .collect();

            views.push(ProvinceViewDto {
                id: def.id.clone(),
                name: def.name.clone(),
                climate: def.climate.clone(),
                unlocked,
                tier,
                max_tier: MAX_PROVINCE_TIER,
                open_cost_pounds: def.open_cost_pounds,
                unlock_gate_desc: def.unlock_gate_desc.clone(),
                can_open,
                next_upgrade_cost,
                debuff_name: def.debuff_name.clone(),
                debuff_active: unlocked && def.debuff_penalty_pct > 0 && !counter_built,
                debuff_penalty_pct: def.debuff_penalty_pct,
                counter_facility_name: def.counter_facility_name.clone(),
                counter_facility_cost: def.counter_facility_cost_pounds,
                counter_facility_built: counter_built,
                governor_template_id: inst.and_then(|i| i.governor_template_id.clone()),
                profession_id: prof_id.to_string(),
                assigned_workforce: workforce.allocated_on(prof_id),
                accumulated_pounds: acc_pounds,
                research_bonus_pct: def.research_bonus_pct,
                specialties,
            });
        }

        Era5ProvincesPanelDto {
            opened_count,
            total_count: cat.provinces.len(),
            total_pending_pounds,
            total_specialties_harvested: self.total_specialties_harvested,
            active_research_bonus_pct,
            provinces: views,
        }
    }
}
