pub mod cabinet_diplomacy;
pub mod catalog;
pub mod futures_warehouse;
pub mod industry_railway;
pub mod progression;
pub mod provinces;
pub mod voyage_frontier;
pub mod wonders;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::command::{UnlockConditionDto, UnlockRoadmapItemDto};
use crate::workforce::{WorkforceOverviewDto, WorkforcePool};

use self::cabinet_diplomacy::{
    CabinetDiplomacyState, CrossEraMuseumCounts, Era5CabinetPolicyPanelDto,
    Era5DiplomacyMuseumPanelDto, SPY_LIGHTNING_COST,
};
use self::catalog::provinces_railways_catalog;
use self::futures_warehouse::{
    Era5FuturesWarehousePanelDto, FuturesWarehouseState, INSIDER_LOCK_COST,
};
use self::industry_railway::{
    Era5HeavyIndustryPanelDto, Era5RailwaysGovernorsPanelDto, IndustryRailwayState,
};
use self::progression::{
    Era5CompendiumPanelDto, Era5MilestoneMetrics, Era5ProgressionState, Era5TechPanelDto,
};
use self::provinces::{Era5ProvincesPanelDto, ProvincesState};
use self::voyage_frontier::{
    Era5FrontierPanelDto, Era5OceanVoyagePanelDto, VoyageFrontierState,
    BARRAGE_OR_SURGE_ENERGY_COST,
};
use self::wonders::{Era5WondersPanelDto, WondersState, WONDER_RUSH_ENERGY_COST};

pub const ERA5_STARTING_POUNDS_CAP: f64 = 10_000.0;
pub const ERA5_BASE_WORKFORCE: u32 = 50;
pub const MAX_ERA5_IMPERIAL_CAPACITY: u32 = 1_200;
pub const MAX_EXECUTIVE_ENERGY: f64 = 300.0;
pub const ELECTRIFICATION_POUNDS_COST: f64 = 5_000_000.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era5UnlockMetrics {
    pub opened_provinces_count: usize,
    pub great_plains_tier: u8,
    pub rainforest_tier: u8,
    pub desert_opened: bool,
    pub polar_opened: bool,
    pub volcanic_opened: bool,
    pub azure_opened: bool,
    pub heavy_industry_batches: u64,
    pub ordnance_sets_produced: u64,
    pub futures_profitable_closes: u64,
    pub futures_insider_steals: u64,
    pub unlocked_techs_count: usize,
    pub railway_tech_unlocked: bool,
    pub petro_refining_unlocked: bool,
    pub special_metallurgy_unlocked: bool,
    pub quant_finance_tech_unlocked: bool,
    pub grand_arch_tech_unlocked: bool,
    pub railways_built_count: usize,
    pub governors_assigned_count: usize,
    pub active_policy_slots_count: usize,
    pub frontier_stage_cleared: u32,
    pub has_unification_emblem: bool,
    pub museum_wings_displayed: usize,
    pub canal_stage: u8,
    pub completed_megaprojects_count: usize,
    pub completed_wonders_count: usize,
    pub electrification_charter_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Era5SecondaryGates {
    pub high_tier_provinces_ready: bool,
    pub futures_5x_ready: bool,
    pub peaceful_assimilation_ready: bool,
    pub world_wonders_ready: bool,
    pub electrification_expo_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Era5State {
    pub unlocked: bool,
    pub treasury_pounds: BigNumber,
    pub era5_total_pounds_earned: BigNumber,
    pub soft_power: f64,
    pub total_soft_power_earned: f64,
    pub executive_energy: f64,
    pub workforce: WorkforcePool,
    pub active_preset: String,
    pub provinces: ProvincesState,
    pub futures_warehouse: FuturesWarehouseState,
    pub industry_railway: IndustryRailwayState,
    pub cabinet_diplomacy: CabinetDiplomacyState,
    pub voyage_frontier: VoyageFrontierState,
    pub wonders: WondersState,
    pub progression: Era5ProgressionState,
    pub unlock_metrics: Era5UnlockMetrics,
    pub goods: HashMap<String, u64>,
    pub clues: HashMap<String, u64>,
    pub clue_futures_cooldown_secs: f64,
    pub last_pounds_rate_per_sec: f64,
}

impl Default for Era5State {
    fn default() -> Self {
        Self {
            unlocked: false,
            treasury_pounds: BigNumber::zero(),
            era5_total_pounds_earned: BigNumber::zero(),
            soft_power: 0.0,
            total_soft_power_earned: 0.0,
            executive_energy: 0.0,
            workforce: WorkforcePool {
                pool_id: "era5_empire".to_string(),
                display_name: "帝国编制".to_string(),
                housing_level: 0,
                total_capacity: ERA5_BASE_WORKFORCE,
                allocations: HashMap::new(),
                morale_ration_enabled: false,
            },
            active_preset: "balanced".to_string(),
            provinces: ProvincesState::default(),
            futures_warehouse: FuturesWarehouseState::default(),
            industry_railway: IndustryRailwayState::default(),
            cabinet_diplomacy: CabinetDiplomacyState::default(),
            voyage_frontier: VoyageFrontierState::default(),
            wonders: WondersState::default(),
            progression: Era5ProgressionState::default(),
            unlock_metrics: Era5UnlockMetrics::default(),
            goods: HashMap::new(),
            clues: HashMap::new(),
            clue_futures_cooldown_secs: 0.0,
            last_pounds_rate_per_sec: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5OverviewPanelDto {
    pub unlocked: bool,
    pub treasury_pounds_display: String,
    pub treasury_pounds_raw: f64,
    pub era5_earned_display: String,
    pub era5_rate_display: String,
    pub soft_power: f64,
    pub total_soft_power_earned: f64,
    pub executive_energy: u32,
    pub executive_energy_max: u32,
    pub active_preset: String,
    pub opened_provinces_count: usize,
    pub workforce: WorkforceOverviewDto,
    pub unlocked_tabs: Vec<String>,
    pub next_unlock_hint: Option<String>,
    pub secondary_gates: Era5SecondaryGates,
}

impl Era5State {
    /// Adds earned Treasury Pounds and counts toward Era 5 §2.5 unlock thresholds.
    pub fn add_pounds(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.treasury_pounds.to_f64_clamped() + amount;
        self.treasury_pounds = BigNumber::from_f64(next);
        let earned = self.era5_total_pounds_earned.to_f64_clamped() + amount;
        self.era5_total_pounds_earned = BigNumber::from_f64(earned);
    }

    /// Adds converted starting pounds or refunds WITHOUT counting toward unlock thresholds.
    pub fn add_starting_pounds(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.treasury_pounds.to_f64_clamped() + amount;
        self.treasury_pounds = BigNumber::from_f64(next);
    }

    pub fn spend_pounds(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        let cur = self.treasury_pounds.to_f64_clamped();
        if cur + 1e-6 < amount {
            return false;
        }
        self.treasury_pounds = BigNumber::from_f64((cur - amount).max(0.0));
        true
    }

    pub fn add_soft_power(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.soft_power += amount;
            self.total_soft_power_earned += amount;
        }
    }

    pub fn spend_soft_power(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        if self.soft_power + 1e-6 < amount {
            return false;
        }
        self.soft_power = (self.soft_power - amount).max(0.0);
        true
    }

    pub fn add_executive_energy(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.executive_energy = (self.executive_energy + amount).min(MAX_EXECUTIVE_ENERGY);
        }
    }

    pub fn sync_province_metrics(&mut self) {
        self.provinces.ensure_initialized();
        self.futures_warehouse.ensure_initialized();
        self.industry_railway.ensure_initialized();
        self.cabinet_diplomacy.ensure_initialized();
        self.wonders.ensure_initialized();
        self.unlock_metrics.railways_built_count = self.industry_railway.built_railways.len();
        self.unlock_metrics.governors_assigned_count = self.industry_railway.governors.len();
        self.unlock_metrics.heavy_industry_batches = self.industry_railway.total_heavy_batches;
        self.unlock_metrics.ordnance_sets_produced = self.industry_railway.ordnance_sets_produced;
        self.unlock_metrics.futures_profitable_closes = self.futures_warehouse.profitable_closes;
        self.unlock_metrics.active_policy_slots_count =
            self.cabinet_diplomacy.active_policy_ids.len();
        self.unlock_metrics.futures_insider_steals =
            self.cabinet_diplomacy.futures_insider_steals;
        self.unlock_metrics.museum_wings_displayed =
            self.cabinet_diplomacy.displayed_museum_wings.len();
        self.unlock_metrics.frontier_stage_cleared = self.voyage_frontier.max_stage_cleared;
        self.unlock_metrics.has_unification_emblem = self.voyage_frontier.has_unification_emblem;
        self.unlock_metrics.canal_stage = self.wonders.canal_stage();
        self.unlock_metrics.completed_megaprojects_count =
            self.wonders.completed_megaprojects_count();
        self.unlock_metrics.completed_wonders_count = self.wonders.completed_wonders_count();
        self.unlock_metrics.unlocked_techs_count = self.progression.unlocked_techs.len();
        self.unlock_metrics.railway_tech_unlocked =
            self.progression.has_tech("e5_railway_tech");
        if self.progression.has_tech("e5_petro_refining") {
            self.unlock_metrics.petro_refining_unlocked = true;
        }
        if self.progression.has_tech("e5_special_metallurgy") {
            self.unlock_metrics.special_metallurgy_unlocked = true;
        }
        self.unlock_metrics.quant_finance_tech_unlocked =
            self.progression.has_tech("e5_quant_finance");
        self.unlock_metrics.grand_arch_tech_unlocked =
            self.progression.has_tech("e5_grand_architecture");
        self.unlock_metrics.electrification_charter_completed =
            self.progression.electrification_charter_completed;
        if self.industry_railway.petro_batches_count() >= 1 {
            self.unlock_metrics.petro_refining_unlocked = true;
        }
        if self.industry_railway.rare_metal_batches_count() >= 1 {
            self.unlock_metrics.special_metallurgy_unlocked = true;
        }

        let cap = self
            .provinces
            .total_population_capacity(self.unlock_metrics.railways_built_count);
        self.workforce.total_capacity = cap;
        self.workforce.enforce_invariant();

        let opened = self
            .provinces
            .provinces
            .iter()
            .filter(|p| p.unlocked)
            .count();
        self.unlock_metrics.opened_provinces_count = opened;
        self.unlock_metrics.great_plains_tier = self.provinces.tier_of("great_plains");
        self.unlock_metrics.rainforest_tier = self.provinces.tier_of("equatorial_rainforest");
        self.unlock_metrics.desert_opened = self.provinces.is_unlocked("golden_desert");
        self.unlock_metrics.polar_opened = self.provinces.is_unlocked("polar_tundra");
        self.unlock_metrics.volcanic_opened = self.provinces.is_unlocked("volcanic_islands");
        self.unlock_metrics.azure_opened = self.provinces.is_unlocked("azure_archipelago");
        self.sync_compendium_and_inspirations();
    }

    pub fn sync_compendium_and_inspirations(&mut self) {
        // Auto-discover compendium entries from owned/completed entities across all Era 5 systems.
        for g_id in self.goods.keys() {
            if g_id.starts_with("good_") {
                let rid = g_id.trim_start_matches("good_");
                self.progression.discover_entry(&format!("cmp_{rid}"));
            } else {
                self.progression.discover_entry(&format!("cmp_{g_id}"));
            }
        }
        for rid in &self.industry_railway.built_railways {
            self.progression.discover_entry(&format!("cmp_{rid}"));
        }
        for tid in &self.industry_railway.owned_trains {
            self.progression.discover_entry(&format!("cmp_{tid}"));
        }
        for nid in &self.cabinet_diplomacy.hired_notables {
            self.progression.discover_entry(&format!("cmp_{nid}"));
        }
        for pid in &self.cabinet_diplomacy.unlocked_policies {
            self.progression.discover_entry(&format!("cmp_{pid}"));
        }
        for syn in self.cabinet_diplomacy.active_synergies() {
            self.progression.discover_entry(&format!("cmp_{}", syn.id));
        }
        for (nid, rt) in &self.cabinet_diplomacy.neighbors {
            if rt.assimilated {
                self.progression.discover_entry(&format!("cmp_{nid}"));
            }
        }
        for (sid, &cnt) in &self.voyage_frontier.owned_ships {
            if cnt > 0 {
                self.progression.discover_entry(&format!("cmp_{sid}"));
            }
        }
        for isl in &self.voyage_frontier.discovered_islands {
            self.progression.discover_entry(&format!("cmp_{isl}"));
        }
        for (uid, &cnt) in &self.voyage_frontier.army_units {
            if cnt > 0 {
                self.progression.discover_entry(&format!("cmp_{uid}"));
            }
        }
        let max_st = self.voyage_frontier.max_stage_cleared;
        for th_idx in 1..=(max_st / 10) {
            self.progression
                .discover_entry(&format!("cmp_boss_{th_idx}"));
        }
        for (mid, rt) in &self.wonders.megaprojects {
            if rt.completed_stages > 0 {
                self.progression.discover_entry(&format!("cmp_{mid}"));
            }
        }
        for (wid, rt) in &self.wonders.wonders {
            if rt.completed_stages > 0 {
                self.progression.discover_entry(&format!("cmp_{wid}"));
            }
        }

        // Check behavioral triggers for hidden inspirations.
        let all_6_max = self
            .provinces
            .provinces
            .iter()
            .filter(|p| p.unlocked && p.tier >= 6)
            .count()
            >= 6;
        if all_6_max {
            self.progression.unlock_inspiration("insp_01");
        }
        if self.industry_railway.built_railways.len() >= 12
            && self.industry_railway.owned_trains.len() >= 8
        {
            self.progression.unlock_inspiration("insp_03");
        }
        if self.wonders.completed_megaprojects_count() >= 6 {
            self.progression.unlock_inspiration("insp_09");
        }
        if self.futures_warehouse.profitable_closes >= 1 {
            self.progression.unlock_inspiration("insp_11");
        }
        if self.industry_railway.synthetic_fertilizer_batches >= 1 {
            self.progression.unlock_inspiration("insp_15");
        }
        let assimilated_cnt = self
            .cabinet_diplomacy
            .neighbors
            .values()
            .filter(|n| n.assimilated)
            .count();
        if assimilated_cnt >= 3 {
            self.progression.unlock_inspiration("insp_21");
        }
        if self.cabinet_diplomacy.active_synergies().len() >= 6 {
            self.progression.unlock_inspiration("insp_22");
        }
        if self.voyage_frontier.max_stage_cleared >= 100 {
            self.progression.unlock_inspiration("insp_32");
        }
        if self.wonders.hanging_gardens_completed() {
            self.progression.unlock_inspiration("insp_34");
        }
        if self.wonders.great_library_completed() {
            self.progression.unlock_inspiration("insp_35");
        }
    }

    pub fn milestone_metrics(&self) -> Era5MilestoneMetrics {
        let provinces_tier: f64 = self
            .provinces
            .provinces
            .iter()
            .filter(|p| p.unlocked)
            .map(|p| p.tier as f64)
            .sum();
        let wonders_projects: f64 = self
            .wonders
            .megaprojects
            .values()
            .chain(self.wonders.wonders.values())
            .map(|c| c.completed_stages as f64)
            .sum();
        Era5MilestoneMetrics {
            pounds_earned: self.era5_total_pounds_earned.to_f64_clamped(),
            provinces_tier,
            heavy_batches: self.industry_railway.total_heavy_batches as f64,
            futures_trades: self.futures_warehouse.profitable_closes as f64,
            railways_trains: (self.industry_railway.built_railways.len()
                + self.industry_railway.owned_trains.len()) as f64,
            techs_unlocked: self.progression.unlocked_techs.len() as f64,
            frontier_stages: self.voyage_frontier.max_stage_cleared as f64,
            voyage_islands: self.voyage_frontier.discovered_islands.len() as f64,
            diplomacy_museum: self.total_soft_power_earned,
            wonders_projects,
        }
    }

    pub fn profession_cap(&self, profession_id: &str) -> Option<u32> {
        provinces_railways_catalog()
            .imperial_professions
            .iter()
            .find(|p| p.id == profession_id)
            .map(|p| p.default_cap.min(self.workforce.total_capacity))
    }

    pub fn allocate_workforce(&mut self, profession_id: &str, delta: i32) -> Result<u32, String> {
        let cap = self
            .profession_cap(profession_id)
            .ok_or_else(|| format!("未知帝国工种：{profession_id}"))?;
        self.workforce.allocate_delta(profession_id, delta, cap)
    }

    pub fn fill_workforce(&mut self, profession_id: &str) -> Result<u32, String> {
        let cap = self
            .profession_cap(profession_id)
            .ok_or_else(|| format!("未知帝国工种：{profession_id}"))?;
        Ok(self.workforce.fill_node(profession_id, cap))
    }

    pub fn reclaim_idle_workforce(&mut self) -> u32 {
        let cleared = self.workforce.allocated_total();
        self.workforce.allocations.clear();
        cleared
    }

    pub fn apply_workforce_preset(&mut self, preset_id: &str) -> Result<String, String> {
        let cat = provinces_railways_catalog();
        let preset = cat
            .workforce_presets
            .iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| format!("未知帝国排班预设：{preset_id}"))?;
        let total_weight: u32 = preset.weights.values().sum();
        if total_weight == 0 {
            return Err("帝国排班预设权重为空".to_string());
        }
        self.workforce.allocations.clear();
        let cap_total = self.workforce.total_capacity;
        let mut weighted: Vec<(&str, u32, u32, f64)> = Vec::new();
        for prof in &cat.imperial_professions {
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

    pub fn open_province(&mut self, province_id: &str) -> Result<String, String> {
        self.provinces.ensure_initialized();
        let cost = self
            .provinces
            .can_open_province(province_id, &self.unlock_metrics)?;
        if !self.spend_pounds(cost) {
            return Err(format!("国库金镑不足，开拓行省需要 {cost:.0} 金镑"));
        }
        let name = self.provinces.commit_open_province(province_id)?;
        *self.clues.entry("clue_geology".to_string()).or_insert(0) += 1;
        self.sync_province_metrics();
        Ok(name)
    }

    pub fn upgrade_province(&mut self, province_id: &str) -> Result<(String, u8), String> {
        self.provinces.ensure_initialized();
        let (next_tier, cost) = self.provinces.upgrade_province_cost(province_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，升至 {next_tier} 阶需要 {cost:.0} 金镑"
            ));
        }
        let res = self.provinces.commit_upgrade_province(province_id)?;
        *self.clues.entry("clue_geology".to_string()).or_insert(0) += 1;
        self.sync_province_metrics();
        Ok(res)
    }

    pub fn build_province_counter_facility(&mut self, province_id: &str) -> Result<String, String> {
        self.provinces.ensure_initialized();
        let (fac_name, cost) = self.provinces.counter_facility_cost(province_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，建造「{fac_name}」需要 {cost:.0} 金镑"
            ));
        }
        self.provinces.commit_counter_facility(province_id)
    }

    pub fn harvest_provinces(&mut self) -> (f64, u64) {
        let (pounds, goods, count) = self.provinces.harvest_all();
        if pounds > 0.0 {
            self.add_pounds(pounds);
        }
        for (good_id, qty) in goods {
            *self.goods.entry(good_id).or_insert(0) += qty;
        }
        (pounds, count)
    }

    /// Strict §2.5 acyclic AND-gated 11-tab unlocking.
    /// `e5_compendium` is unlocked from Day 57 entry, and `wonders` precedes `ocean_voyage`.
    pub fn unlocked_tabs(&self) -> Vec<String> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era5_total_pounds_earned.to_f64_clamped();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let charter = m.electrification_charter_completed;

        let mut tabs = vec![
            "provinces".to_string(),
            "imperial_warehouse".to_string(),
            "e5_compendium".to_string(),
        ];

        // 4. 石化与稀金属重工: 大平原与雨林均 >= 2 阶 且 编制 >= 80 且 时代 5 新增金镑 >= 50,000
        if charter
            || (m.great_plains_tier >= 2
                && m.rainforest_tier >= 2
                && pop >= 80
                && earned >= 50_000.0)
        {
            tabs.push("heavy_industry".to_string());
        }

        // 5. 邦国科技: 重工 >= 40 批 且 期货盈利平仓 >= 3 且 时代 5 新增金镑 >= 20,000
        if charter
            || (m.heavy_industry_batches >= 40
                && m.futures_profitable_closes >= 3
                && earned >= 20_000.0)
        {
            tabs.push("e5_tech".to_string());
        }

        // 6. 跨省铁路与总督AI: 开拓黄金沙漠绿洲 且 时代 5 科技 >= 10 且 编制 >= 150
        if charter || (m.desert_opened && m.unlocked_techs_count >= 10 && pop >= 150) {
            tabs.push("railways_governors".to_string());
        }

        // 7. 内阁政体与国策: 跨省铁路 >= 3 且 行省总督 >= 2 且 时代 5 新增金镑 >= 500,000
        if charter
            || (m.railways_built_count >= 3
                && m.governors_assigned_count >= 2
                && earned >= 500_000.0)
        {
            tabs.push("cabinet_policy".to_string());
        }

        // 8. 百关铁血边疆: 现代化装备 >= 20 套 且 时代 5 科技 >= 25 且 编制 >= 240
        if charter
            || (m.ordnance_sets_produced >= 20 && m.unlocked_techs_count >= 25 && pop >= 240)
        {
            tabs.push("frontier".to_string());
        }

        // 9. 外交谍战与博物院: 通关边疆 >= 20 关 且 激活国策 >= 4 槽 且 时代 5 新增金镑 >= 1,800,000
        if charter
            || (m.frontier_stage_cleared >= 20
                && m.active_policy_slots_count >= 4
                && earned >= 1_800_000.0)
        {
            tabs.push("diplomacy_museum".to_string());
        }

        // 10. 大工程与世界奇观 (排在远洋舰队之前): 已开拓 >= 4 行省（含极地雪原） 且 边疆 >= 35 关 且 编制 >= 360
        if charter
            || (m.opened_provinces_count >= 4
                && m.polar_opened
                && m.frontier_stage_cleared >= 35
                && pop >= 360)
        {
            tabs.push("wonders".to_string());
        }

        // 11. 大航海远洋舰队: 开拓沧溟群岛 且 博物院展馆 >= 2 馆 且 时代 5 科技 >= 45
        if charter
            || (m.azure_opened && m.museum_wings_displayed >= 2 && m.unlocked_techs_count >= 45)
        {
            tabs.push("ocean_voyage".to_string());
        }

        tabs
    }

    pub fn unlock_roadmap(&self) -> Vec<UnlockRoadmapItemDto> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era5_total_pounds_earned.to_f64_clamped();
        let earned_s = BigNumber::from_f64(earned).format_short();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let tabs = self.unlocked_tabs();
        let has = |id: &str| tabs.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "heavy_industry".to_string(),
                tab_name: "石化与稀金属重工".to_string(),
                unlocked: has("heavy_industry"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("大平原 {}/2 阶", m.great_plains_tier),
                        met: m.great_plains_tier >= 2,
                        source_hint: Some("在「六大生态行省」升级丰饶大平原".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("赤道雨林 {}/2 阶", m.rainforest_tier),
                        met: m.rainforest_tier >= 2,
                        source_hint: Some("在「六大生态行省」升级赤道雨林".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("编制 {pop}/80"),
                        met: pop >= 80,
                        source_hint: Some("提升行省阶位扩充帝国编制上限".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金镑 {earned_s}/50k"),
                        met: earned >= 50_000.0,
                        source_hint: Some("通过行省产出与期货交易累计".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "e5_tech".to_string(),
                tab_name: "邦国科技".to_string(),
                unlocked: has("e5_tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("重工批次 {}/40", m.heavy_industry_batches),
                        met: m.heavy_industry_batches >= 40,
                        source_hint: Some("在「石化与稀金属重工」派驻队列生产".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("期货盈利平仓 {}/3", m.futures_profitable_closes),
                        met: m.futures_profitable_closes >= 3,
                        source_hint: Some("在「帝国大仓与期货终端」盈利平仓".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金镑 {earned_s}/20k"),
                        met: earned >= 20_000.0,
                        source_hint: Some("累计帝国国库金镑收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "railways_governors".to_string(),
                tab_name: "跨省铁路与总督AI".to_string(),
                unlocked: has("railways_governors"),
                conditions: vec![
                    UnlockConditionDto {
                        label: "开拓黄金沙漠绿洲".to_string(),
                        met: m.desert_opened,
                        source_hint: Some("大平原 3 阶 + 铁路科技后在行省页开拓".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("邦国科技 {}/10", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 10,
                        source_hint: Some("在「邦国科技」研发 10 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("编制 {pop}/150"),
                        met: pop >= 150,
                        source_hint: Some("提升行省阶位扩充编制".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "cabinet_policy".to_string(),
                tab_name: "内阁政体与国策".to_string(),
                unlocked: has("cabinet_policy"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("跨省铁路 {}/3", m.railways_built_count),
                        met: m.railways_built_count >= 3,
                        source_hint: Some("在「跨省铁路与总督AI」铺设 3 条干线".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("行省总督 {}/2", m.governors_assigned_count),
                        met: m.governors_assigned_count >= 2,
                        source_hint: Some("为 2 个行省委任总督模板".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金镑 {earned_s}/500k"),
                        met: earned >= 500_000.0,
                        source_hint: Some("累计帝国国库金镑收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "frontier".to_string(),
                tab_name: "百关铁血边疆".to_string(),
                unlocked: has("frontier"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("军工装备 {}/20", m.ordnance_sets_produced),
                        met: m.ordnance_sets_produced >= 20,
                        source_hint: Some("在「石化与稀金属重工」制造军工装备".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("邦国科技 {}/25", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 25,
                        source_hint: Some("在「邦国科技」研发 25 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("编制 {pop}/240"),
                        met: pop >= 240,
                        source_hint: Some("提升行省与铁路扩充编制".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "diplomacy_museum".to_string(),
                tab_name: "外交谍战与博物院".to_string(),
                unlocked: has("diplomacy_museum"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("边疆战区 {}/20 关", m.frontier_stage_cleared),
                        met: m.frontier_stage_cleared >= 20,
                        source_hint: Some("在「百关铁血边疆」推进至第 20 关".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("激活国策 {}/4 槽", m.active_policy_slots_count),
                        met: m.active_policy_slots_count >= 4,
                        source_hint: Some("在「内阁政体与国策」装配 4 项国策".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金镑 {earned_s}/1.8M"),
                        met: earned >= 1_800_000.0,
                        source_hint: Some("累计帝国国库金镑收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "wonders".to_string(),
                tab_name: "大工程与世界奇观".to_string(),
                unlocked: has("wonders"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("已开拓行省 {}/4（含极地）", m.opened_provinces_count),
                        met: m.opened_provinces_count >= 4 && m.polar_opened,
                        source_hint: Some("通关边疆 20 关并解锁石油精炼后开拓极地雪原".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("边疆战区 {}/35 关", m.frontier_stage_cleared),
                        met: m.frontier_stage_cleared >= 35,
                        source_hint: Some("在「百关铁血边疆」推进至第 35 关".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("编制 {pop}/360"),
                        met: pop >= 360,
                        source_hint: Some("提升行省阶位与铁路扩充编制".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "ocean_voyage".to_string(),
                tab_name: "大航海远洋舰队".to_string(),
                unlocked: has("ocean_voyage"),
                conditions: vec![
                    UnlockConditionDto {
                        label: "开拓沧溟群岛".to_string(),
                        met: m.azure_opened,
                        source_hint: Some("建成《跨陆大运河》阶段 2 后在行省页开拓".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("博物院展馆 {}/2 馆", m.museum_wings_displayed),
                        met: m.museum_wings_displayed >= 2,
                        source_hint: Some("在「外交谍战与博物院」点亮 2 座展馆".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("邦国科技 {}/45", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 45,
                        source_hint: Some("在「邦国科技」研发 45 项科技".to_string()),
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

    pub fn secondary_gates(&self) -> Era5SecondaryGates {
        let earned = self.era5_total_pounds_earned.to_f64_clamped();
        let m = &self.unlock_metrics;
        Era5SecondaryGates {
            high_tier_provinces_ready: m.polar_opened || m.volcanic_opened || m.azure_opened,
            futures_5x_ready: m.futures_profitable_closes >= 15
                && m.futures_insider_steals >= 2
                && m.quant_finance_tech_unlocked,
            peaceful_assimilation_ready: m.museum_wings_displayed >= 2
                && self.total_soft_power_earned >= 900.0,
            world_wonders_ready: m.completed_megaprojects_count >= 3
                && m.grand_arch_tech_unlocked
                && earned >= 1_500_000.0,
            electrification_expo_ready: self.workforce.total_capacity >= 700
                && m.unlocked_techs_count >= 110
                && m.has_unification_emblem
                && m.completed_wonders_count >= 1
                && m.completed_megaprojects_count >= 6
                && self.treasury_pounds.to_f64_clamped() >= ELECTRIFICATION_POUNDS_COST,
        }
    }

    pub fn unlocked_futures_tier_and_leverage(&self) -> (u8, u8) {
        let tabs = self.unlocked_tabs();
        let sec = self.secondary_gates();
        if sec.futures_5x_ready {
            (3, 5)
        } else if tabs.iter().any(|t| t == "heavy_industry") {
            (2, 3)
        } else {
            (1, 3)
        }
    }

    pub fn sell_all_overflow(&mut self) -> (u64, f64) {
        let guard = self.industry_railway.cold_chain_guard_pct();
        let (units, pounds) = self
            .futures_warehouse
            .sell_all_overflow(&mut self.goods, guard);
        if pounds > 0.0 {
            self.add_pounds(pounds);
        }
        (units, pounds)
    }

    pub fn open_futures_position(
        &mut self,
        contract_id: &str,
        is_long: bool,
        leverage: u8,
        margin_pounds: f64,
        take_profit_pct: Option<f64>,
        stop_loss_pct: Option<f64>,
    ) -> Result<(u64, f64), String> {
        let (tier, max_lev) = self.unlocked_futures_tier_and_leverage();
        let cur_pounds = self.treasury_pounds.to_f64_clamped();
        let (pos_id, debit) = self.futures_warehouse.open_position(
            contract_id,
            is_long,
            leverage,
            margin_pounds,
            take_profit_pct,
            stop_loss_pct,
            tier,
            max_lev,
        )?;
        if cur_pounds + 1e-6 < debit {
            self.futures_warehouse.positions.retain(|p| p.id != pos_id);
            return Err(format!("国库金镑不足，开仓需保证金与手续费合计 {debit:.0} 金镑"));
        }
        self.spend_pounds(debit);
        Ok((pos_id, debit))
    }

    pub fn close_futures_position(&mut self, pos_id: u64) -> Result<(f64, f64, bool), String> {
        let margin_pounds = self
            .futures_warehouse
            .positions
            .iter()
            .find(|p| p.id == pos_id)
            .map(|p| p.margin_pounds)
            .unwrap_or(0.0);
        let (principal_return, net_profit, is_profitable) =
            self.futures_warehouse.close_position(pos_id)?;
        // Margin principal return MUST NOT count toward era5_total_pounds_earned.
        if principal_return > 0.0 {
            self.add_starting_pounds(principal_return);
        }
        if net_profit > 0.0 {
            self.add_pounds(net_profit);
            if net_profit >= margin_pounds * 0.10
                && net_profit >= 500.0
                && self.clue_futures_cooldown_secs <= 0.0
            {
                *self.clues.entry("clue_futures".to_string()).or_insert(0) += 1;
                self.clue_futures_cooldown_secs = 600.0;
            }
        }
        self.sync_province_metrics();
        Ok((principal_return, net_profit, is_profitable))
    }

    pub fn activate_futures_insider_lock(&mut self) -> Result<(), String> {
        if self.executive_energy + 1e-6 < INSIDER_LOCK_COST {
            return Err(format!(
                "行政执行力不足，期货内幕锁盘需要 {INSIDER_LOCK_COST:.0} 点（当前 {:.0}）",
                self.executive_energy
            ));
        }
        self.executive_energy = (self.executive_energy - INSIDER_LOCK_COST).max(0.0);
        self.futures_warehouse.activate_insider_lock();
        Ok(())
    }

    pub fn upgrade_heavy_industry_queues(&mut self, line_id: &str) -> Result<(String, u8), String> {
        self.industry_railway.ensure_initialized();
        let (next_q, cost) = self.industry_railway.upgrade_line_queues_cost(line_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，扩建至 {next_q} 条并行队列需要 {cost:.0} 金镑"
            ));
        }
        self.industry_railway.commit_upgrade_line_queues(line_id)
    }

    pub fn build_railway(&mut self, railway_id: &str) -> Result<String, String> {
        self.provinces.ensure_initialized();
        let opened: Vec<String> = self
            .provinces
            .provinces
            .iter()
            .filter(|p| p.unlocked)
            .map(|p| p.province_id.clone())
            .collect();
        let (name, cost) = self
            .industry_railway
            .build_railway_cost(railway_id, &opened)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，铺设铁路「{name}」需要 {cost:.0} 金镑"
            ));
        }
        let built_name = self.industry_railway.commit_build_railway(railway_id)?;
        self.sync_province_metrics();
        Ok(built_name)
    }

    pub fn buy_train(&mut self, train_id: &str) -> Result<String, String> {
        let (name, cost) = self.industry_railway.buy_train_cost(train_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，购置专列「{name}」需要 {cost:.0} 金镑"
            ));
        }
        self.industry_railway.commit_buy_train(train_id)
    }

    pub fn assign_governor(&mut self, province_id: &str, template_id: &str) -> Result<String, String> {
        self.provinces.ensure_initialized();
        let unlocked = self.provinces.is_unlocked(province_id);
        let tpl_name = self
            .industry_railway
            .assign_governor(province_id, template_id, unlocked)?;
        if let Some(inst) = self.provinces.instance_mut(province_id) {
            inst.governor_template_id = Some(template_id.to_string());
        }
        self.sync_province_metrics();
        Ok(tpl_name)
    }

    pub fn unlock_policy(&mut self, policy_id: &str) -> Result<String, String> {
        let (_name, cost) = self.cabinet_diplomacy.unlock_policy_cost(policy_id)?;
        if !self.spend_soft_power(cost) {
            return Err(format!("文化软实力不足，解锁该国策需要 {cost:.0} 点"));
        }
        self.cabinet_diplomacy.commit_unlock_policy(policy_id)
    }

    pub fn hire_notable(&mut self, notable_id: &str) -> Result<String, String> {
        let (name, cost) = self.cabinet_diplomacy.hire_notable_cost(notable_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!("国库金镑不足，招募「{name}」需要 {cost:.0} 金镑"));
        }
        self.cabinet_diplomacy.commit_hire_notable(notable_id)
    }

    pub fn diplomacy_action(&mut self, neighbor_id: &str, action: &str) -> Result<String, String> {
        self.cabinet_diplomacy.ensure_initialized();
        let cost = self.cabinet_diplomacy.diplomacy_action_cost_and_check(
            neighbor_id,
            action,
            self.soft_power,
        )?;
        if cost > 0.0 && !self.spend_pounds(cost) {
            return Err(format!("国库金镑不足，外交互动需要 {cost:.0} 金镑"));
        }
        self.cabinet_diplomacy
            .commit_diplomacy_action(neighbor_id, action)
    }

    pub fn start_spy_mission(
        &mut self,
        mission_id: &str,
        neighbor_id: &str,
    ) -> Result<String, String> {
        self.cabinet_diplomacy.ensure_initialized();
        let spy_wf = self.workforce.allocated_on("prof_intelligence");
        let (name, dur, cost) = self.cabinet_diplomacy.start_spy_mission_cost(
            mission_id,
            neighbor_id,
            spy_wf,
        )?;
        if !self.spend_pounds(cost) {
            return Err(format!("国库金镑不足，派遣特工执行「{name}」需要 {cost:.0} 金镑"));
        }
        self.cabinet_diplomacy
            .commit_start_spy_mission(mission_id, neighbor_id, dur);
        Ok(name)
    }

    pub fn activate_spy_lightning(&mut self) -> Result<Vec<String>, String> {
        if self.executive_energy + 1e-6 < SPY_LIGHTNING_COST {
            return Err(format!(
                "行政执行力不足，特工闪电行动需要 {SPY_LIGHTNING_COST:.0} 点（当前 {:.0}）",
                self.executive_energy
            ));
        }
        let (names, soft_gain) = self.cabinet_diplomacy.lightning_spy_complete()?;
        self.executive_energy = (self.executive_energy - SPY_LIGHTNING_COST).max(0.0);
        if soft_gain > 0.0 {
            self.add_soft_power(soft_gain);
        }
        self.sync_province_metrics();
        Ok(names)
    }

    pub fn display_museum_wing(
        &mut self,
        wing_id: &str,
        counts: CrossEraMuseumCounts,
    ) -> Result<(String, f64), String> {
        let (name, burst) = self.cabinet_diplomacy.display_museum_wing(wing_id, counts)?;
        if burst > 0.0 {
            self.add_soft_power(burst);
        }
        self.sync_province_metrics();
        Ok((name, burst))
    }

    pub fn build_ship(&mut self, ship_id: &str) -> Result<String, String> {
        let (name, cost) = self.voyage_frontier.build_ship_cost(ship_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!("国库金镑不足，建造「{name}」需要 {cost:.0} 金镑"));
        }
        self.voyage_frontier.commit_build_ship(ship_id)
    }

    pub fn dispatch_fleet(&mut self, ship_id: &str, sea_id: &str) -> Result<String, String> {
        let fleet_wf = self.workforce.allocated_on("prof_ocean_fleet");
        self.voyage_frontier.dispatch_fleet(ship_id, sea_id, fleet_wf)
    }

    pub fn collect_voyage_rewards(&mut self) -> f64 {
        let pounds = self.voyage_frontier.collect_voyage_rewards();
        if pounds > 0.0 {
            self.add_pounds(pounds);
        }
        pounds
    }

    pub fn activate_fleet_surge(&mut self) -> Result<usize, String> {
        if self.executive_energy + 1e-6 < BARRAGE_OR_SURGE_ENERGY_COST {
            return Err(format!(
                "行政执行力不足，远洋急航需要 {BARRAGE_OR_SURGE_ENERGY_COST:.0} 点（当前 {:.0}）",
                self.executive_energy
            ));
        }
        let count = self.voyage_frontier.surge_all_fleets()?;
        self.executive_energy = (self.executive_energy - BARRAGE_OR_SURGE_ENERGY_COST).max(0.0);
        Ok(count)
    }

    pub fn recruit_army_unit(&mut self, unit_id: &str) -> Result<String, String> {
        let (name, cost) = self.voyage_frontier.recruit_army_unit_cost(unit_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!("国库金镑不足，招募「{name}」需要 {cost:.0} 金镑"));
        }
        self.voyage_frontier.commit_recruit_army_unit(unit_id)
    }

    pub fn collect_frontier_rewards(&mut self) -> f64 {
        let pounds = self.voyage_frontier.collect_frontier_rewards();
        if pounds > 0.0 {
            self.add_pounds(pounds);
        }
        pounds
    }

    pub fn start_megaproject_stage(&mut self, project_id: &str) -> Result<(String, u8), String> {
        self.wonders.ensure_initialized();
        let (name, next_st, cost) = self.wonders.start_megaproject_stage_cost(project_id)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，开启《{name}》第 {next_st} 阶段需要 {cost:.0} 金镑"
            ));
        }
        self.wonders.commit_start_megaproject_stage(project_id)
    }

    pub fn start_wonder_stage(&mut self, wonder_id: &str) -> Result<(String, u8), String> {
        self.wonders.ensure_initialized();
        let ready = self.secondary_gates().world_wonders_ready;
        let (name, next_st, cost) = self.wonders.start_wonder_stage_cost(wonder_id, ready)?;
        if !self.spend_pounds(cost) {
            return Err(format!(
                "国库金镑不足，动工《{name}》第 {next_st} 阶段需要 {cost:.0} 金镑"
            ));
        }
        self.wonders.commit_start_wonder_stage(wonder_id)
    }

    pub fn activate_wonder_rush(&mut self) -> Result<usize, String> {
        if self.executive_energy + 1e-6 < WONDER_RUSH_ENERGY_COST {
            return Err(format!(
                "行政执行力不足，奇观与大工程紧急督办需要 {WONDER_RUSH_ENERGY_COST:.0} 点（当前 {:.0}）",
                self.executive_energy
            ));
        }
        let rushed = self.wonders.rush_all_constructions()?;
        self.executive_energy = (self.executive_energy - WONDER_RUSH_ENERGY_COST).max(0.0);
        self.sync_province_metrics();
        Ok(rushed)
    }

    pub fn unlock_tech(&mut self, tech_id: &str) -> Result<String, String> {
        let def = self.progression.unlock_tech_check(tech_id)?;
        if !self.spend_pounds(def.cost_pounds) {
            return Err(format!(
                "国库金镑不足，研发「{}」需要 {:.0} 金镑",
                def.name, def.cost_pounds
            ));
        }
        self.progression.commit_unlock_tech(def);
        self.sync_province_metrics();
        Ok(def.name.clone())
    }

    pub fn claim_milestone(&mut self, milestone_id: &str) -> Result<(String, f64), String> {
        let metrics = self.milestone_metrics();
        let (name, reward) = self.progression.claim_milestone(milestone_id, &metrics)?;
        if reward > 0.0 {
            self.add_pounds(reward);
        }
        Ok((name, reward))
    }

    pub fn use_clue(&mut self, clue_id: &str) -> Result<String, String> {
        let (msg, overflow_pounds) = self.progression.use_clue(clue_id, &mut self.clues)?;
        if overflow_pounds > 0.0 {
            self.add_pounds(overflow_pounds);
        }
        Ok(msg)
    }

    pub fn complete_trial(&mut self, trial_id: &str) -> Result<(String, String), String> {
        let total_batches: u64 = self.industry_railway.lines.values().map(|l| l.total_batches).sum();
        self.progression.complete_trial(
            trial_id,
            self.futures_warehouse.profitable_closes,
            self.era5_total_pounds_earned.to_f64_clamped(),
            self.voyage_frontier.max_stage_cleared,
            self.industry_railway.built_railways.len(),
            total_batches,
            self.workforce.total_capacity,
        )
    }

    pub fn complete_electrification_charter(&mut self) -> Result<(), String> {
        self.sync_province_metrics();
        let cost = self.progression.complete_electrification_charter(
            self.workforce.total_capacity,
            self.voyage_frontier.has_unification_emblem,
            self.wonders.completed_megaprojects_count(),
            self.wonders.completed_wonders_count(),
            self.treasury_pounds.to_f64_clamped(),
        )?;
        self.spend_pounds(cost);
        self.sync_province_metrics();
        Ok(())
    }

    pub fn activate_army_barrage(&mut self) -> Result<(), String> {
        if self.executive_energy + 1e-6 < BARRAGE_OR_SURGE_ENERGY_COST {
            return Err(format!(
                "行政执行力不足，军团饱和炮击需要 {BARRAGE_OR_SURGE_ENERGY_COST:.0} 点（当前 {:.0}）",
                self.executive_energy
            ));
        }
        self.executive_energy = (self.executive_energy - BARRAGE_OR_SURGE_ENERGY_COST).max(0.0);
        self.voyage_frontier.activate_army_barrage();
        Ok(())
    }

    pub fn advance_m1(&mut self, dt_secs: f64, focus_energy: f64) {
        self.advance_era5_with_museum(dt_secs, focus_energy, CrossEraMuseumCounts::default());
    }

    pub fn advance_era5(&mut self, dt_secs: f64, focus_energy: f64) {
        self.advance_era5_with_museum(dt_secs, focus_energy, CrossEraMuseumCounts::default());
    }

    pub fn advance_era5_with_museum(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        museum_counts: CrossEraMuseumCounts,
    ) {
        self.advance_era5_with_modifiers(dt_secs, focus_energy, museum_counts, 1.0, false);
    }

    pub fn advance_era5_with_modifiers(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        museum_counts: CrossEraMuseumCounts,
        self_industry_mult: f64,
        immune_negative_laws: bool,
    ) {
        if !self.unlocked || dt_secs <= 0.0 || !dt_secs.is_finite() {
            return;
        }
        let focus_mult = if focus_energy >= 70.0 {
            3.0
        } else if focus_energy >= 30.0 {
            1.5
        } else {
            1.0
        };
        let cab_mult = self
            .cabinet_diplomacy
            .global_output_multiplier_with_immunity(immune_negative_laws)
            * self.progression.tech_output_multiplier()
            * self.progression.compendium_multiplier();
        let logistics_mult = self.industry_railway.logistics_output_multiplier() * cab_mult;
        let polar_port_done = self.wonders.polar_icebreaker_port_completed();
        let prov_tick = self.provinces.advance(
            dt_secs,
            &self.workforce,
            logistics_mult,
            &self.industry_railway.governors,
            polar_port_done,
        );
        let ind_tick = self.industry_railway.advance(
            dt_secs,
            &self.workforce,
            focus_mult * cab_mult * self_industry_mult.max(1.0),
            &mut self.goods,
        );

        let spy_wf = self.workforce.allocated_on("prof_intelligence");
        let cab_tick = self.cabinet_diplomacy.advance(
            dt_secs,
            focus_energy,
            spy_wf,
            museum_counts,
        );

        let ind_rate = ind_tick.pounds_generated / dt_secs;
        let trib_rate = cab_tick.tribute_pounds_generated / dt_secs;
        self.last_pounds_rate_per_sec = prov_tick.pounds_per_sec + ind_rate + trib_rate;
        if prov_tick.pounds_generated > 0.0 {
            self.add_pounds(prov_tick.pounds_generated);
        }
        if ind_tick.pounds_generated > 0.0 {
            self.add_pounds(ind_tick.pounds_generated);
        }
        if cab_tick.tribute_pounds_generated > 0.0 {
            self.add_pounds(cab_tick.tribute_pounds_generated);
        }
        if cab_tick.soft_power_generated > 0.0 {
            self.add_soft_power(cab_tick.soft_power_generated);
        }
        if !cab_tick.completed_missions.is_empty() {
            *self.clues.entry("clue_espionage".to_string()).or_insert(0) +=
                cab_tick.completed_missions.len() as u64;
        }

        if self.clue_futures_cooldown_secs > 0.0 {
            self.clue_futures_cooldown_secs = (self.clue_futures_cooldown_secs - dt_secs).max(0.0);
        }
        let (tier, max_lev) = self.unlocked_futures_tier_and_leverage();
        let settlement = self.futures_warehouse.advance(
            dt_secs,
            tier,
            max_lev,
            self.treasury_pounds.to_f64_clamped(),
        );
        if settlement.quant_opened_debit > 0.0 {
            self.spend_pounds(settlement.quant_opened_debit);
        }
        if settlement.principal_return_total > 0.0 {
            self.add_starting_pounds(settlement.principal_return_total);
        }
        if settlement.net_profit_total > 0.0 {
            self.add_pounds(settlement.net_profit_total);
        }

        if focus_energy >= 80.0 {
            self.add_executive_energy((5.0 / 60.0) * dt_secs);
        }

        let fleet_wf = self.workforce.allocated_on("prof_ocean_fleet");
        let army_wf = self.workforce.allocated_on("prof_frontier_army");
        let regime_mult = self
            .cabinet_diplomacy
            .military_power_multiplier_with_immunity(immune_negative_laws);
        let boss_debuff = self.cabinet_diplomacy.boss_hp_debuff_active;
        let vf_tick = self.voyage_frontier.advance(
            dt_secs,
            focus_energy,
            fleet_wf,
            army_wf,
            regime_mult,
            boss_debuff,
        );
        if vf_tick.consumed_boss_debuff {
            self.cabinet_diplomacy.boss_hp_debuff_active = false;
        }
        if !vf_tick.discovered_islands.is_empty() {
            *self.clues.entry("clue_voyage".to_string()).or_insert(0) +=
                vf_tick.discovered_islands.len() as u64;
        }

        let eng_wf = self.workforce.allocated_on("prof_wonders_eng");
        let is_industrial = self.cabinet_diplomacy.active_regime_id == "industrial_empire";
        let w_tick = self
            .wonders
            .advance(dt_secs, focus_energy, eng_wf, is_industrial);
        if w_tick.completed_stages > 0 {
            *self.clues.entry("clue_wonder".to_string()).or_insert(0) +=
                w_tick.completed_stages as u64;
        }
        for _ in 0..w_tick.auto_inspiration_triggers {
            let _ = self.progression.unlock_next_inspiration();
        }
        self.progression.advance(
            dt_secs,
            focus_energy,
            prov_tick.active_research_bonus_pct,
            self.wonders.great_library_completed(),
        );
        self.sync_province_metrics();
    }

    pub fn overview_panel(&self) -> Era5OverviewPanelDto {
        Era5OverviewPanelDto {
            unlocked: self.unlocked,
            treasury_pounds_display: self.treasury_pounds.format_short(),
            treasury_pounds_raw: self.treasury_pounds.to_f64_clamped(),
            era5_earned_display: self.era5_total_pounds_earned.format_short(),
            era5_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.last_pounds_rate_per_sec).format_short()
            ),
            soft_power: self.soft_power,
            total_soft_power_earned: self.total_soft_power_earned,
            executive_energy: self.executive_energy.round() as u32,
            executive_energy_max: MAX_EXECUTIVE_ENERGY as u32,
            active_preset: self.active_preset.clone(),
            opened_provinces_count: self.unlock_metrics.opened_provinces_count,
            workforce: self.workforce.to_overview(false),
            unlocked_tabs: self.unlocked_tabs(),
            next_unlock_hint: self.next_unlock_hint(),
            secondary_gates: self.secondary_gates(),
        }
    }

    pub fn provinces_panel(&self) -> Era5ProvincesPanelDto {
        self.provinces.to_panel_dto(
            &self.workforce,
            &self.unlock_metrics,
            self.wonders.polar_icebreaker_port_completed(),
        )
    }

    pub fn futures_warehouse_panel(&self, focus_energy: f64) -> Era5FuturesWarehousePanelDto {
        let (tier, max_lev) = self.unlocked_futures_tier_and_leverage();
        self.futures_warehouse
            .panel_dto(&self.goods, tier, max_lev, focus_energy >= 30.0)
    }

    pub fn heavy_industry_panel(&self) -> Era5HeavyIndustryPanelDto {
        self.industry_railway.heavy_industry_panel(&self.workforce)
    }

    pub fn railways_governors_panel(&self) -> Era5RailwaysGovernorsPanelDto {
        self.industry_railway
            .railways_governors_panel(&self.workforce)
    }

    pub fn cabinet_policy_panel(&self) -> Era5CabinetPolicyPanelDto {
        self.cabinet_diplomacy.cabinet_policy_panel()
    }

    pub fn diplomacy_museum_panel(
        &self,
        counts: CrossEraMuseumCounts,
    ) -> Era5DiplomacyMuseumPanelDto {
        let spy_wf = self.workforce.allocated_on("prof_intelligence");
        self.cabinet_diplomacy
            .diplomacy_museum_panel(spy_wf, counts)
    }

    pub fn ocean_voyage_panel(&self) -> Era5OceanVoyagePanelDto {
        let fleet_wf = self.workforce.allocated_on("prof_ocean_fleet");
        self.voyage_frontier.ocean_voyage_panel(fleet_wf)
    }

    pub fn frontier_panel(&self, focus_energy: f64) -> Era5FrontierPanelDto {
        let army_wf = self.workforce.allocated_on("prof_frontier_army");
        let regime_mult = self.cabinet_diplomacy.military_power_multiplier();
        self.voyage_frontier.frontier_panel(
            army_wf,
            regime_mult,
            focus_energy,
            self.cabinet_diplomacy.boss_hp_debuff_active,
        )
    }

    pub fn wonders_panel(&self) -> Era5WondersPanelDto {
        let eng_wf = self.workforce.allocated_on("prof_wonders_eng");
        self.wonders
            .panel_dto(eng_wf, self.secondary_gates().world_wonders_ready)
    }

    pub fn tech_panel(&self) -> Era5TechPanelDto {
        self.progression.tech_panel(&self.milestone_metrics())
    }

    pub fn compendium_panel(&self) -> Era5CompendiumPanelDto {
        self.progression.compendium_panel(
            &self.clues,
            self.workforce.total_capacity,
            self.voyage_frontier.has_unification_emblem,
            self.wonders.completed_megaprojects_count(),
            self.wonders.completed_wonders_count(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::era5::catalog::futures_industry_catalog;
    use crate::era5::futures_warehouse::MAX_OPEN_FUTURES_POSITIONS;

    #[test]
    fn e5_futures_position_cap_clue_guard_and_tpsl_validation() {
        let mut e5 = Era5State::default();
        e5.unlocked = true;
        e5.add_starting_pounds(1_000_000.0);
        e5.futures_warehouse.ensure_initialized();
        let cid = futures_industry_catalog().futures_contracts[0].id.clone();

        // 1. Invalid TP / SL rejected
        assert!(e5
            .open_futures_position(&cid, true, 1, 100.0, Some(0.0), None)
            .is_err());
        assert!(e5
            .open_futures_position(&cid, true, 1, 100.0, Some(f64::NAN), None)
            .is_err());
        assert!(e5
            .open_futures_position(&cid, true, 1, 100.0, None, Some(0.5))
            .is_err());
        assert!(e5
            .open_futures_position(&cid, true, 1, 100.0, None, Some(95.0))
            .is_err());
        assert!(e5
            .open_futures_position(&cid, true, 1, 100.0, None, Some(f64::INFINITY))
            .is_err());

        // 2. Concurrent position cap = 12
        let mut opened_ids = Vec::new();
        for _ in 0..MAX_OPEN_FUTURES_POSITIONS {
            let (pid, _) = e5
                .open_futures_position(&cid, true, 1, 100.0, Some(50.0), Some(20.0))
                .unwrap();
            opened_ids.push(pid);
        }
        assert!(e5
            .open_futures_position(&cid, true, 1, 100.0, Some(50.0), Some(20.0))
            .is_err());

        // 3. Micro-position profit (< 500 pounds) cannot farm clue_futures
        e5.futures_warehouse.insider_lock_secs = 600.0;
        let base_price = e5.futures_warehouse.current_price(&cid);
        e5.futures_warehouse.prices.insert(cid.clone(), base_price * 1.2);
        let (_, profit_small, _) = e5.close_futures_position(opened_ids[0]).unwrap();
        assert!(profit_small > 0.0 && profit_small < 500.0);
        assert_eq!(e5.clues.get("clue_futures").copied().unwrap_or(0), 0);

        // 4. Large qualifying profit (>= margin * 10% and >= 500) grants 1 clue, then 600s cooldown blocks second
        e5.close_futures_position(opened_ids[1]).unwrap();
        let (big1, _) = e5
            .open_futures_position(&cid, true, 1, 5_000.0, None, None)
            .unwrap();
        let (big2, _) = e5
            .open_futures_position(&cid, true, 1, 5_000.0, None, None)
            .unwrap();
        let cur = e5.futures_warehouse.current_price(&cid);
        e5.futures_warehouse.prices.insert(cid.clone(), cur * 1.2);
        let (_, p1, _) = e5.close_futures_position(big1).unwrap();
        assert!(p1 >= 500.0);
        assert_eq!(e5.clues.get("clue_futures").copied().unwrap_or(0), 1);
        let (_, p2, _) = e5.close_futures_position(big2).unwrap();
        assert!(p2 >= 500.0);
        assert_eq!(e5.clues.get("clue_futures").copied().unwrap_or(0), 1);

        // After 600s cooldown, next qualifying profit grants another clue
        e5.clue_futures_cooldown_secs = 0.0;
        let (big3, _) = e5
            .open_futures_position(&cid, true, 1, 5_000.0, None, None)
            .unwrap();
        let cur2 = e5.futures_warehouse.current_price(&cid);
        e5.futures_warehouse.prices.insert(cid.clone(), cur2 * 1.2);
        e5.close_futures_position(big3).unwrap();
        assert_eq!(e5.clues.get("clue_futures").copied().unwrap_or(0), 2);
    }
}
