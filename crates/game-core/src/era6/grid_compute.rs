use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::workforce::WorkforcePool;

use super::catalog::grid_compute_ecology_catalog;

pub const MAX_NESTING_DEPTH: usize = 3;
pub const MAX_SCRIPT_ACTIONS_PER_TICK: u64 = 64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum E6ScriptCondition {
    Always,
    GridRedundancyBelow(f64),
    GridRedundancyAbove(f64),
    NetCarbonPositive,
    CycleIsExpansion,
    CycleIsCrisis,
    WonderInProgress,
    CreditsAbove(f64),
}

impl E6ScriptCondition {
    pub fn parse(raw: &str) -> Self {
        let s = raw.trim().to_ascii_lowercase();
        if let Some(val) = s.strip_prefix("grid_redundancy_below:") {
            return Self::GridRedundancyBelow(val.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(120.0));
        }
        if let Some(val) = s.strip_prefix("grid_redundancy_above:") {
            return Self::GridRedundancyAbove(val.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(140.0));
        }
        if let Some(val) = s.strip_prefix("credits_above:") {
            return Self::CreditsAbove(val.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(100_000.0));
        }
        match s.as_str() {
            "grid_redundancy_below" => Self::GridRedundancyBelow(120.0),
            "grid_redundancy_above" => Self::GridRedundancyAbove(140.0),
            "net_carbon_positive" | "carbon_positive" => Self::NetCarbonPositive,
            "cycle_is_expansion" | "cycle_expansion" | "cycle_boom" => Self::CycleIsExpansion,
            "cycle_is_crisis" | "cycle_crisis" => Self::CycleIsCrisis,
            "wonder_in_progress" => Self::WonderInProgress,
            "credits_above" => Self::CreditsAbove(100_000.0),
            _ => Self::Always,
        }
    }

    pub fn evaluate(&self, ctx: &E6ScriptEvalContext) -> bool {
        match self {
            Self::Always => true,
            Self::GridRedundancyBelow(th) => ctx.grid_redundancy_pct < *th,
            Self::GridRedundancyAbove(th) => ctx.grid_redundancy_pct > *th,
            Self::NetCarbonPositive => ctx.net_carbon_emission > 0.0,
            Self::CycleIsExpansion => {
                ctx.cycle_id.contains("boom") || ctx.cycle_id.contains("expansion")
            }
            Self::CycleIsCrisis => {
                ctx.cycle_id.contains("crisis") || ctx.cycle_id.contains("recession")
            }
            Self::WonderInProgress => ctx.wonder_in_progress,
            Self::CreditsAbove(th) => ctx.global_credits >= *th,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum E6ScriptAction {
    RebalanceGrid,
    PrioritizeCleanPower,
    SetRateLowForBuild,
    SetRateHighForYield,
    AutoTradeDerivative,
    BoostWonderConstruction,
    BoostSubTimelines,
    NoOp,
}

impl E6ScriptAction {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "rebalance_grid" => Self::RebalanceGrid,
            "prioritize_clean_power" | "clean_power" => Self::PrioritizeCleanPower,
            "set_rate_low_for_build" | "set_rate_low" => Self::SetRateLowForBuild,
            "set_rate_high_for_yield" | "set_rate_high" => Self::SetRateHighForYield,
            "auto_trade_derivative" | "trade_derivative" => Self::AutoTradeDerivative,
            "boost_wonder_construction" | "boost_wonder" => Self::BoostWonderConstruction,
            "boost_sub_timelines" | "boost_timelines" => Self::BoostSubTimelines,
            "noop" | "none" => Self::NoOp,
            _ => Self::RebalanceGrid,
        }
    }
}

#[derive(Debug, Clone)]
pub struct E6ScriptEvalContext {
    pub grid_redundancy_pct: f64,
    pub net_carbon_emission: f64,
    pub cycle_id: String,
    pub wonder_in_progress: bool,
    pub global_credits: f64,
    pub no_commerce: bool,
    pub script_speed_mult: f64,
}

impl Default for E6ScriptEvalContext {
    fn default() -> Self {
        Self {
            grid_redundancy_pct: 0.0,
            net_carbon_emission: 0.0,
            cycle_id: String::new(),
            wonder_in_progress: false,
            global_credits: 0.0,
            no_commerce: false,
            script_speed_mult: 1.0,
        }
    }
}

impl E6ScriptEvalContext {
    pub fn from_power_summary(summary: &PowerSummary) -> Self {
        Self {
            grid_redundancy_pct: summary.redundancy_pct,
            net_carbon_emission: summary.net_carbon_emission,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct E6ScriptBatchEffects {
    pub desired_interest_rate_pct: Option<f64>,
    pub clean_power_streak_bonus_secs: f64,
    pub wonder_boost_secs: f64,
    pub timeline_boost_secs: f64,
    pub grid_rebalance_flops: f64,
    pub auto_trade_triggers: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct E6ScriptSlot {
    pub slot_idx: usize,
    pub enabled: bool,
    pub condition: String,
    pub action: String,
    #[serde(default)]
    pub condition_enum: Option<E6ScriptCondition>,
    #[serde(default)]
    pub action_enum: Option<E6ScriptAction>,
    pub subroutine_id: Option<String>,
    pub executions: u64,
}

impl E6ScriptSlot {
    pub fn effective_condition(&self) -> E6ScriptCondition {
        self.condition_enum
            .clone()
            .unwrap_or_else(|| E6ScriptCondition::parse(&self.condition))
    }

    pub fn effective_action(&self) -> E6ScriptAction {
        self.action_enum
            .clone()
            .unwrap_or_else(|| E6ScriptAction::parse(&self.action))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ScriptSlotDto {
    pub slot_idx: usize,
    pub enabled: bool,
    pub condition: String,
    pub action: String,
    pub subroutine_id: Option<String>,
    pub execution_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GridComputeState {
    pub power_plant_counts: HashMap<String, u32>,
    pub carbon_capture_towers: u32,
    pub electrified_legacy_factories: u32,
    pub zero_carbon_streak_secs: f64,
    pub zero_carbon_utopia_active: bool,
    pub compute_tier: u8,
    pub flops_reserve: f64,
    pub total_flops_generated: f64,
    pub last_flops_per_sec: f64,
    pub script_slots: Vec<E6ScriptSlot>,
    pub script_poll_accum_secs: f64,
    pub script_total_executions: u64,
    pub ai_optimizer_enabled: bool,
    pub quantum_overclock_remaining_secs: f64,
}

impl Default for GridComputeState {
    fn default() -> Self {
        Self {
            power_plant_counts: HashMap::new(),
            carbon_capture_towers: 0,
            electrified_legacy_factories: 0,
            zero_carbon_streak_secs: 0.0,
            zero_carbon_utopia_active: false,
            compute_tier: 0,
            flops_reserve: 0.0,
            total_flops_generated: 0.0,
            last_flops_per_sec: 0.0,
            script_slots: (0..12)
                .map(|idx| E6ScriptSlot {
                    slot_idx: idx,
                    enabled: false,
                    condition: "always".to_string(),
                    action: "rebalance_grid".to_string(),
                    condition_enum: Some(E6ScriptCondition::Always),
                    action_enum: Some(E6ScriptAction::RebalanceGrid),
                    subroutine_id: None,
                    executions: 0,
                })
                .collect(),
            script_poll_accum_secs: 0.0,
            script_total_executions: 0,
            ai_optimizer_enabled: false,
            quantum_overclock_remaining_secs: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerSummary {
    pub total_mw: f64,
    pub demand_mw: f64,
    pub redundancy_pct: f64,
    pub superconduct_active: bool,
    pub clean_energy_mw: f64,
    pub clean_energy_pct: f64,
    pub gross_carbon_emission: f64,
    pub tower_carbon_sink: f64,
    pub era1_orchard_carbon_sink: f64,
    pub net_carbon_emission: f64,
}

#[derive(Debug, Clone, Default)]
pub struct GridComputeTickResult {
    pub credits_generated: f64,
    pub credits_per_sec: f64,
    pub flops_generated: f64,
    pub script_executions: u64,
    pub newly_activated_utopia: bool,
    pub script_effects: E6ScriptBatchEffects,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6PowerPlantViewDto {
    pub id: String,
    pub name: String,
    pub stage: String,
    pub count: u32,
    pub next_cost_credits: f64,
    pub mw_per_unit: f64,
    pub carbon_per_unit: f64,
    pub unlocked: bool,
    pub requires_tech: Option<String>,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6GridComputePanelDto {
    pub power_plants: Vec<Era6PowerPlantViewDto>,
    pub total_mw: f64,
    pub demand_mw: f64,
    pub redundancy_pct: f64,
    pub superconduct_active: bool,
    pub clean_energy_pct: f64,
    pub carbon_capture_towers: u32,
    pub next_capture_tower_cost: f64,
    pub era1_orchard_carbon_sink: f64,
    pub gross_carbon_emission: f64,
    pub net_carbon_emission: f64,
    pub zero_carbon_streak_secs: f64,
    pub zero_carbon_target_secs: f64,
    pub zero_carbon_utopia_active: bool,
    pub electrified_legacy_factories: u32,
    pub next_electrify_cost: f64,
    pub compute_tier: u8,
    pub compute_center_name: String,
    pub next_compute_name: Option<String>,
    pub next_compute_cost: Option<f64>,
    pub flops_display: String,
    pub flops_rate_display: String,
    pub unlocked_script_slots: u32,
    pub active_script_slots: usize,
    pub script_poll_interval_secs: f64,
    pub script_total_executions: u64,
    pub script_slots: Vec<E6ScriptSlotDto>,
    pub ai_optimizer_unlocked: bool,
    pub ai_optimizer_enabled: bool,
    pub quantum_overclock_remaining_secs: u32,
    pub grid_workforce: u32,
    pub compute_workforce: u32,
}

impl GridComputeState {
    pub fn ensure_initialized(&mut self) {
        if self.script_slots.len() < 12 {
            let start = self.script_slots.len();
            for idx in start..12 {
                self.script_slots.push(E6ScriptSlot {
                    slot_idx: idx,
                    enabled: false,
                    condition: "always".to_string(),
                    action: "rebalance_grid".to_string(),
                    condition_enum: Some(E6ScriptCondition::Always),
                    action_enum: Some(E6ScriptAction::RebalanceGrid),
                    subroutine_id: None,
                    executions: 0,
                });
            }
        }
    }

    pub fn max_unlocked_script_slots(&self, info_ai_topics_done: usize) -> u32 {
        let spec = &grid_compute_ecology_catalog().script_spec;
        if self.compute_tier >= 4 && info_ai_topics_done >= 1 {
            spec.max_slots
        } else if self.compute_tier >= 3 {
            spec.tier3_slots
        } else if self.compute_tier >= 2 {
            spec.tier2_slots
        } else {
            spec.base_slots
        }
    }

    pub fn ai_optimizer_unlocked(&self, info_ai_topics_done: usize) -> bool {
        let spec = &grid_compute_ecology_catalog().script_spec;
        self.compute_tier >= spec.ai_optimizer_unlock_compute_tier && info_ai_topics_done >= 1
    }

    pub fn next_power_plant_cost(&self, plant_id: &str) -> Result<f64, String> {
        let cat = grid_compute_ecology_catalog();
        let def = cat
            .power_plants
            .iter()
            .find(|p| p.id == plant_id)
            .ok_or_else(|| format!("未知时代 6 电站：{plant_id}"))?;
        let count = self.power_plant_counts.get(plant_id).copied().unwrap_or(0);
        Ok((def.base_cost_credits * def.cost_growth.powi(count as i32)).round())
    }

    pub fn build_power_plant(
        &mut self,
        plant_id: &str,
        unlocked_techs: &[String],
        current_credits: f64,
    ) -> Result<(String, f64), String> {
        let cat = grid_compute_ecology_catalog();
        let def = cat
            .power_plants
            .iter()
            .find(|p| p.id == plant_id)
            .ok_or_else(|| format!("未知时代 6 电站：{plant_id}"))?;
        if let Some(req) = &def.requires_tech {
            if !unlocked_techs.iter().any(|t| t == req) {
                return Err(format!("建造「{}」需先研发前置科技「{req}」", def.name));
            }
        }
        let cost = self.next_power_plant_cost(plant_id)?;
        if current_credits + 1e-6 < cost {
            return Err(format!(
                "全球信用点不足，建造「{}」需要 {cost:.0} 信用点",
                def.name
            ));
        }
        *self
            .power_plant_counts
            .entry(def.id.clone())
            .or_insert(0) += 1;
        Ok((def.name.clone(), cost))
    }

    pub fn next_carbon_capture_cost(&self) -> f64 {
        let eco = &grid_compute_ecology_catalog().ecology_params;
        (eco.carbon_capture_base_cost_credits
            * eco.carbon_capture_cost_growth
                .powi(self.carbon_capture_towers as i32))
        .round()
    }

    pub fn build_carbon_capture_tower(&mut self, current_credits: f64) -> Result<(u32, f64), String> {
        let cost = self.next_carbon_capture_cost();
        if current_credits + 1e-6 < cost {
            return Err(format!("全球信用点不足，建造碳捕捉塔需要 {cost:.0} 信用点"));
        }
        self.carbon_capture_towers += 1;
        Ok((self.carbon_capture_towers, cost))
    }

    pub fn next_electrify_cost(&self) -> f64 {
        (5_000.0 * 1.35_f64.powi(self.electrified_legacy_factories as i32)).round()
    }

    pub fn electrify_legacy_factory(&mut self, current_credits: f64) -> Result<(u32, f64), String> {
        let cost = self.next_electrify_cost();
        if current_credits + 1e-6 < cost {
            return Err(format!("全球信用点不足，旧厂电气化需要 {cost:.0} 信用点"));
        }
        self.electrified_legacy_factories += 1;
        Ok((self.electrified_legacy_factories, cost))
    }

    pub fn upgrade_compute_center(
        &mut self,
        unlocked_techs: &[String],
        era1_orchard_units: u32,
        current_credits: f64,
    ) -> Result<(u8, String, f64, u32), String> {
        let cat = grid_compute_ecology_catalog();
        let next_tier = self.compute_tier + 1;
        let def = cat
            .compute_centers
            .iter()
            .find(|c| c.tier == next_tier)
            .ok_or_else(|| "算力中心已达当前最高 4 阶（量子算力中心）".to_string())?;
        let summary = self.power_summary(era1_orchard_units);
        if summary.redundancy_pct + 1e-6 < def.requires_redundancy_pct {
            return Err(format!(
                "升级「{}」需全球电力冗余度 ≥ {:.0}%（当前 {:.1}%）",
                def.name, def.requires_redundancy_pct, summary.redundancy_pct
            ));
        }
        if let Some(req) = &def.requires_tech {
            if !unlocked_techs.iter().any(|t| t == req) {
                return Err(format!("升级「{}」需先研发科技「{req}」", def.name));
            }
        }
        if current_credits + 1e-6 < def.upgrade_cost_credits {
            return Err(format!(
                "全球信用点不足，升级「{}」需要 {:.0} 信用点",
                def.name, def.upgrade_cost_credits
            ));
        }
        self.compute_tier = next_tier;
        self.ensure_slot_capacity(def.script_slots);
        Ok((
            next_tier,
            def.name.clone(),
            def.upgrade_cost_credits,
            def.max_threads,
        ))
    }

    fn ensure_slot_capacity(&mut self, slots: u32) {
        let target = slots as usize;
        if self.script_slots.len() < target {
            let start = self.script_slots.len();
            for idx in start..target {
                self.script_slots.push(E6ScriptSlot {
                    slot_idx: idx,
                    enabled: false,
                    condition: "always".to_string(),
                    action: "rebalance_grid".to_string(),
                    condition_enum: Some(E6ScriptCondition::Always),
                    action_enum: Some(E6ScriptAction::RebalanceGrid),
                    subroutine_id: None,
                    executions: 0,
                });
            }
        }
    }

    pub fn configure_script_slot(
        &mut self,
        slot_idx: usize,
        enabled: bool,
        condition: String,
        action: String,
        subroutine_id: Option<String>,
        info_ai_topics_done: usize,
    ) -> Result<(), String> {
        let max_slots = self.max_unlocked_script_slots(info_ai_topics_done) as usize;
        if slot_idx >= max_slots {
            return Err(format!(
                "脚本槽位 #{slot_idx} 尚未解锁（当前已解锁 {max_slots} 槽）"
            ));
        }
        self.ensure_slot_capacity(max_slots as u32);
        let cleaned_sub = subroutine_id.filter(|s| !s.trim().is_empty());
        if let Some(ref sub) = cleaned_sub {
            if let Some(target_idx) = Self::parse_subroutine_slot(sub) {
                if target_idx == slot_idx {
                    return Err("脚本子程序禁止自引用".to_string());
                }
                if target_idx >= max_slots {
                    return Err(format!("子程序目标槽位 #{target_idx} 尚未解锁"));
                }
                // Check nesting depth & cycles: depth 1 = slot -> target_idx.
                let mut cur = Some(target_idx);
                let mut depth = 1_usize;
                while let Some(idx) = cur {
                    if depth > MAX_NESTING_DEPTH {
                        return Err(format!(
                            "脚本嵌套递归深度超过上限 {MAX_NESTING_DEPTH} 层"
                        ));
                    }
                    let next = self
                        .script_slots
                        .get(idx)
                        .and_then(|s| s.subroutine_id.as_deref())
                        .and_then(Self::parse_subroutine_slot);
                    if next == Some(slot_idx) {
                        return Err("检测到脚本子程序循环引用".to_string());
                    }
                    cur = next;
                    depth += 1;
                }
            }
        }
        if let Some(slot) = self.script_slots.get_mut(slot_idx) {
            slot.enabled = enabled;
            if !condition.trim().is_empty() {
                slot.condition_enum = Some(E6ScriptCondition::parse(&condition));
                slot.condition = condition;
            }
            if !action.trim().is_empty() {
                slot.action_enum = Some(E6ScriptAction::parse(&action));
                slot.action = action;
            }
            slot.subroutine_id = cleaned_sub;
        }
        Ok(())
    }

    fn parse_subroutine_slot(sub: &str) -> Option<usize> {
        let trimmed = sub.trim();
        let num_str = trimmed.strip_prefix("slot_").unwrap_or(trimmed);
        num_str.parse::<usize>().ok()
    }

    pub fn toggle_ai_optimizer(
        &mut self,
        enabled: bool,
        info_ai_topics_done: usize,
    ) -> Result<bool, String> {
        if enabled && !self.ai_optimizer_unlocked(info_ai_topics_done) {
            return Err(
                "需先建成 4 阶量子算力中心并完成信息论前沿课题，才可启用 AI 自动优化器"
                    .to_string(),
            );
        }
        self.ai_optimizer_enabled = enabled;
        Ok(self.ai_optimizer_enabled)
    }

    pub fn activate_quantum_overclock(&mut self) {
        self.quantum_overclock_remaining_secs = 20.0 * 60.0;
    }

    pub fn power_summary(&self, era1_orchard_units: u32) -> PowerSummary {
        let cat = grid_compute_ecology_catalog();
        let eco = &cat.ecology_params;

        let mut total_mw = 0.0;
        let mut clean_mw = 0.0;
        let mut gross_carbon = 0.0;

        for def in &cat.power_plants {
            let count = self.power_plant_counts.get(&def.id).copied().unwrap_or(0) as f64;
            if count <= 0.0 {
                continue;
            }
            let mw = def.mw_per_unit * count;
            total_mw += mw;
            if def.carbon_per_unit <= 0.0 {
                clean_mw += mw;
            } else {
                gross_carbon += def.carbon_per_unit * count;
            }
        }

        let demand_mw = eco.base_demand_mw
            + (self.compute_tier as f64) * eco.demand_per_compute_tier_mw
            + (self.electrified_legacy_factories as f64) * eco.demand_per_factory_upgrade_mw;
        let redundancy_pct = if demand_mw > 0.0 {
            (total_mw / demand_mw) * 100.0
        } else {
            100.0
        };
        let superconduct_active = redundancy_pct > eco.superconduct_redundancy_threshold_pct;
        let clean_energy_pct = if total_mw > 0.0 {
            (clean_mw / total_mw) * 100.0
        } else {
            0.0
        };

        let tower_sink =
            (self.carbon_capture_towers as f64) * eco.carbon_capture_absorption_per_tower;
        let era1_sink = (era1_orchard_units as f64) * eco.era1_orchard_carbon_sink_per_unit;
        let net_carbon = gross_carbon - tower_sink - era1_sink;

        PowerSummary {
            total_mw,
            demand_mw,
            redundancy_pct,
            superconduct_active,
            clean_energy_mw: clean_mw,
            clean_energy_pct,
            gross_carbon_emission: gross_carbon,
            tower_carbon_sink: tower_sink,
            era1_orchard_carbon_sink: era1_sink,
            net_carbon_emission: net_carbon,
        }
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        workforce: &WorkforcePool,
        era1_orchard_units: u32,
        info_ai_topics_done: usize,
        unlocked_techs: &[String],
    ) -> GridComputeTickResult {
        let summary = self.power_summary(era1_orchard_units);
        let ctx = E6ScriptEvalContext::from_power_summary(&summary);
        self.advance_with_context(
            dt_secs,
            focus_energy,
            workforce,
            era1_orchard_units,
            info_ai_topics_done,
            unlocked_techs,
            &ctx,
        )
    }

    pub fn advance_with_context(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        workforce: &WorkforcePool,
        era1_orchard_units: u32,
        info_ai_topics_done: usize,
        _unlocked_techs: &[String],
        script_ctx: &E6ScriptEvalContext,
    ) -> GridComputeTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return GridComputeTickResult::default();
        }
        self.ensure_initialized();
        let cat = grid_compute_ecology_catalog();
        let eco = &cat.ecology_params;
        let summary = self.power_summary(era1_orchard_units);

        if self.quantum_overclock_remaining_secs > 0.0 {
            self.quantum_overclock_remaining_secs =
                (self.quantum_overclock_remaining_secs - dt_secs).max(0.0);
        }

        let mut newly_activated_utopia = false;
        if summary.total_mw > 0.0 && summary.net_carbon_emission <= 0.0 {
            self.zero_carbon_streak_secs += dt_secs;
            if !self.zero_carbon_utopia_active
                && self.zero_carbon_streak_secs >= eco.zero_carbon_utopia_duration_secs
            {
                self.zero_carbon_utopia_active = true;
                newly_activated_utopia = true;
            }
        } else if summary.net_carbon_emission > 0.0 {
            self.zero_carbon_streak_secs = 0.0;
        }

        let grid_wf = workforce.allocated_on("prof_grid_energy") as f64;
        let compute_wf = workforce.allocated_on("prof_compute_flops") as f64;

        let superconduct_mult = if summary.superconduct_active {
            1.0 + eco.superconduct_speed_bonus_pct / 100.0
        } else {
            1.0
        };
        let utopia_mult = if self.zero_carbon_utopia_active {
            eco.zero_carbon_utopia_mult
        } else {
            1.0
        };
        let focus_mult = if focus_energy >= 70.0 {
            2.0
        } else if focus_energy >= 30.0 {
            1.25
        } else {
            1.0
        };
        let quantum_mult = if self.quantum_overclock_remaining_secs > 0.0 {
            3.0
        } else {
            1.0
        };

        // Grid + electrified factories base credit generation
        let grid_base_rate =
            summary.total_mw * 0.45 + (self.electrified_legacy_factories as f64) * 320.0;
        let wf_grid_mult = 1.0 + grid_wf * 0.03;
        let credits_per_sec = grid_base_rate * wf_grid_mult * superconduct_mult * utopia_mult;
        let credits_generated = credits_per_sec * dt_secs;

        // Compute center FLOPS generation
        let base_flops = cat
            .compute_centers
            .iter()
            .find(|c| c.tier == self.compute_tier)
            .map(|c| c.base_flops_per_sec)
            .unwrap_or(0.0);
        let wf_compute_mult = 1.0 + compute_wf * 0.05;
        let ai_mult = if self.ai_optimizer_enabled {
            1.0 + cat.script_spec.ai_optimizer_bonus_pct / 100.0
        } else {
            1.0
        };
        let flops_per_sec =
            base_flops * wf_compute_mult * focus_mult * quantum_mult * superconduct_mult * ai_mult;
        let flops_generated = flops_per_sec * dt_secs;
        self.last_flops_per_sec = flops_per_sec;
        self.flops_reserve += flops_generated;
        self.total_flops_generated += flops_generated;

        // 0.5s script polling (accelerated by ch_mods.script_speed) with structured condition/action evaluation, nested subroutine calls, and batch equivalent settlement
        let script_speed = script_ctx.script_speed_mult.max(1.0);
        let poll_interval = (cat.script_spec.poll_interval_secs.max(0.5) / script_speed).max(0.05);
        self.script_poll_accum_secs += dt_secs;
        let ticks = (self.script_poll_accum_secs / poll_interval).floor() as u64;
        let mut script_executions = 0;
        let mut script_effects = E6ScriptBatchEffects::default();
        if ticks > 0 {
            self.script_poll_accum_secs -= (ticks as f64) * poll_interval;
            let max_slots = self.max_unlocked_script_slots(info_ai_topics_done) as usize;
            let mut per_slot_counts = vec![0_u64; self.script_slots.len()];
            let mut single_tick_actions = 0_u64;

            for root_idx in 0..max_slots.min(self.script_slots.len()) {
                if single_tick_actions >= MAX_SCRIPT_ACTIONS_PER_TICK {
                    break;
                }
                if !self.script_slots[root_idx].enabled {
                    continue;
                }
                let mut cur_idx = Some(root_idx);
                let mut depth = 0_usize;
                let mut visited = [false; 64];
                while let Some(idx) = cur_idx {
                    if depth > MAX_NESTING_DEPTH
                        || idx >= max_slots
                        || idx >= self.script_slots.len()
                        || single_tick_actions >= MAX_SCRIPT_ACTIONS_PER_TICK
                    {
                        break;
                    }
                    if idx < visited.len() {
                        if visited[idx] {
                            break;
                        }
                        visited[idx] = true;
                    }
                    let slot = &self.script_slots[idx];
                    if !slot.enabled || !slot.effective_condition().evaluate(script_ctx) {
                        break;
                    }
                    per_slot_counts[idx] += 1;
                    single_tick_actions += 1;
                    match slot.effective_action() {
                        E6ScriptAction::RebalanceGrid => {
                            script_effects.grid_rebalance_flops += 0.5 * (ticks as f64);
                        }
                        E6ScriptAction::PrioritizeCleanPower => {
                            script_effects.clean_power_streak_bonus_secs += 0.25 * (ticks as f64);
                        }
                        E6ScriptAction::SetRateLowForBuild => {
                            script_effects.desired_interest_rate_pct = Some(1.5);
                        }
                        E6ScriptAction::SetRateHighForYield => {
                            script_effects.desired_interest_rate_pct = Some(10.0);
                        }
                        E6ScriptAction::AutoTradeDerivative => {
                            if !script_ctx.no_commerce {
                                script_effects.auto_trade_triggers += ticks;
                            }
                        }
                        E6ScriptAction::BoostWonderConstruction => {
                            script_effects.wonder_boost_secs += 0.25 * (ticks as f64);
                        }
                        E6ScriptAction::BoostSubTimelines => {
                            script_effects.timeline_boost_secs += 0.25 * (ticks as f64);
                        }
                        E6ScriptAction::NoOp => {}
                    }
                    cur_idx = slot
                        .subroutine_id
                        .as_deref()
                        .and_then(Self::parse_subroutine_slot);
                    depth += 1;
                }
            }

            for (idx, count) in per_slot_counts.into_iter().enumerate() {
                if count > 0 {
                    let add = count * ticks;
                    self.script_slots[idx].executions += add;
                    script_executions += add;
                }
            }
            if script_effects.grid_rebalance_flops > 0.0 {
                self.flops_reserve += script_effects.grid_rebalance_flops;
                self.total_flops_generated += script_effects.grid_rebalance_flops;
            }
            if script_effects.clean_power_streak_bonus_secs > 0.0 && summary.net_carbon_emission <= 0.0 {
                self.zero_carbon_streak_secs += script_effects.clean_power_streak_bonus_secs;
            }
            self.script_total_executions += script_executions;
        }

        GridComputeTickResult {
            credits_generated,
            credits_per_sec,
            flops_generated,
            script_executions,
            newly_activated_utopia,
            script_effects,
        }
    }

    pub fn panel_dto(
        &self,
        workforce: &WorkforcePool,
        era1_orchard_units: u32,
        info_ai_topics_done: usize,
        unlocked_techs: &[String],
    ) -> Era6GridComputePanelDto {
        let cat = grid_compute_ecology_catalog();
        let eco = &cat.ecology_params;
        let summary = self.power_summary(era1_orchard_units);

        let power_plants = cat
            .power_plants
            .iter()
            .map(|def| {
                let count = self.power_plant_counts.get(&def.id).copied().unwrap_or(0);
                let unlocked = def
                    .requires_tech
                    .as_ref()
                    .map(|req| unlocked_techs.iter().any(|t| t == req))
                    .unwrap_or(true);
                Era6PowerPlantViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    stage: def.stage.clone(),
                    count,
                    next_cost_credits: self.next_power_plant_cost(&def.id).unwrap_or(0.0),
                    mw_per_unit: def.mw_per_unit,
                    carbon_per_unit: def.carbon_per_unit,
                    unlocked,
                    requires_tech: def.requires_tech.clone(),
                    desc: def.desc.clone(),
                }
            })
            .collect();

        let compute_center_name = cat
            .compute_centers
            .iter()
            .find(|c| c.tier == self.compute_tier)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "尚未建造算力中心".to_string());
        let next_compute = cat
            .compute_centers
            .iter()
            .find(|c| c.tier == self.compute_tier + 1);

        let unlocked_slots = self.max_unlocked_script_slots(info_ai_topics_done);
        let active_slots = self
            .script_slots
            .iter()
            .take(unlocked_slots as usize)
            .filter(|s| s.enabled)
            .count();

        Era6GridComputePanelDto {
            power_plants,
            total_mw: summary.total_mw,
            demand_mw: summary.demand_mw,
            redundancy_pct: summary.redundancy_pct,
            superconduct_active: summary.superconduct_active,
            clean_energy_pct: summary.clean_energy_pct,
            carbon_capture_towers: self.carbon_capture_towers,
            next_capture_tower_cost: self.next_carbon_capture_cost(),
            era1_orchard_carbon_sink: summary.era1_orchard_carbon_sink,
            gross_carbon_emission: summary.gross_carbon_emission,
            net_carbon_emission: summary.net_carbon_emission,
            zero_carbon_streak_secs: self.zero_carbon_streak_secs,
            zero_carbon_target_secs: eco.zero_carbon_utopia_duration_secs,
            zero_carbon_utopia_active: self.zero_carbon_utopia_active,
            electrified_legacy_factories: self.electrified_legacy_factories,
            next_electrify_cost: self.next_electrify_cost(),
            compute_tier: self.compute_tier,
            compute_center_name,
            next_compute_name: next_compute.map(|c| c.name.clone()),
            next_compute_cost: next_compute.map(|c| c.upgrade_cost_credits),
            flops_display: BigNumber::from_f64(self.flops_reserve).format_short(),
            flops_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.last_flops_per_sec).format_short()
            ),
            unlocked_script_slots: unlocked_slots,
            active_script_slots: active_slots,
            script_poll_interval_secs: cat.script_spec.poll_interval_secs,
            script_total_executions: self.script_total_executions,
            script_slots: self
                .script_slots
                .iter()
                .take(unlocked_slots as usize)
                .map(|s| E6ScriptSlotDto {
                    slot_idx: s.slot_idx,
                    enabled: s.enabled,
                    condition: s.condition.clone(),
                    action: s.action.clone(),
                    subroutine_id: s.subroutine_id.clone(),
                    execution_count: s.executions,
                })
                .collect(),
            ai_optimizer_unlocked: self.ai_optimizer_unlocked(info_ai_topics_done),
            ai_optimizer_enabled: self.ai_optimizer_enabled,
            quantum_overclock_remaining_secs: self.quantum_overclock_remaining_secs.ceil() as u32,
            grid_workforce: workforce.allocated_on("prof_grid_energy"),
            compute_workforce: workforce.allocated_on("prof_compute_flops"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e6_script_nesting_depth_and_cycle_guard() {
        let mut gc = GridComputeState::default();
        gc.compute_tier = 4;
        gc.ensure_slot_capacity(36);

        // Self-reference rejected
        assert!(gc
            .configure_script_slot(0, true, "always".into(), "rebalance_grid".into(), Some("slot_0".into()), 1)
            .is_err());

        // Valid chain up to depth 3: 3 -> 2 -> 1 -> 0
        assert!(gc
            .configure_script_slot(1, true, "always".into(), "rebalance_grid".into(), Some("slot_0".into()), 1)
            .is_ok());
        assert!(gc
            .configure_script_slot(2, true, "always".into(), "rebalance_grid".into(), Some("slot_1".into()), 1)
            .is_ok());
        assert!(gc
            .configure_script_slot(3, true, "always".into(), "rebalance_grid".into(), Some("slot_2".into()), 1)
            .is_ok());

        // Depth 4 rejected: 4 -> 3 -> 2 -> 1 -> 0
        assert!(gc
            .configure_script_slot(4, true, "always".into(), "rebalance_grid".into(), Some("slot_3".into()), 1)
            .is_err());

        // Cycle rejected: 0 -> 2 -> 1 -> 0
        assert!(gc
            .configure_script_slot(0, true, "always".into(), "rebalance_grid".into(), Some("slot_2".into()), 1)
            .is_err());
    }

    #[test]
    fn e6_r02_structured_eval_subroutine_chain_and_batch_equivalence() {
        let wf = WorkforcePool::default();
        let mut gc_batch = GridComputeState::default();
        gc_batch.compute_tier = 4;
        gc_batch.ensure_slot_capacity(36);

        // Slot 0 (subroutine) -> Slot 1 (root): wonder_in_progress -> boost_wonder_construction -> calls slot_0 (set_rate_low_for_build)
        assert!(gc_batch
            .configure_script_slot(
                0,
                true,
                "credits_above:1000".into(),
                "set_rate_low_for_build".into(),
                None,
                1,
            )
            .is_ok());
        assert!(gc_batch
            .configure_script_slot(
                1,
                true,
                "wonder_in_progress".into(),
                "boost_wonder_construction".into(),
                Some("slot_0".into()),
                1,
            )
            .is_ok());
        // Slot 2: false condition -> must not execute
        assert!(gc_batch
            .configure_script_slot(
                2,
                true,
                "cycle_is_crisis".into(),
                "set_rate_high_for_yield".into(),
                None,
                1,
            )
            .is_ok());

        let mut gc_stepped = gc_batch.clone();
        let ctx = E6ScriptEvalContext {
            grid_redundancy_pct: 150.0,
            net_carbon_emission: 0.0,
            cycle_id: "cycle_boom".to_string(),
            wonder_in_progress: true,
            global_credits: 50_000.0,
            no_commerce: false,
            script_speed_mult: 1.0,
        };

        // 1x 60s batch step
        let res_batch = gc_batch.advance_with_context(60.0, 0.0, &wf, 0, 1, &[], &ctx);
        // 120x 0.5s steps
        let mut stepped_wonder_boost = 0.0;
        let mut stepped_execs = 0;
        for _ in 0..120 {
            let r = gc_stepped.advance_with_context(0.5, 0.0, &wf, 0, 1, &[], &ctx);
            stepped_wonder_boost += r.script_effects.wonder_boost_secs;
            stepped_execs += r.script_executions;
        }

        // Exact equivalence between 60s batch and 120 * 0.5s steps
        assert_eq!(res_batch.script_executions, stepped_execs);
        assert!((res_batch.script_effects.wonder_boost_secs - stepped_wonder_boost).abs() < 1e-6);
        assert_eq!(res_batch.script_effects.desired_interest_rate_pct, Some(1.5));
        assert_eq!(gc_batch.script_slots[0].executions, 240); // called once as root (120) + once as sub of slot_1 (120)
        assert_eq!(gc_batch.script_slots[1].executions, 120);
        assert_eq!(gc_batch.script_slots[2].executions, 0);
    }
}
