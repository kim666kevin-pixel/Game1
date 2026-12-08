pub mod bank_council_forces;
pub mod catalog;
pub mod farm_university;
pub mod grid_compute;
pub mod prestige_timelines;
pub mod progression;
pub mod wonders_spark;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::command::{UnlockConditionDto, UnlockRoadmapItemDto};
use crate::workforce::{WorkforceOverviewDto, WorkforcePool};

use self::bank_council_forces::{
    CentralBankWarehouseState, CouncilForcesState, DerivativeQuantRule,
    Era6CentralBankWarehousePanelDto, Era6CouncilExpeditionPanelDto,
};
use self::catalog::grid_compute_ecology_catalog;
use self::farm_university::{Era6FarmUniversityPanelDto, FarmUniversityState};
use self::grid_compute::{Era6GridComputePanelDto, GridComputeState};
use self::prestige_timelines::{Era6PrestigeTimelinesPanelDto, PrestigeTimelinesState};
use self::progression::{
    Era6CompendiumPanelDto, Era6MilestoneMetrics, Era6ProgressionState, Era6TechPanelDto,
};
use self::wonders_spark::{Era6WondersSparkPanelDto, WondersSparkState};

pub const ERA6_STARTING_CREDITS_CAP: f64 = 10_000.0;
pub const ERA6_BASE_WORKFORCE: u32 = 100;
pub const MAX_ERA6_WORKFORCE_CAP: u32 = 12_000;
pub const MAX_SINGULARITY_PULSE: f64 = 400.0;
pub const PULSE_COST_SYNCHRONOUS_WARP: f64 = 50.0;
pub const PULSE_COST_QUANTUM_OVERCLOCK: f64 = 45.0;
pub const PULSE_COST_GENE_FUSION: f64 = 40.0;
pub const PULSE_COST_ORBITAL_OR_SIGNAL: f64 = 40.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era6UnlockMetrics {
    pub power_redundancy_pct: f64,
    pub clean_energy_pct: f64,
    pub zero_carbon_utopia_active: bool,
    pub compute_tier: u8,
    pub derivatives_profitable_closes: u64,
    pub unlocked_techs_count: usize,
    pub vertical_farm_layers: u32,
    pub super_crops_fused_count: usize,
    pub frontier_topics_completed: usize,
    pub info_ai_topics_completed: usize,
    pub covenants_passed_count: usize,
    pub expedition_stage_cleared: u32,
    pub completed_mid_wonders_count: usize,
    pub completed_mid_final_wonders_count: usize,
    pub completed_total_wonders_count: usize,
    pub challenges_completed_count: usize,
    pub reincarnations_count: u32,
    pub spark_tower_stage: u8,
    pub spark_tower_completed: bool,
    pub has_multiverse_full_coords: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Era6SecondaryGates {
    pub tokamak_zero_carbon_ready: bool,
    pub scripts_36_ai_ready: bool,
    pub final_wonders_ready: bool,
    pub timeline_slot_3_ready: bool,
    pub timeline_slot_4_ready: bool,
    pub spark_tower_endgame_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Era6State {
    pub unlocked: bool,
    pub global_credits: BigNumber,
    pub era6_total_credits_earned: BigNumber,
    pub singularity_pulse: f64,
    pub research_points: f64,
    pub culture_points: f64,
    pub soft_power: f64,
    pub civilization_genes: u64,
    pub workforce: WorkforcePool,
    pub active_preset: String,
    pub grid_compute: GridComputeState,
    pub bank_warehouse: CentralBankWarehouseState,
    pub council_forces: CouncilForcesState,
    pub farm_university: FarmUniversityState,
    pub prestige_timelines: PrestigeTimelinesState,
    pub wonders_spark: WondersSparkState,
    pub progression: Era6ProgressionState,
    pub unlock_metrics: Era6UnlockMetrics,
    pub unlocked_techs: Vec<String>,
    pub gene_lossless_fusion_ready: bool,
    pub orbital_strike_remaining_secs: f64,
    pub signals_decoded: u32,
    pub warp_total_secs: f64,
    pub last_credits_rate_per_sec: f64,
}

impl Default for Era6State {
    fn default() -> Self {
        Self {
            unlocked: false,
            global_credits: BigNumber::zero(),
            era6_total_credits_earned: BigNumber::zero(),
            singularity_pulse: 0.0,
            research_points: 0.0,
            culture_points: 0.0,
            soft_power: 0.0,
            civilization_genes: 0,
            workforce: WorkforcePool {
                pool_id: "era6_civilization".to_string(),
                display_name: "全球专家与算力线程".to_string(),
                housing_level: 0,
                total_capacity: ERA6_BASE_WORKFORCE,
                allocations: HashMap::new(),
                morale_ration_enabled: false,
            },
            active_preset: "balanced".to_string(),
            grid_compute: GridComputeState::default(),
            bank_warehouse: CentralBankWarehouseState::default(),
            council_forces: CouncilForcesState::default(),
            farm_university: FarmUniversityState::default(),
            prestige_timelines: PrestigeTimelinesState::default(),
            wonders_spark: WondersSparkState::default(),
            progression: Era6ProgressionState::default(),
            unlock_metrics: Era6UnlockMetrics::default(),
            unlocked_techs: Vec::new(),
            gene_lossless_fusion_ready: false,
            orbital_strike_remaining_secs: 0.0,
            signals_decoded: 0,
            warp_total_secs: 0.0,
            last_credits_rate_per_sec: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6OverviewPanelDto {
    pub unlocked: bool,
    pub global_credits_display: String,
    pub global_credits_raw: f64,
    pub era6_earned_display: String,
    pub era6_rate_display: String,
    pub flops_display: String,
    pub flops_rate_display: String,
    pub singularity_pulse: u32,
    pub singularity_pulse_max: u32,
    pub civilization_genes: u64,
    pub soft_power: f64,
    pub active_preset: String,
    pub workforce: WorkforceOverviewDto,
    pub unlocked_tabs: Vec<String>,
    pub next_unlock_hint: Option<String>,
    pub secondary_gates: Era6SecondaryGates,
}

impl Era6State {
    /// Adds earned Global Credits and counts toward Era 6 §2.5 unlock thresholds.
    pub fn add_credits(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.global_credits.to_f64_clamped() + amount;
        self.global_credits = BigNumber::from_f64(next);
        let earned = self.era6_total_credits_earned.to_f64_clamped() + amount;
        self.era6_total_credits_earned = BigNumber::from_f64(earned);
    }

    /// Adds converted starting credits or refunds WITHOUT counting toward §2.5 unlock thresholds.
    pub fn add_starting_credits(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.global_credits.to_f64_clamped() + amount;
        self.global_credits = BigNumber::from_f64(next);
    }

    pub fn spend_credits(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        let cur = self.global_credits.to_f64_clamped();
        if cur + 1e-6 < amount {
            return false;
        }
        self.global_credits = BigNumber::from_f64((cur - amount).max(0.0));
        true
    }

    pub fn add_singularity_pulse(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.singularity_pulse = (self.singularity_pulse + amount).min(MAX_SINGULARITY_PULSE);
        }
    }

    pub fn spend_singularity_pulse(&mut self, amount: f64) -> Result<(), String> {
        if amount <= 0.0 {
            return Ok(());
        }
        if self.singularity_pulse + 1e-6 < amount {
            return Err(format!(
                "奇点脉冲不足，需要 {amount:.0} 点（当前 {:.0}）",
                self.singularity_pulse
            ));
        }
        self.singularity_pulse = (self.singularity_pulse - amount).max(0.0);
        Ok(())
    }

    /// Singularity Pulse Op 1: 奇观与多时间线同步折跃 (+3h, cost 50)
    pub fn activate_synchronous_warp(&mut self) -> Result<String, String> {
        self.spend_singularity_pulse(PULSE_COST_SYNCHRONOUS_WARP)?;
        self.warp_total_secs += 3.0 * 3600.0;
        let tl_wf = self.workforce.allocated_on("prof_timeline_ops");
        let peak_rate = self.last_credits_rate_per_sec;
        let tl_res = self.prestige_timelines.apply_warp_secs(
            3.0 * 3600.0,
            &mut self.grid_compute.flops_reserve,
            tl_wf,
            peak_rate,
        );
        if tl_res.credits_essence_gained > 0.0 {
            self.add_credits(tl_res.credits_essence_gained);
        }
        if tl_res.research_essence_gained > 0.0 {
            self.research_points += tl_res.research_essence_gained;
        }
        let eng_wf = self.workforce.allocated_on("prof_wonders_eng");
        let build_mult = self.bank_warehouse.build_speed_multiplier();
        self.wonders_spark
            .apply_warp_secs(3.0 * 3600.0, eng_wf, build_mult);
        Ok("奇点脉冲触发【同步折跃】：所有在建奇观、火种塔与并行子时间线同步推进 3 小时".to_string())
    }

    /// Singularity Pulse Op 2: 量子算力超频冲榜 (20m ×3 zero downtime, cost 45)
    pub fn activate_quantum_overclock(&mut self) -> Result<String, String> {
        self.spend_singularity_pulse(PULSE_COST_QUANTUM_OVERCLOCK)?;
        self.grid_compute.activate_quantum_overclock();
        Ok("奇点脉冲触发【量子算力超频】：20 分钟全球算力 ×3 且锁定零过载宕机".to_string())
    }

    /// Singularity Pulse Op 3: 基因 100% 无损融合 (cost 40)
    pub fn activate_gene_lossless_fusion(&mut self) -> Result<String, String> {
        self.spend_singularity_pulse(PULSE_COST_GENE_FUSION)?;
        self.gene_lossless_fusion_ready = true;
        Ok("奇点脉冲触发【基因无损融合】：下次 4–6 条史诗/金色词条融合 100% 成功".to_string())
    }

    /// Singularity Pulse Op 4a: 禁区轨道打击 (20m +75% atk/def, cost 40)
    pub fn activate_orbital_strike(&mut self) -> Result<String, String> {
        self.spend_singularity_pulse(PULSE_COST_ORBITAL_OR_SIGNAL)?;
        self.orbital_strike_remaining_secs = 20.0 * 60.0;
        Ok("奇点脉冲触发【禁区轨道打击】：20 分钟 16 兵种立体防卫军全攻防 +75%".to_string())
    }

    /// Singularity Pulse Op 4b: 异界信号秒译 (cost 40)
    pub fn decode_alien_signal_instant(&mut self) -> Result<u32, String> {
        self.spend_singularity_pulse(PULSE_COST_ORBITAL_OR_SIGNAL)?;
        self.signals_decoded += 1;
        Ok(self.signals_decoded)
    }

    pub fn profession_cap(&self, node_id: &str) -> Result<u32, String> {
        grid_compute_ecology_catalog()
            .professions
            .iter()
            .find(|p| p.id == node_id)
            .map(|p| p.default_cap)
            .ok_or_else(|| format!("未知时代 6 线程岗位：{node_id}"))
    }

    pub fn allocate_workforce(&mut self, node_id: &str, delta: i32) -> Result<u32, String> {
        let cap = self.profession_cap(node_id)?;
        self.workforce.allocate_delta(node_id, delta, cap)
    }

    pub fn fill_workforce(&mut self, node_id: &str) -> Result<u32, String> {
        let cap = self.profession_cap(node_id)?;
        Ok(self.workforce.fill_node(node_id, cap))
    }

    pub fn reclaim_idle_workforce(&mut self) -> u32 {
        self.workforce.reclaim_all()
    }

    pub fn expand_workforce_capacity(&mut self, delta: u32) {
        self.workforce.total_capacity =
            (self.workforce.total_capacity + delta).min(MAX_ERA6_WORKFORCE_CAP);
        self.workforce.enforce_invariant();
    }

    pub fn apply_workforce_preset(&mut self, preset_id: &str) -> Result<String, String> {
        let cat = grid_compute_ecology_catalog();
        let preset = cat
            .workforce_presets
            .iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| format!("未知时代 6 线程预设：{preset_id}"))?;
        let total_weight: u32 = preset.weights.values().sum();
        if total_weight == 0 {
            return Err("时代 6 线程预设权重为空".to_string());
        }
        self.workforce.allocations.clear();
        let cap_total = self.workforce.total_capacity;
        let mut weighted: Vec<(&str, u32, u32, f64)> = Vec::new();
        for prof in &cat.professions {
            let weight = preset.weights.get(&prof.id).copied().unwrap_or(0);
            if weight == 0 {
                continue;
            }
            let exact = (cap_total as f64) * (weight as f64) / (total_weight as f64);
            let floor_val = exact.floor() as u32;
            let capped = floor_val.min(prof.default_cap).min(self.workforce.idle_count());
            if capped > 0 {
                let _ = self
                    .workforce
                    .allocate_delta(&prof.id, capped as i32, prof.default_cap);
            }
            weighted.push((
                &prof.id,
                prof.default_cap,
                weight,
                exact - (floor_val as f64),
            ));
        }
        weighted.sort_by(|a, b| {
            b.3.partial_cmp(&a.3)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.2.cmp(&a.2))
        });
        while self.workforce.idle_count() > 0 {
            let mut allocated_any = false;
            for &(prof_id, default_cap, _, _) in &weighted {
                if self.workforce.idle_count() == 0 {
                    break;
                }
                if self.workforce.allocated_on(prof_id) < default_cap
                    && self
                        .workforce
                        .allocate_delta(prof_id, 1, default_cap)
                        .is_ok()
                {
                    allocated_any = true;
                }
            }
            if !allocated_any {
                break;
            }
        }
        self.active_preset = preset.id.clone();
        Ok(preset.name.clone())
    }

    pub fn build_power_plant(&mut self, plant_id: &str) -> Result<String, String> {
        let cur = self.global_credits.to_f64_clamped();
        let (name, cost) =
            self.grid_compute
                .build_power_plant(plant_id, &self.unlocked_techs, cur)?;
        self.spend_credits(cost);
        self.expand_workforce_capacity(15);
        Ok(name)
    }

    pub fn build_carbon_capture_tower(&mut self) -> Result<u32, String> {
        let cur = self.global_credits.to_f64_clamped();
        let (count, cost) = self.grid_compute.build_carbon_capture_tower(cur)?;
        self.spend_credits(cost);
        Ok(count)
    }

    pub fn electrify_legacy_factory(&mut self) -> Result<u32, String> {
        let cur = self.global_credits.to_f64_clamped();
        let (count, cost) = self.grid_compute.electrify_legacy_factory(cur)?;
        self.spend_credits(cost);
        self.expand_workforce_capacity(10);
        Ok(count)
    }

    pub fn upgrade_compute_center(&mut self, era1_orchard_units: u32) -> Result<(u8, String), String> {
        let cur = self.global_credits.to_f64_clamped();
        let (tier, name, cost, added_threads) = self.grid_compute.upgrade_compute_center(
            &self.unlocked_techs,
            era1_orchard_units,
            cur,
        )?;
        self.spend_credits(cost);
        self.expand_workforce_capacity(added_threads);
        self.sync_metrics(era1_orchard_units);
        Ok((tier, name))
    }

    pub fn sync_metrics(&mut self, era1_orchard_units: u32) {
        self.sync_metrics_with_era5_wonders(era1_orchard_units, 0);
    }

    pub fn sync_metrics_with_era5_wonders(
        &mut self,
        era1_orchard_units: u32,
        era5_wonders_completed: usize,
    ) {
        self.grid_compute.ensure_initialized();
        self.bank_warehouse.ensure_initialized();
        self.prestige_timelines.ensure_initialized();
        self.wonders_spark.ensure_initialized();
        for t in &self.unlocked_techs {
            if !self.progression.unlocked_techs.contains(t) {
                self.progression.unlocked_techs.push(t.clone());
            }
        }
        for t in &self.progression.unlocked_techs {
            if !self.unlocked_techs.contains(t) {
                self.unlocked_techs.push(t.clone());
            }
        }
        let crop_sink_units =
            (self.farm_university.total_super_crop_carbon_sink() / 2.5).round() as u32;
        let summary = self
            .grid_compute
            .power_summary(era1_orchard_units + crop_sink_units);
        self.unlock_metrics.power_redundancy_pct = summary.redundancy_pct;
        self.unlock_metrics.clean_energy_pct = summary.clean_energy_pct;
        self.unlock_metrics.zero_carbon_utopia_active = self.grid_compute.zero_carbon_utopia_active;
        self.unlock_metrics.compute_tier = self.grid_compute.compute_tier;
        self.unlock_metrics.derivatives_profitable_closes = self.bank_warehouse.profitable_closes;
        self.unlock_metrics.vertical_farm_layers = self.farm_university.vertical_farm_layers;
        self.unlock_metrics.super_crops_fused_count =
            self.farm_university.fused_super_crops.len();
        self.unlock_metrics.frontier_topics_completed =
            self.farm_university.completed_topics.len();
        self.unlock_metrics.info_ai_topics_completed =
            self.farm_university.info_ai_topics_completed();
        self.unlock_metrics.covenants_passed_count =
            self.council_forces.unlocked_covenant_ids.len();
        self.unlock_metrics.expedition_stage_cleared = self.council_forces.max_stage_cleared;
        self.unlock_metrics.has_multiverse_full_coords =
            self.council_forces.has_multiverse_full_coords;
        self.unlock_metrics.completed_mid_wonders_count = self
            .wonders_spark
            .completed_mid_wonders_count()
            .max(self.unlock_metrics.completed_mid_wonders_count);
        self.unlock_metrics.completed_mid_final_wonders_count = self
            .wonders_spark
            .completed_new_wonders_count()
            .max(self.unlock_metrics.completed_mid_final_wonders_count);
        self.unlock_metrics.completed_total_wonders_count = (era5_wonders_completed
            + self.wonders_spark.completed_new_wonders_count())
        .max(self.unlock_metrics.completed_total_wonders_count);
        self.unlock_metrics.spark_tower_stage = self.wonders_spark.spark_tower.completed_stages;
        self.unlock_metrics.spark_tower_completed = self.progression.multiverse_endgame_completed;
        self.unlock_metrics.reincarnations_count = self.prestige_timelines.reincarnation_count;
        self.unlock_metrics.challenges_completed_count =
            self.prestige_timelines.completed_challenges_count();
        self.unlock_metrics.unlocked_techs_count = self
            .progression
            .unlocked_techs
            .len()
            .max(self.unlock_metrics.unlocked_techs_count);

        // Auto-check key hidden inspirations
        if self.grid_compute.zero_carbon_utopia_active {
            self.progression.unlock_inspiration("e6_insp_13");
        }
        if self.grid_compute.total_flops_generated >= 1e24 {
            self.progression.unlock_inspiration("e6_insp_04");
        }
        if self.farm_university.fused_super_crops.len() >= 30 {
            self.progression.unlock_inspiration("e6_insp_15");
        }
        if self.prestige_timelines.reincarnation_count >= 1 {
            self.progression.unlock_inspiration("e6_insp_21");
        }
        if self.council_forces.unlocked_covenant_ids.len() >= 60 {
            self.progression.unlock_inspiration("e6_insp_34");
        }
        if self.council_forces.max_stage_cleared >= 150 {
            self.progression.unlock_inspiration("e6_insp_37");
        }
        if self.wonders_spark.spark_tower_completed()
            && self.wonders_spark.completed_new_wonders_count() >= 6
        {
            self.progression.unlock_inspiration("e6_insp_20");
        }
        if self.bank_warehouse.realized_net_profit >= 1e11 {
            self.progression.unlock_inspiration("e6_insp_32");
        }
    }

    /// Strict §2.5 acyclic AND-gated 11-tab unlocking.
    /// `grid_fusion`, `central_bank`, and `e6_compendium` are open from Era 6 entry.
    pub fn unlocked_tabs(&self) -> Vec<String> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era6_total_credits_earned.to_f64_clamped();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let finished = m.spark_tower_completed;

        let mut tabs = vec![
            "grid_fusion".to_string(),
            "central_bank".to_string(),
            "e6_compendium".to_string(),
        ];

        // 4. 算力中心与嵌套脚本: 电力冗余 >= 110% 且 线程 >= 180 且 新增信用点 >= 80,000
        if finished
            || (m.power_redundancy_pct >= 110.0 && pop >= 180 && earned >= 80_000.0)
        {
            tabs.push("compute_scripts".to_string());
        }

        // 5. 文明科技: 晶体管超算中心(2阶) 且 衍生品量化盈利 >= 3 且 新增信用点 >= 40,000
        if finished
            || (m.compute_tier >= 2
                && m.derivatives_profitable_closes >= 3
                && earned >= 40_000.0)
        {
            tabs.push("e6_tech".to_string());
        }

        // 6. 文明重演与星级挑战: 科技 >= 12 且 线程 >= 400 且 新增信用点 >= 600,000
        if finished || (m.unlocked_techs_count >= 12 && pop >= 400 && earned >= 600_000.0) {
            tabs.push("reincarnation_challenges".to_string());
        }

        // 7. 基因编辑与垂直农场: 清洁能源占比 >= 70% 且 科技 >= 24 且 新增信用点 >= 400,000
        if finished
            || (m.clean_energy_pct >= 70.0 && m.unlocked_techs_count >= 24 && earned >= 400_000.0)
        {
            tabs.push("vertical_farm_genetics".to_string());
        }

        // 8. 大学城与前沿矩阵: 垂直农场 >= 20 层 且 基因超级作物 >= 3 种 且 线程 >= 800
        if finished
            || (m.vertical_farm_layers >= 20 && m.super_crops_fused_count >= 3 && pop >= 800)
        {
            tabs.push("university_frontier".to_string());
        }

        // 9. 全球理事会与禁区远征: 前沿矩阵课题 >= 4 且 零碳乌托邦 且 新增信用点 >= 2,500,000
        if finished
            || (m.frontier_topics_completed >= 4
                && m.zero_carbon_utopia_active
                && earned >= 2_500_000.0)
        {
            tabs.push("council_expedition".to_string());
        }

        // 10. 世界奇观与火种塔: 全球公约 >= 5 且 禁区远征 >= 30 关 且 科技 >= 55
        if finished
            || (m.covenants_passed_count >= 5
                && m.expedition_stage_cleared >= 30
                && m.unlocked_techs_count >= 55)
        {
            tabs.push("wonders_spark".to_string());
        }

        // 11. 多时间线与多元宇宙: 4阶量子算力中心 且 6座新增奇观 >= 4座 且 通关星级挑战 >= 1项
        if finished
            || (m.compute_tier >= 4
                && m.completed_mid_final_wonders_count >= 4
                && m.challenges_completed_count >= 1)
        {
            tabs.push("timelines_multiverse".to_string());
        }

        tabs
    }

    pub fn secondary_gates(&self) -> Era6SecondaryGates {
        let m = &self.unlock_metrics;
        let pop = self.workforce.total_capacity;
        let has_tokamak_tech = self
            .unlocked_techs
            .iter()
            .any(|t| t == "e6_tokamak_confinement");
        Era6SecondaryGates {
            tokamak_zero_carbon_ready: has_tokamak_tech
                && self.grid_compute.carbon_capture_towers >= 3
                && m.zero_carbon_utopia_active,
            scripts_36_ai_ready: m.compute_tier >= 4 && m.info_ai_topics_completed >= 1,
            final_wonders_ready: m.completed_mid_wonders_count >= 3
                && m.expedition_stage_cleared >= 90
                && pop >= 2_000,
            timeline_slot_3_ready: m.reincarnations_count >= 1 && m.challenges_completed_count >= 2,
            timeline_slot_4_ready: m.expedition_stage_cleared >= 120
                && m.challenges_completed_count >= 4,
            spark_tower_endgame_ready: pop >= 3_000
                && m.unlocked_techs_count >= 130
                && m.expedition_stage_cleared >= 150
                && m.has_multiverse_full_coords
                && m.completed_total_wonders_count >= 8
                && m.challenges_completed_count >= 2
                && m.spark_tower_stage >= 12,
        }
    }

    pub fn unlock_roadmap(&self) -> Vec<UnlockRoadmapItemDto> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era6_total_credits_earned.to_f64_clamped();
        let earned_s = BigNumber::from_f64(earned).format_short();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let tabs = self.unlocked_tabs();
        let has = |id: &str| tabs.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "compute_scripts".to_string(),
                tab_name: "算力中心与嵌套脚本".to_string(),
                unlocked: has("compute_scripts"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("电力冗余 {:.0}%/110%", m.power_redundancy_pct),
                        met: m.power_redundancy_pct >= 110.0,
                        source_hint: Some("在「全球电网与核聚变」建造清洁电站".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("专家/线程 {pop}/180"),
                        met: pop >= 180,
                        source_hint: Some("建造电站与电气化旧厂扩充线程上限".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增信用点 {earned_s}/80k"),
                        met: earned >= 80_000.0,
                        source_hint: Some("通过电网与央行衍生品累计信用点（不含启动资金）".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "e6_tech".to_string(),
                tab_name: "文明科技".to_string(),
                unlocked: has("e6_tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("晶体管超算中心 {}/2 阶", m.compute_tier),
                        met: m.compute_tier >= 2,
                        source_hint: Some("在「算力中心与嵌套脚本」升级至 2 阶".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("衍生品盈利平仓 {}/3", m.derivatives_profitable_closes),
                        met: m.derivatives_profitable_closes >= 3,
                        source_hint: Some("在「全球大仓与央行衍生品」完成盈利平仓".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增信用点 {earned_s}/40k"),
                        met: earned >= 40_000.0,
                        source_hint: Some("累计时代 6 新增全球信用点".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "reincarnation_challenges".to_string(),
                tab_name: "文明重演与星级挑战".to_string(),
                unlocked: has("reincarnation_challenges"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("文明科技 {}/12", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 12,
                        source_hint: Some("在「文明科技」研发 12 项前沿科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("专家/线程 {pop}/400"),
                        met: pop >= 400,
                        source_hint: Some("升级算力中心与电站扩充线程".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增信用点 {earned_s}/600k"),
                        met: earned >= 600_000.0,
                        source_hint: Some("累计时代 6 新增全球信用点".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "vertical_farm_genetics".to_string(),
                tab_name: "基因编辑与垂直农场".to_string(),
                unlocked: has("vertical_farm_genetics"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("清洁能源占比 {:.0}%/70%", m.clean_energy_pct),
                        met: m.clean_energy_pct >= 70.0,
                        source_hint: Some("在「全球电网与核聚变」提升风电/光伏/水电/核能占比".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("文明科技 {}/24", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 24,
                        source_hint: Some("在「文明科技」研发 24 项前沿科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增信用点 {earned_s}/400k"),
                        met: earned >= 400_000.0,
                        source_hint: Some("累计时代 6 新增全球信用点".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "university_frontier".to_string(),
                tab_name: "大学城与前沿矩阵".to_string(),
                unlocked: has("university_frontier"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("垂直农场 {}/20 层", m.vertical_farm_layers),
                        met: m.vertical_farm_layers >= 20,
                        source_hint: Some("在「基因编辑与垂直农场」扩建生态塔至 20 层".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("融合超级作物 {}/3 种", m.super_crops_fused_count),
                        met: m.super_crops_fused_count >= 3,
                        source_hint: Some("在基因编辑实验室融合 3 种超级作物".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("专家/线程 {pop}/800"),
                        met: pop >= 800,
                        source_hint: Some("扩建全球算力中心与垂直农场".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "council_expedition".to_string(),
                tab_name: "全球理事会与禁区远征".to_string(),
                unlocked: has("council_expedition"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("前沿矩阵课题 {}/4", m.frontier_topics_completed),
                        met: m.frontier_topics_completed >= 4,
                        source_hint: Some("在「大学城与前沿矩阵」完成 4 项课题".to_string()),
                    },
                    UnlockConditionDto {
                        label: "达成【零碳乌托邦】".to_string(),
                        met: m.zero_carbon_utopia_active,
                        source_hint: Some("净碳排 ≤ 0 持续 10 分钟（碳捕捉塔 + Era 1 果园碳汇）".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增信用点 {earned_s}/2.5M"),
                        met: earned >= 2_500_000.0,
                        source_hint: Some("累计时代 6 新增全球信用点".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "wonders_spark".to_string(),
                tab_name: "世界奇观与火种塔".to_string(),
                unlocked: has("wonders_spark"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("通过全球公约 {}/5", m.covenants_passed_count),
                        met: m.covenants_passed_count >= 5,
                        source_hint: Some("在「全球理事会与禁区远征」强推 5 项公约".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("禁区远征 {}/30 关", m.expedition_stage_cleared),
                        met: m.expedition_stage_cleared >= 30,
                        source_hint: Some("编组立体防卫军通关第 30 关禁区".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("文明科技 {}/55", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 55,
                        source_hint: Some("在「文明科技」研发 55 项前沿科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "timelines_multiverse".to_string(),
                tab_name: "多时间线与多元宇宙".to_string(),
                unlocked: has("timelines_multiverse"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("量子算力中心 {}/4 阶", m.compute_tier),
                        met: m.compute_tier >= 4,
                        source_hint: Some("在「算力中心与嵌套脚本」升级至 4 阶量子中心".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增世界奇观 {}/4 座", m.completed_mid_final_wonders_count),
                        met: m.completed_mid_final_wonders_count >= 4,
                        source_hint: Some("在「世界奇观与火种塔」建成至少 4 座新增奇观".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("通关星级挑战 {}/1 项", m.challenges_completed_count),
                        met: m.challenges_completed_count >= 1,
                        source_hint: Some("在「文明重演与星级挑战」通关至少 1 项星级挑战".to_string()),
                    },
                ],
            },
        ]
    }

    pub fn next_unlock_hint(&self) -> Option<String> {
        self.unlock_roadmap()
            .into_iter()
            .find(|item| !item.unlocked)
            .map(|item| {
                let conds: Vec<String> = item
                    .conditions
                    .iter()
                    .map(|c| {
                        let mark = if c.met { "✓" } else { "✗" };
                        format!("{} {}", c.label, mark)
                    })
                    .collect();
                format!("需{} 解锁「{}」", conds.join(" · "), item.tab_name)
            })
    }

    pub fn milestone_metrics(&self, era1_orchard_units: u32) -> Era6MilestoneMetrics {
        let summary = self.grid_compute.power_summary(era1_orchard_units);
        let wonder_stages: u32 = self
            .wonders_spark
            .wonders
            .values()
            .map(|w| w.completed_stages as u32)
            .sum::<u32>()
            + (self.wonders_spark.spark_tower.completed_stages as u32);
        Era6MilestoneMetrics {
            credits_earned: self.era6_total_credits_earned.to_f64_clamped(),
            flops_total: self.grid_compute.total_flops_generated,
            grid_mw: summary.total_mw,
            farm_layers: self.farm_university.vertical_farm_layers as f64,
            expedition_stage: self.council_forces.max_stage_cleared as f64,
            wonders_stages: wonder_stages as f64,
        }
    }

    pub fn advance_era6(&mut self, dt_secs: f64, focus_energy: f64, era1_orchard_units: u32) {
        self.advance_era6_with_cross_era(dt_secs, focus_energy, era1_orchard_units, 0, 0, 1.0);
    }

    pub fn advance_era6_with_cross_era(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        era1_orchard_units: u32,
        era5_wonders_completed: usize,
        total_game_compendium: usize,
        historical_peak_rate: f64,
    ) {
        if !self.unlocked || dt_secs <= 0.0 || !dt_secs.is_finite() {
            return;
        }
        let no_focus_boost = self.prestige_timelines.has_active_rule("no_focus_boost");
        let eff_focus = if no_focus_boost { 0.0 } else { focus_energy };

        if self.orbital_strike_remaining_secs > 0.0 {
            self.orbital_strike_remaining_secs =
                (self.orbital_strike_remaining_secs - dt_secs).max(0.0);
        }
        if eff_focus >= 80.0 {
            self.add_singularity_pulse((6.0 / 60.0) * dt_secs);
        }

        let expo_done = self
            .wonders_spark
            .is_wonder_completed("world_expo_pavilion");
        if expo_done && total_game_compendium >= 2_000 {
            self.progression.unlock_inspiration("e6_insp_16");
        }
        let comp_mult = self
            .progression
            .compendium_multiplier(false, 0)
            * self
                .progression
                .world_expo_multiplier(expo_done, total_game_compendium);
        let wonder_mult = self.wonders_spark.trade_port_multiplier().min(5.0)
            * self
                .wonders_spark
                .human_museum_multiplier(historical_peak_rate);
        let collider_mult = self.wonders_spark.collider_multiplier().min(10.0);
        let global_mult = comp_mult
            * wonder_mult
            * self.progression.tech_multiplier("global_mult")
            * self.prestige_timelines.gene_tree_multiplier("global_mult");

        let ch_mods = self.prestige_timelines.active_modifiers();
        let no_commerce = ch_mods.no_commerce;
        let crop_sink_units =
            (self.farm_university.total_super_crop_carbon_sink() / 2.5).round() as u32;
        let power_snap = self
            .grid_compute
            .power_summary(era1_orchard_units + crop_sink_units);
        let script_ctx = grid_compute::E6ScriptEvalContext {
            grid_redundancy_pct: power_snap.redundancy_pct,
            net_carbon_emission: power_snap.net_carbon_emission,
            cycle_id: self.bank_warehouse.current_cycle().id.clone(),
            wonder_in_progress: self.wonders_spark.spark_tower.in_progress
                || self.wonders_spark.wonders.values().any(|w| w.in_progress),
            global_credits: self.global_credits.to_f64_clamped(),
            no_commerce,
            script_speed_mult: ch_mods.script_speed,
        };
        let gc_tick = self.grid_compute.advance_with_context(
            dt_secs,
            eff_focus,
            &self.workforce,
            era1_orchard_units + crop_sink_units,
            self.unlock_metrics.info_ai_topics_completed,
            &self.progression.unlocked_techs,
            &script_ctx,
        );
        if gc_tick.credits_generated > 0.0 {
            self.add_credits(gc_tick.credits_generated * global_mult * collider_mult);
        }
        if let Some(rate) = gc_tick.script_effects.desired_interest_rate_pct {
            let _ = self.bank_warehouse.set_base_interest_rate(rate);
        }
        let bank_tick = self.bank_warehouse.advance_with_rate(
            dt_secs,
            self.global_credits.to_f64_clamped(),
            self.last_credits_rate_per_sec,
            self.grid_compute.flops_reserve,
            no_commerce,
        );
        if bank_tick.quant_opened_debit > 0.0 {
            self.spend_credits(bank_tick.quant_opened_debit);
        }
        if bank_tick.principal_return_total > 0.0 {
            self.add_starting_credits(bank_tick.principal_return_total);
        }
        if bank_tick.net_profit_total > 0.0 {
            self.add_credits(bank_tick.net_profit_total);
        }
        if bank_tick.compound_credits_earned > 0.0 {
            self.add_credits(bank_tick.compound_credits_earned);
        }

        let doc_farm_mult = self.prestige_timelines.doctrine_multiplier("farm_mult")
            * self.prestige_timelines.gene_tree_multiplier("farm_mult")
            * self.progression.tech_multiplier("farm_mult")
            * if self.prestige_timelines.has_active_rule("eternal_winter") {
                0.3
            } else {
                1.0
            };
        let doc_research_mult = self.prestige_timelines.doctrine_multiplier("research_mult")
            * self
                .prestige_timelines
                .challenge_reward_multiplier("build_research_time_halved");
        let fu_tick = self.farm_university.advance(
            dt_secs,
            eff_focus,
            &self.workforce,
            doc_farm_mult * global_mult,
            doc_research_mult,
        );
        if fu_tick.credits_generated > 0.0 {
            self.add_credits(fu_tick.credits_generated);
        }
        for (cid, cname, price, qty) in fu_tick.produced_crops {
            self.bank_warehouse
                .add_good(&cid, &cname, "super_crop", price, qty);
        }

        let def_wf = self.workforce.allocated_on("prof_defense_corps");
        let army_mult = self.prestige_timelines.doctrine_multiplier("army_mult")
            * self.prestige_timelines.gene_tree_multiplier("army_mult");
        let cf_tick = self.council_forces.advance(
            dt_secs,
            def_wf,
            self.orbital_strike_remaining_secs > 0.0,
            army_mult,
        );
        if cf_tick.stages_cleared > 0 {
            *self
                .progression
                .clues
                .entry("clue_expedition_log".to_string())
                .or_insert(0) += cf_tick.stages_cleared as u64;
        }

        let eng_wf = self.workforce.allocated_on("prof_wonders_eng");
        let speedrun_build_mult = self
            .prestige_timelines
            .challenge_reward_multiplier("build_research_time_halved");
        let build_mult = self.bank_warehouse.build_speed_multiplier()
            * self
                .council_forces
                .covenant_multiplier_with_immunity("wonder_mult", ch_mods.immune_negative_laws)
            * speedrun_build_mult;
        let ws_tick = self.wonders_spark.advance(
            dt_secs + gc_tick.script_effects.wonder_boost_secs,
            eng_wf,
            build_mult,
        );
        if ws_tick.newly_captured_signals > 0 {
            *self
                .progression
                .clues
                .entry("clue_deep_space_cipher".to_string())
                .or_insert(0) += ws_tick.newly_captured_signals as u64;
        }
        if self.wonders_spark.auto_continue_wonders {
            self.auto_continue_started_wonders();
        }

        let tl_wf = self.workforce.allocated_on("prof_timeline_ops");
        let tl_peak_rate = historical_peak_rate.max(self.last_credits_rate_per_sec);
        let tl_tick = self.prestige_timelines.advance(
            dt_secs + gc_tick.script_effects.timeline_boost_secs,
            &mut self.grid_compute.flops_reserve,
            tl_wf,
            tl_peak_rate,
        );
        if tl_tick.credits_essence_gained > 0.0 {
            self.add_credits(tl_tick.credits_essence_gained);
        }
        if tl_tick.flops_essence_gained > 0.0 {
            self.grid_compute.flops_reserve += tl_tick.flops_essence_gained;
        }
        if tl_tick.research_essence_gained > 0.0 {
            self.research_points += tl_tick.research_essence_gained;
        }

        self.last_credits_rate_per_sec =
            gc_tick.credits_per_sec * global_mult * collider_mult + fu_tick.credits_per_sec;

        // Base research & culture accumulation from frontier/compute workforce
        let sci_wf = self.workforce.allocated_on("prof_frontier_sci") as f64;
        let focus_mult = if eff_focus >= 70.0 {
            3.0
        } else if eff_focus >= 30.0 {
            1.5
        } else {
            1.0
        };
        let sp_mult = self.prestige_timelines.doctrine_multiplier("soft_power_mult")
            * self
                .council_forces
                .covenant_multiplier_with_immunity("soft_power_mult", ch_mods.immune_negative_laws);
        self.research_points += (10.0 + sci_wf * 4.5) * focus_mult * dt_secs;
        self.culture_points += (6.0 + sci_wf * 2.0) * focus_mult * dt_secs;
        self.soft_power += (0.5 + sci_wf * 0.25) * sp_mult * dt_secs;

        self.sync_metrics_with_era5_wonders(era1_orchard_units, era5_wonders_completed);
    }

    fn auto_continue_started_wonders(&mut self) {
        let cost_mult = self.farm_university.wonder_army_cost_multiplier();
        let final_ready = self.secondary_gates().final_wonders_ready;
        let cat = catalog::wonders_gateway_catalog();
        for w in &cat.wonders {
            let should_continue = self.wonders_spark.wonders.get(&w.id).is_some_and(|rt| {
                rt.completed_stages > 0 && rt.completed_stages < w.stages && !rt.in_progress
            });
            if !should_continue || (w.tier_group == "final" && !final_ready) {
                continue;
            }
            let cur = self.global_credits.to_f64_clamped();
            if let Ok((_, _, cost)) =
                self.wonders_spark
                    .start_wonder_stage(&w.id, cur, cost_mult, final_ready)
            {
                self.spend_credits(cost);
            }
        }
        let st_def = &cat.spark_tower;
        let st = &self.wonders_spark.spark_tower;
        if st.completed_stages > 0 && st.completed_stages < st_def.stages && !st.in_progress {
            let cur = self.global_credits.to_f64_clamped();
            if let Ok((_, cost)) = self.wonders_spark.start_spark_tower_stage(cur, cost_mult) {
                self.spend_credits(cost);
            }
        }
    }

    pub fn overview_panel(&self) -> Era6OverviewPanelDto {
        Era6OverviewPanelDto {
            unlocked: self.unlocked,
            global_credits_display: self.global_credits.format_short(),
            global_credits_raw: self.global_credits.to_f64_clamped(),
            era6_earned_display: self.era6_total_credits_earned.format_short(),
            era6_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.last_credits_rate_per_sec).format_short()
            ),
            flops_display: BigNumber::from_f64(self.grid_compute.flops_reserve).format_short(),
            flops_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.grid_compute.last_flops_per_sec).format_short()
            ),
            singularity_pulse: self.singularity_pulse.round() as u32,
            singularity_pulse_max: MAX_SINGULARITY_PULSE as u32,
            civilization_genes: self.civilization_genes,
            soft_power: self.soft_power,
            active_preset: self.active_preset.clone(),
            workforce: self.workforce.to_overview(false),
            unlocked_tabs: self.unlocked_tabs(),
            next_unlock_hint: self.next_unlock_hint(),
            secondary_gates: self.secondary_gates(),
        }
    }

    pub fn grid_compute_panel(&self, era1_orchard_units: u32) -> Era6GridComputePanelDto {
        let crop_sink_units =
            (self.farm_university.total_super_crop_carbon_sink() / 2.5).round() as u32;
        self.grid_compute.panel_dto(
            &self.workforce,
            era1_orchard_units + crop_sink_units,
            self.unlock_metrics.info_ai_topics_completed,
            &self.unlocked_techs,
        )
    }

    pub fn bank_warehouse_panel(
        &self,
        category_filter: Option<&str>,
    ) -> Era6CentralBankWarehousePanelDto {
        self.bank_warehouse.panel_dto_with_rate(
            category_filter,
            self.global_credits.to_f64_clamped(),
            self.last_credits_rate_per_sec,
            self.prestige_timelines.has_active_rule("no_commerce"),
        )
    }

    pub fn farm_university_panel(&self) -> Era6FarmUniversityPanelDto {
        let doc_farm_mult = self.prestige_timelines.doctrine_multiplier("farm_mult")
            * self.prestige_timelines.gene_tree_multiplier("farm_mult");
        self.farm_university
            .panel_dto(&self.workforce, doc_farm_mult)
    }

    pub fn prestige_timelines_panel(&self) -> Era6PrestigeTimelinesPanelDto {
        let gates = self.secondary_gates();
        let timelines_tab_unlocked = self
            .unlocked_tabs()
            .iter()
            .any(|t| t == "timelines_multiverse");
        self.prestige_timelines.panel_dto(
            self.civilization_genes,
            self.era6_total_credits_earned.to_f64_clamped(),
            self.unlock_metrics.expedition_stage_cleared,
            self.unlock_metrics.completed_total_wonders_count,
            timelines_tab_unlocked,
            gates.timeline_slot_3_ready,
            gates.timeline_slot_4_ready,
            self.workforce.allocated_on("prof_timeline_ops"),
        )
    }

    pub fn set_bank_quant_rule(&mut self, rule: DerivativeQuantRule) -> Result<(), String> {
        self.bank_warehouse.set_quant_rule(rule)
    }

    pub fn council_expedition_panel(&self) -> Era6CouncilExpeditionPanelDto {
        let def_wf = self.workforce.allocated_on("prof_defense_corps");
        let army_mult = self.prestige_timelines.doctrine_multiplier("army_mult")
            * self.prestige_timelines.gene_tree_multiplier("army_mult");
        let cost_mult = self.farm_university.wonder_army_cost_multiplier();
        self.council_forces.panel_dto(
            def_wf,
            self.orbital_strike_remaining_secs > 0.0,
            army_mult,
            cost_mult,
        )
    }

    pub fn wonders_spark_panel(&self) -> Era6WondersSparkPanelDto {
        let eng_wf = self.workforce.allocated_on("prof_wonders_eng");
        let cost_mult = self.farm_university.wonder_army_cost_multiplier();
        self.wonders_spark.panel_dto(
            eng_wf,
            cost_mult,
            self.secondary_gates().final_wonders_ready,
        )
    }

    pub fn tech_panel(&self, era1_orchard_units: u32) -> Era6TechPanelDto {
        let metrics = self.milestone_metrics(era1_orchard_units);
        self.progression.tech_panel(
            self.research_points,
            self.culture_points,
            self.grid_compute.flops_reserve,
            self.global_credits.to_f64_clamped(),
            &metrics,
        )
    }

    pub fn compendium_panel(&self, total_game_compendium: usize) -> Era6CompendiumPanelDto {
        let expo_done = self
            .wonders_spark
            .is_wonder_completed("world_expo_pavilion");
        self.progression
            .compendium_panel(expo_done, total_game_compendium)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn era6_starting_credits_do_not_count_toward_unlock_gates() {
        let mut s = Era6State::default();
        s.unlocked = true;
        s.add_starting_credits(10_000.0);
        assert_eq!(s.global_credits.to_f64_clamped(), 10_000.0);
        assert_eq!(s.era6_total_credits_earned.to_f64_clamped(), 0.0);

        // Even with high power redundancy and workforce, compute_scripts stays locked at 0 earned
        s.workforce.total_capacity = 200;
        s.unlock_metrics.power_redundancy_pct = 150.0;
        let tabs = s.unlocked_tabs();
        assert_eq!(
            tabs,
            vec!["grid_fusion", "central_bank", "e6_compendium"]
        );

        // Once earned >= 80_000, compute_scripts unlocks
        s.add_credits(80_000.0);
        let tabs = s.unlocked_tabs();
        assert!(tabs.contains(&"compute_scripts".to_string()));
    }

    #[test]
    fn era6_presets_leave_zero_idle_and_singularity_pulse_condenses() {
        let mut s = Era6State::default();
        s.unlocked = true;
        for preset_id in ["balanced", "energy_compute", "agri_research", "wonder_expedition"] {
            s.apply_workforce_preset(preset_id).unwrap();
            assert_eq!(
                s.workforce.idle_count(),
                0,
                "preset {preset_id} should leave 0 idle"
            );
        }

        // Focus >= 80% condenses 6 Singularity Pulse per minute
        s.advance_era6(120.0, 85.0, 0);
        assert!((s.singularity_pulse - 12.0).abs() < 1e-6);

        s.add_singularity_pulse(200.0);
        assert!(s.activate_synchronous_warp().is_ok());
        assert_eq!(s.warp_total_secs, 3.0 * 3600.0);
        assert!(s.activate_quantum_overclock().is_ok());
        assert_eq!(s.grid_compute.quantum_overclock_remaining_secs, 1200.0);
        assert!(s.activate_gene_lossless_fusion().is_ok());
        assert!(s.gene_lossless_fusion_ready);
        assert!(s.activate_orbital_strike().is_ok());
        assert_eq!(s.orbital_strike_remaining_secs, 1200.0);
    }

    #[test]
    fn era6_grid_superconduct_zero_carbon_utopia_and_36_slots_work() {
        let mut s = Era6State::default();
        s.unlocked = true;
        s.add_starting_credits(100_000_000.0);

        // Build clean solar & hydro plants -> >120% redundancy & 100% clean
        s.build_power_plant("mega_hydro_dam").unwrap();
        s.build_power_plant("desert_solar").unwrap();
        let summary = s.grid_compute.power_summary(20);
        assert!(summary.superconduct_active);
        assert!(summary.net_carbon_emission <= 0.0);

        // Sustain net carbon <= 0 for 10 minutes (600s) -> Zero Carbon Utopia x2
        s.advance_era6(600.0, 75.0, 20);
        assert!(s.grid_compute.zero_carbon_utopia_active);
        assert!(s.unlock_metrics.zero_carbon_utopia_active);

        // Upgrade compute center through 4 tiers and unlock 36 script slots + AI optimizer
        s.unlocked_techs.push("e6t_compute_ai_16".to_string());
        s.unlocked_techs.push("e6_quantum_computing_tech".to_string());
        for _ in 0..4 {
            s.build_power_plant("desert_solar").unwrap();
            s.upgrade_compute_center(20).unwrap();
        }
        assert_eq!(s.grid_compute.compute_tier, 4);
        s.unlock_metrics.info_ai_topics_completed = 1;
        assert_eq!(s.grid_compute.max_unlocked_script_slots(1), 36);
        assert!(s.grid_compute.toggle_ai_optimizer(true, 1).is_ok());
        assert!(s
            .grid_compute
            .configure_script_slot(
                35,
                true,
                "redundancy_gt_120".to_string(),
                "auto_quant".to_string(),
                Some("sub_macro".to_string()),
                1,
            )
            .is_ok());
        s.advance_era6(2.0, 80.0, 20);
        assert!(s.grid_compute.script_total_executions >= 4);
    }
}
