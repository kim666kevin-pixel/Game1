pub mod catalog;
pub mod civic;
pub mod governance;
pub mod hydro;
pub mod market;
pub mod metallurgy;
pub mod militia;
pub mod progression;
pub mod research;
pub mod shipping;
pub mod wilderness;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::workforce::{WorkforceAllocationDto, WorkforceOverviewDto, WorkforcePool};

use self::catalog::{
    market_tavern_clinic_catalog, metallurgy_hydro_catalog, population_elders_catalog,
    science_archaeology_militia_catalog, wilderness_shipping_catalog,
};
use self::civic::CivicState;
use self::governance::GovernanceState;
use self::hydro::HydroState;
use self::market::MarketState;
use self::metallurgy::MetallurgyState;
use self::militia::MilitiaState;
use self::progression::Era3ProgressionState;
use self::research::ResearchState;
use self::shipping::ShippingState;
use self::wilderness::WildernessState;

pub const MAX_COLLECTIVE_FLOW_ENERGY: f64 = 200.0;
pub const ERA3_STARTING_TOWN_COINS_CAP: f64 = 1_500.0;
pub const ERA3_OVERDRIVE_DURATION_SECS: f64 = 900.0;
pub const ERA3_MILITIA_BUFF_DURATION_SECS: f64 = 1_200.0;
pub const MAX_ERA3_WORKFORCE_CAPACITY: u32 = 520;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ElderState {
    pub unlocked: bool,
    pub stationed: bool,
    pub rank: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era3UnlockMetrics {
    pub map01_explore_pct: f64,
    pub map02_explore_pct: f64,
    pub map03_explore_pct: f64,
    pub map04_explore_pct: f64,
    pub map07_unlocked: bool,
    pub metallurgy_batches: u64,
    pub active_shipping_routes: u32,
    pub smithy_gear_crafted: u64,
    pub peak_morale_pct: f64,
    pub hydro_total_kw: u32,
    pub unlocked_techs_count: usize,
    pub iron_tools_unlocked: bool,
    pub clinic_tonics_brewed: u64,
    pub discovered_compendium_count: usize,
    pub combat_stage_cleared: u32,
    pub repaired_relics_count: usize,
    pub academy_level: u8,
    pub completed_topics_count: usize,
    pub active_policy_slots: u8,
    pub completed_trials_count: usize,
    pub town_charter_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Era3SecondaryGates {
    pub merchant_tier: u8,
    pub max_merchants_unlocked: u8,
    pub dam_flywheel_unlocked: bool,
    pub archaeology_relic_room_unlocked: bool,
    pub festivals_unlocked: bool,
    pub town_charter_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Era3State {
    pub unlocked: bool,
    pub town_coins: BigNumber,
    pub era3_total_town_coins_earned: BigNumber,
    pub science_points: f64,
    pub collective_flow_energy: f64,
    pub village_overdrive_secs: f64,
    pub militia_inspire_secs: f64,
    pub guaranteed_gold_forge_charges: u32,
    pub science_burst_count: u64,
    pub relic_accelerate_charges: u32,
    pub workforce: WorkforcePool,
    pub trait_counts: HashMap<String, u32>,
    pub elders: HashMap<String, ElderState>,
    pub active_preset: String,
    pub unlock_metrics: Era3UnlockMetrics,
    pub wilderness: WildernessState,
    pub metallurgy: MetallurgyState,
    pub shipping: ShippingState,
    pub market: MarketState,
    pub hydro: HydroState,
    pub civic: CivicState,
    pub research: ResearchState,
    pub militia: MilitiaState,
    pub governance: GovernanceState,
    pub progression: Era3ProgressionState,
    pub goods: HashMap<String, u64>,
    pub clues: HashMap<String, u64>,
}

impl Default for Era3State {
    fn default() -> Self {
        Self {
            unlocked: false,
            town_coins: BigNumber::zero(),
            era3_total_town_coins_earned: BigNumber::zero(),
            science_points: 0.0,
            collective_flow_energy: 0.0,
            village_overdrive_secs: 0.0,
            militia_inspire_secs: 0.0,
            guaranteed_gold_forge_charges: 0,
            science_burst_count: 0,
            relic_accelerate_charges: 0,
            workforce: WorkforcePool {
                pool_id: "era3_village".to_string(),
                display_name: "村落人口".to_string(),
                housing_level: 0,
                total_capacity: 30,
                allocations: HashMap::new(),
                morale_ration_enabled: false,
            },
            trait_counts: HashMap::new(),
            elders: HashMap::new(),
            active_preset: "balanced".to_string(),
            unlock_metrics: Era3UnlockMetrics::default(),
            wilderness: WildernessState::default(),
            metallurgy: MetallurgyState::default(),
            shipping: ShippingState::default(),
            market: MarketState::default(),
            hydro: HydroState::default(),
            civic: CivicState::default(),
            research: ResearchState::default(),
            militia: MilitiaState::default(),
            governance: GovernanceState::default(),
            progression: Era3ProgressionState::default(),
            goods: HashMap::new(),
            clues: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3ElderDto {
    pub id: String,
    pub name: String,
    pub tab_id: String,
    pub synergy_group: String,
    pub effect_key: String,
    pub base_bonus: f64,
    pub unlocked: bool,
    pub stationed: bool,
    pub rank: u8,
    pub max_rank: u8,
    pub promote_cost: Option<f64>,
    pub workforce_cost: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3TraitSummaryDto {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub count: u32,
    pub bonus_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3OverviewPanelDto {
    pub unlocked: bool,
    pub town_coins_display: String,
    pub town_coins_raw: f64,
    pub era3_earned_display: String,
    pub era3_rate_display: String,
    pub science_points: f64,
    pub collective_flow_energy: u32,
    pub collective_flow_energy_max: u32,
    pub village_overdrive_secs: u32,
    pub militia_inspire_secs: u32,
    pub guaranteed_gold_forge_charges: u32,
    pub active_preset: String,
    pub active_synergy_count: usize,
    pub elder_mult: f64,
    pub trait_mult: f64,
    pub compendium_mult: f64,
    pub total_trait_holders: u32,
    pub trait_summary: Vec<Era3TraitSummaryDto>,
    pub workforce: WorkforceOverviewDto,
    pub elders: Vec<Era3ElderDto>,
    pub unlocked_tabs: Vec<String>,
    pub next_unlock_hint: Option<String>,
    pub secondary_gates: Era3SecondaryGates,
}

impl Era3State {
    /// Adds earned Town Coins and counts toward Era 3 unlock thresholds.
    pub fn add_town_coins(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.town_coins.to_f64_clamped() + amount;
        self.town_coins = BigNumber::from_f64(next);
        let earned = self.era3_total_town_coins_earned.to_f64_clamped() + amount;
        self.era3_total_town_coins_earned = BigNumber::from_f64(earned);
    }

    /// Adds converted starting Town Coins from Era 2 without counting toward unlock thresholds.
    pub fn add_starting_town_coins(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.town_coins.to_f64_clamped() + amount;
        self.town_coins = BigNumber::from_f64(next);
    }

    pub fn spend_town_coins(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        let cur = self.town_coins.to_f64_clamped();
        if cur + 1e-6 < amount {
            return false;
        }
        self.town_coins = BigNumber::from_f64((cur - amount).max(0.0));
        true
    }

    pub fn add_science(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.science_points += amount;
        }
    }

    pub fn spend_science(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        if self.science_points + 1e-6 < amount {
            return false;
        }
        self.science_points = (self.science_points - amount).max(0.0);
        true
    }

    pub fn add_collective_flow(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.collective_flow_energy =
                (self.collective_flow_energy + amount).min(MAX_COLLECTIVE_FLOW_ENERGY);
        }
    }

    pub fn spend_collective_flow(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        if self.collective_flow_energy + 1e-6 < amount {
            return false;
        }
        self.collective_flow_energy = (self.collective_flow_energy - amount).max(0.0);
        true
    }

    pub fn upgrade_housing(&mut self) -> Result<(String, u32), String> {
        let tiers = &population_elders_catalog().housing_tiers;
        let next_lvl = self.workforce.housing_level + 1;
        let next_tier = tiers
            .iter()
            .find(|t| t.level == next_lvl)
            .ok_or_else(|| "民居已升至最高阶（联排村舍）".to_string())?;
        if !self.spend_town_coins(next_tier.cost_town_coins) {
            return Err(format!(
                "村镇通宝不足，升级「{}」需要 {:.0} 通宝",
                next_tier.name, next_tier.cost_town_coins
            ));
        }
        self.workforce.housing_level = next_tier.level;
        self.workforce.total_capacity = next_tier.capacity;
        Ok((next_tier.name.clone(), next_tier.capacity))
    }

    pub fn profession_cap(&self, profession_id: &str) -> Option<u32> {
        population_elders_catalog()
            .professions
            .iter()
            .find(|p| p.id == profession_id)
            .map(|p| p.default_cap.min(self.workforce.total_capacity))
    }

    pub fn allocate_profession(&mut self, profession_id: &str, delta: i32) -> Result<u32, String> {
        let cap = self
            .profession_cap(profession_id)
            .ok_or_else(|| format!("未知职业：{profession_id}"))?;
        self.workforce.allocate_delta(profession_id, delta, cap)
    }

    pub fn fill_profession(&mut self, profession_id: &str) -> Result<u32, String> {
        let cap = self
            .profession_cap(profession_id)
            .ok_or_else(|| format!("未知职业：{profession_id}"))?;
        Ok(self.workforce.fill_node(profession_id, cap))
    }

    pub fn reclaim_idle_villagers(&mut self) -> u32 {
        let cleared = self.workforce.allocated_total();
        self.workforce.allocations.clear();
        cleared
    }

    pub fn apply_profession_preset(&mut self, preset_id: &str) -> Result<String, String> {
        let cat = population_elders_catalog();
        let preset = cat
            .presets
            .iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| format!("未知职业预设：{preset_id}"))?;
        let total_weight: u32 = preset.weights.values().sum();
        if total_weight == 0 {
            return Err("职业预设权重为空".to_string());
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
            weighted.push((&prof.id, prof.default_cap, weight, exact - (floor_val as f64)));
        }
        weighted.sort_by(|a, b| {
            b.3.partial_cmp(&a.3)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.2.cmp(&a.2))
        });
        while self.workforce.idle_count() > 0 {
            let mut assigned_any = false;
            for (pid, cap, _, _) in &weighted {
                if self.workforce.idle_count() == 0 {
                    break;
                }
                if self.workforce.allocated_on(pid) < *cap
                    && self.workforce.allocate_delta(pid, 1, *cap).is_ok()
                {
                    assigned_any = true;
                }
            }
            if !assigned_any {
                break;
            }
        }
        for prof in &cat.professions {
            if self.workforce.idle_count() == 0 {
                break;
            }
            let cur = self.workforce.allocated_on(&prof.id);
            let room = prof.default_cap.saturating_sub(cur).min(self.workforce.idle_count());
            if room > 0 {
                let _ = self
                    .workforce
                    .allocate_delta(&prof.id, room as i32, prof.default_cap);
            }
        }
        self.active_preset = preset.id.clone();
        Ok(preset.name.clone())
    }

    pub fn add_villager_trait(&mut self, trait_id: &str, count: u32) {
        if count > 0 {
            *self.trait_counts.entry(trait_id.to_string()).or_insert(0) += count;
            if let Some(idx) = population_elders_catalog()
                .traits
                .iter()
                .position(|t| t.id == trait_id)
            {
                self.progression
                    .discover_by_category_index("villager_elder", 16 + idx);
            }
        }
    }

    pub fn trait_bonus(&self, effect_key: &str) -> f64 {
        let cat = population_elders_catalog();
        let mut total = 0.0;
        for tr in &cat.traits {
            if tr.effect_key == effect_key {
                let count = self.trait_counts.get(&tr.id).copied().unwrap_or(0);
                if count > 0 {
                    total += tr.bonus_value * (count as f64);
                }
            }
        }
        total
    }

    pub fn trait_output_multiplier(&self) -> f64 {
        let cat = population_elders_catalog();
        let mut bonus_sum = 0.0;
        for tr in &cat.traits {
            let count = self.trait_counts.get(&tr.id).copied().unwrap_or(0);
            if count > 0 {
                bonus_sum += tr.bonus_value * (count as f64) * 0.25;
            }
        }
        (1.0 + bonus_sum).min(5.0)
    }

    pub fn elder_output_multiplier(&self) -> f64 {
        let cat = population_elders_catalog();
        let mut total = 0.0;
        for def in &cat.elders {
            if let Some(st) = self.elders.get(&def.id) {
                if st.unlocked && st.stationed {
                    total += def.base_bonus * (st.rank.max(1) as f64);
                }
            }
        }
        total += (self.active_synergy_count() as f64) * 0.15;
        1.0 + total
    }

    pub fn discover_goods_in_compendium(&mut self, item_id: &str) {
        let wild = wilderness_shipping_catalog();
        let mut offset = 0usize;
        for map in &wild.maps {
            if let Some(idx) = map.resources.iter().position(|r| r.id == item_id) {
                self.progression
                    .discover_by_category_index("wilderness_fish", offset + idx);
                return;
            }
            offset += map.resources.len();
        }
        if let Some(idx) = wild.river_fish.iter().position(|f| f.id == item_id) {
            self.progression
                .discover_by_category_index("wilderness_fish", offset + idx);
            return;
        }
        let met = metallurgy_hydro_catalog();
        if let Some(idx) = met.recipes.iter().position(|r| r.id == item_id) {
            self.progression
                .discover_by_category_index("metallurgy", idx);
        }
    }

    pub fn estimated_town_coins_per_sec(&self) -> f64 {
        if !self.unlocked {
            return 0.0;
        }
        let gather_workers = self.workforce.allocated_on("farmer")
            + self.workforce.allocated_on("herder")
            + self.workforce.allocated_on("lumberjack")
            + self.workforce.allocated_on("quarryman")
            + self.workforce.allocated_on("miner");
        if gather_workers == 0 && self.workforce.allocated_total() == 0 {
            return 0.0;
        }
        let wild = wilderness_shipping_catalog();
        let worker_factor = 1.0 + (gather_workers as f64) * 0.18;
        let speed_mult = self.civic.morale_output_multiplier()
            * self.militia.festival_multiplier()
            * self.progression.tech_output_multiplier()
            * self.elder_output_multiplier()
            * self.trait_output_multiplier()
            * self.progression.average_compendium_multiplier();
        let mut rate = 0.0;
        for map_def in &wild.maps {
            if self.wilderness.maps.get(&map_def.id).is_some_and(|m| m.unlocked) {
                let avg_price: f64 = map_def.resources.iter().map(|r| r.base_price).sum::<f64>()
                    / (map_def.resources.len().max(1) as f64);
                let cycle = (map_def.cycle_secs as f64).max(1.0);
                rate += (avg_price * worker_factor * speed_mult) / cycle;
            }
        }
        rate
    }

    pub fn station_elder(&mut self, elder_id: &str, stationed: bool) -> Result<String, String> {
        let elder_idx = population_elders_catalog()
            .elders
            .iter()
            .position(|e| e.id == elder_id);
        let def = population_elders_catalog()
            .elders
            .iter()
            .find(|e| e.id == elder_id)
            .ok_or_else(|| format!("未知乡贤：{elder_id}"))?;
        let entry = self
            .elders
            .entry(elder_id.to_string())
            .or_insert_with(|| ElderState {
                unlocked: true,
                stationed: false,
                rank: 1,
            });
        if !entry.unlocked {
            return Err(format!("乡贤「{}」尚未解锁", def.name));
        }
        entry.stationed = stationed;
        if stationed {
            if let Some(idx) = elder_idx {
                self.progression
                    .discover_by_category_index("villager_elder", idx);
            }
        }
        Ok(def.name.clone())
    }

    pub fn promote_elder(&mut self, elder_id: &str) -> Result<(String, u8), String> {
        let def = population_elders_catalog()
            .elders
            .iter()
            .find(|e| e.id == elder_id)
            .ok_or_else(|| format!("未知乡贤：{elder_id}"))?;
        let cur_rank = self.elders.get(elder_id).map(|e| e.rank).unwrap_or(1);
        let unlocked = self.elders.get(elder_id).map(|e| e.unlocked).unwrap_or(false);
        if !unlocked {
            return Err(format!("乡贤「{}」尚未解锁", def.name));
        }
        if cur_rank >= def.max_rank {
            return Err(format!("乡贤「{}」已达最高 {} 阶", def.name, def.max_rank));
        }
        let cost = 5_000.0 * (cur_rank as f64) * (cur_rank as f64);
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，晋升需要 {:.0} 通宝", cost));
        }
        let entry = self.elders.entry(elder_id.to_string()).or_default();
        entry.rank = cur_rank + 1;
        Ok((def.name.clone(), entry.rank))
    }

    pub fn active_synergy_count(&self) -> usize {
        let cat = population_elders_catalog();
        cat.elder_synergies
            .iter()
            .filter(|syn| {
                let stationed_in_group = cat
                    .elders
                    .iter()
                    .filter(|e| e.synergy_group == syn.required_group)
                    .filter(|e| self.elders.get(&e.id).is_some_and(|st| st.unlocked && st.stationed))
                    .count();
                stationed_in_group >= syn.min_stationed
            })
            .count()
    }

    /// Strict Section 2.5 AND-gated tab unlocking.
    pub fn unlocked_tabs(&self) -> Vec<String> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era3_total_town_coins_earned.to_f64_clamped();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let legacy = m.town_charter_completed;

        let mut tabs = vec![
            "wilderness".to_string(),
            "market_warehouse".to_string(),
            "e3_compendium".to_string(),
        ];

        // 3. 冶金窑炉与铁匠: 密林 & 青石探索度 >= 20% 且 村民上限 >= 40 且 新增通宝 >= 20,000
        if legacy
            || (m.map01_explore_pct >= 20.0
                && m.map02_explore_pct >= 20.0
                && pop >= 40
                && earned >= 20_000.0)
        {
            tabs.push("metallurgy".to_string());
        }

        // 4. 内河造船与航运: 冶金/窑炉 >= 30 批 且 民居达青砖瓦房(3阶) 且 新增通宝 >= 100,000
        if legacy
            || (m.metallurgy_batches >= 30
                && self.workforce.housing_level >= 3
                && earned >= 100_000.0)
        {
            tabs.push("shipping".to_string());
        }

        // 5. 酒馆民生与医馆: 开通内河航线 >= 1 条 且 村民上限 >= 60 且 新增通宝 >= 25,000
        if legacy || (m.active_shipping_routes >= 1 && pop >= 60 && earned >= 25_000.0) {
            tabs.push("civic".to_string());
        }

        // 6. 水力动能网: 铁匠锻造装备/升级件 >= 15 件 且 村落士气曾达 >= 130% 且 新增通宝 >= 450,000
        if legacy
            || (m.smithy_gear_crafted >= 15 && m.peak_morale_pct >= 130.0 && earned >= 450_000.0)
        {
            tabs.push("hydro".to_string());
        }

        // 7. 村落科技: 水力总输出 >= 100 kW 且 村民上限 >= 100 且 新增通宝 >= 1,200,000
        if legacy || (m.hydro_total_kw >= 100 && pop >= 100 && earned >= 1_200_000.0) {
            tabs.push("e3_tech".to_string());
        }

        // 8. 学堂科研与考古: 研发时代3科技 >= 10 项 且 村民上限 >= 150 且 翡翠河谷/苍翠竹海探索度均 >= 60%
        if legacy
            || (m.unlocked_techs_count >= 10
                && pop >= 150
                && m.map03_explore_pct >= 60.0
                && m.map04_explore_pct >= 60.0)
        {
            tabs.push("research".to_string());
        }

        // 9. 民兵清剿与村规: 精铁装备能力锁 且 医馆配制汤剂 >= 20 批 且 研发时代3科技 >= 25 项
        if legacy
            || (m.iron_tools_unlocked
                && m.clinic_tonics_brewed >= 20
                && m.unlocked_techs_count >= 25)
        {
            tabs.push("militia".to_string());
        }

        // 10. 政务台自动化: 村民上限 >= 250 且 通关野外清剿 >= 30 关 且 研发时代3科技 >= 60 项
        if legacy
            || (pop >= 250 && m.combat_stage_cleared >= 30 && m.unlocked_techs_count >= 60)
        {
            tabs.push("governance".to_string());
        }

        tabs
    }

    pub fn unlock_roadmap(&self) -> Vec<crate::command::UnlockRoadmapItemDto> {
        use crate::command::{UnlockConditionDto, UnlockRoadmapItemDto};
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era3_total_town_coins_earned.to_f64_clamped();
        let earned_s = BigNumber::from_f64(earned).format_short();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let tabs = self.unlocked_tabs();
        let has = |id: &str| tabs.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "metallurgy".to_string(),
                tab_name: "冶金窑炉与铁匠".to_string(),
                unlocked: has("metallurgy"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("密林探索 {:.0}%/20%", m.map01_explore_pct),
                        met: m.map01_explore_pct >= 20.0,
                        source_hint: Some("在「荒野采集与渔猎」探索密林".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("青石探索 {:.0}%/20%", m.map02_explore_pct),
                        met: m.map02_explore_pct >= 20.0,
                        source_hint: Some("在「荒野采集与渔猎」探索青石".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("村民 {pop}/40"),
                        met: pop >= 40,
                        source_hint: Some("点击顶部人口栏扩建民居".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增通宝 {earned_s}/20k"),
                        met: earned >= 20_000.0,
                        source_hint: Some("在「市场仓库与奇货」出售产出".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "shipping".to_string(),
                tab_name: "内河造船与航运".to_string(),
                unlocked: has("shipping"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("冶金窑炉 {}/30 批", m.metallurgy_batches),
                        met: m.metallurgy_batches >= 30,
                        source_hint: Some("在「冶金窑炉与铁匠」冶炼金属".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("民居 {}/3 阶", self.workforce.housing_level),
                        met: self.workforce.housing_level >= 3,
                        source_hint: Some("点击顶部人口栏升至青砖瓦房".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增通宝 {earned_s}/100k"),
                        met: earned >= 100_000.0,
                        source_hint: Some("出售冶金产物或荒野山货".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "civic".to_string(),
                tab_name: "酒馆民生与医馆".to_string(),
                unlocked: has("civic"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("内河航线 {}/1 条", m.active_shipping_routes),
                        met: m.active_shipping_routes >= 1,
                        source_hint: Some("在「内河造船与航运」开通航线".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("村民 {pop}/60"),
                        met: pop >= 60,
                        source_hint: Some("点击顶部人口栏扩建民居".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增通宝 {earned_s}/25k"),
                        met: earned >= 25_000.0,
                        source_hint: Some("累计村镇通宝收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "hydro".to_string(),
                tab_name: "水力动能网".to_string(),
                unlocked: has("hydro"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("铁匠装备 {}/15 件", m.smithy_gear_crafted),
                        met: m.smithy_gear_crafted >= 15,
                        source_hint: Some("在「冶金窑炉与铁匠」锻造装备".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("峰值士气 {:.0}%/130%", m.peak_morale_pct),
                        met: m.peak_morale_pct >= 130.0,
                        source_hint: Some("在「酒馆民生与医馆」配餐提升士气".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增通宝 {earned_s}/450k"),
                        met: earned >= 450_000.0,
                        source_hint: Some("航运与市场贸易累计通宝".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "e3_tech".to_string(),
                tab_name: "村落科技".to_string(),
                unlocked: has("e3_tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("水力 {}/100 kW", m.hydro_total_kw),
                        met: m.hydro_total_kw >= 100,
                        source_hint: Some("在「水力动能网」建造水车提升功率".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("村民 {pop}/100"),
                        met: pop >= 100,
                        source_hint: Some("点击顶部人口栏扩建民居".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增通宝 {earned_s}/1.2M"),
                        met: earned >= 1_200_000.0,
                        source_hint: Some("累计村镇通宝收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "research".to_string(),
                tab_name: "学堂科研与考古".to_string(),
                unlocked: has("research"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("已研科技 {}/10", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 10,
                        source_hint: Some("在「村落科技」研发 10 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("村民 {pop}/150"),
                        met: pop >= 150,
                        source_hint: Some("点击顶部人口栏扩建民居".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("翡翠河谷 {:.0}%/60%", m.map03_explore_pct),
                        met: m.map03_explore_pct >= 60.0,
                        source_hint: Some("在「荒野采集与渔猎」探索翡翠河谷".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("苍翠竹海 {:.0}%/60%", m.map04_explore_pct),
                        met: m.map04_explore_pct >= 60.0,
                        source_hint: Some("在「荒野采集与渔猎」探索苍翠竹海".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "militia".to_string(),
                tab_name: "民兵清剿与村规".to_string(),
                unlocked: has("militia"),
                conditions: vec![
                    UnlockConditionDto {
                        label: "精铁能力锁".to_string(),
                        met: m.iron_tools_unlocked,
                        source_hint: Some("在「冶金窑炉与铁匠」解锁精铁农具".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("医馆汤剂 {}/20 批", m.clinic_tonics_brewed),
                        met: m.clinic_tonics_brewed >= 20,
                        source_hint: Some("在「酒馆民生与医馆」熬制汤剂".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {}/25", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 25,
                        source_hint: Some("在「村落科技」研发 25 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "governance".to_string(),
                tab_name: "政务台自动化".to_string(),
                unlocked: has("governance"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("村民 {pop}/250"),
                        met: pop >= 250,
                        source_hint: Some("点击顶部人口栏扩建民居".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("野外清剿 {}/30 关", m.combat_stage_cleared),
                        met: m.combat_stage_cleared >= 30,
                        source_hint: Some("在「民兵清剿与村规」推进清剿关卡".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {}/60", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 60,
                        source_hint: Some("在「村落科技」研发 60 项科技".to_string()),
                    },
                ],
            },
        ]
    }

    pub fn next_unlock_hint(&self) -> Option<String> {
        if !self.unlocked {
            return None;
        }
        self.unlock_roadmap()
            .into_iter()
            .find(|item| !item.unlocked)
            .map(|item| {
                let conds: Vec<String> = item
                    .conditions
                    .iter()
                    .map(|c| format!("{} {}", c.label, if c.met { "✓" } else { "✗" }))
                    .collect();
                format!("需{} 解锁「{}」", conds.join(" · "), item.tab_name)
            })
    }

    pub fn secondary_gates(&self) -> Era3SecondaryGates {
        let tabs = self.unlocked_tabs();
        let earned = self.era3_total_town_coins_earned.to_f64_clamped();
        let m = &self.unlock_metrics;
        let has_met = tabs.iter().any(|t| t == "metallurgy");
        let has_hydro = tabs.iter().any(|t| t == "hydro");
        let has_res = tabs.iter().any(|t| t == "research");

        let merchant_tier = if has_res && m.active_shipping_routes >= 4 {
            3
        } else if has_hydro {
            2
        } else if has_met && earned >= 3_000.0 {
            1
        } else {
            0
        };
        let max_merchants_unlocked = merchant_tier * 4;

        let dam_flywheel_unlocked =
            m.hydro_total_kw >= 300 && m.unlocked_techs_count >= 15 && earned >= 180_000.0;
        let archaeology_relic_room_unlocked =
            m.academy_level >= 2 && m.map07_unlocked && m.completed_topics_count >= 4;
        let festivals_unlocked =
            m.peak_morale_pct >= 150.0 && m.active_policy_slots >= 3 && earned >= 300_000.0;
        let town_charter_ready = self.workforce.total_capacity >= 300
            && m.unlocked_techs_count >= 90
            && m.combat_stage_cleared >= 40
            && m.repaired_relics_count >= 18
            && m.completed_trials_count >= 3
            && self.town_coins.to_f64_clamped() >= 5_000_000.0;

        Era3SecondaryGates {
            merchant_tier,
            max_merchants_unlocked,
            dam_flywheel_unlocked,
            archaeology_relic_room_unlocked,
            festivals_unlocked,
            town_charter_ready,
        }
    }

    pub fn activate_overdrive(&mut self) -> Result<(), String> {
        if !self.spend_collective_flow(30.0) {
            return Err("集体干劲不足（需 30 点）".to_string());
        }
        self.village_overdrive_secs =
            (self.village_overdrive_secs + ERA3_OVERDRIVE_DURATION_SECS).min(3_600.0);
        Ok(())
    }

    pub fn trigger_science_burst(&mut self) -> Result<f64, String> {
        if !self.spend_collective_flow(25.0) {
            return Err("集体干劲不足（需 25 点）".to_string());
        }
        let scholars = self.workforce.allocated_on("scholar").max(1) as f64;
        let burst = 120.0 * scholars * (1.0 + 0.25 * (self.unlock_metrics.academy_level as f64));
        self.add_science(burst);
        self.science_burst_count += 1;
        Ok(burst)
    }

    pub fn accelerate_relic_repair(&mut self) -> Result<(), String> {
        if !self.spend_collective_flow(30.0) {
            return Err("集体干劲不足（需 30 点）".to_string());
        }
        self.relic_accelerate_charges += 1;
        Ok(())
    }

    pub fn activate_militia_inspire(&mut self) -> Result<(), String> {
        if !self.spend_collective_flow(20.0) {
            return Err("集体干劲不足（需 20 点）".to_string());
        }
        self.militia_inspire_secs =
            (self.militia_inspire_secs + ERA3_MILITIA_BUFF_DURATION_SECS).min(3_600.0);
        Ok(())
    }

    pub fn charge_gold_forge(&mut self) -> Result<(), String> {
        if !self.spend_collective_flow(20.0) {
            return Err("集体干劲不足（需 20 点）".to_string());
        }
        self.guaranteed_gold_forge_charges += 1;
        Ok(())
    }

    pub fn workforce_overview(&self) -> WorkforceOverviewDto {
        let cat = population_elders_catalog();
        let cur_tier = cat
            .housing_tiers
            .iter()
            .find(|t| t.level == self.workforce.housing_level)
            .unwrap_or(&cat.housing_tiers[0]);
        let next_tier = cat
            .housing_tiers
            .iter()
            .find(|t| t.level == self.workforce.housing_level + 1);
        let allocations = cat
            .professions
            .iter()
            .map(|prof| WorkforceAllocationDto {
                node_id: prof.id.clone(),
                label: prof.name.clone(),
                allocated: self.workforce.allocated_on(&prof.id),
                cap: prof.default_cap.min(self.workforce.total_capacity),
            })
            .collect();
        WorkforceOverviewDto {
            pool_id: self.workforce.pool_id.clone(),
            display_name: self.workforce.display_name.clone(),
            housing_level: self.workforce.housing_level,
            housing_name: cur_tier.name.clone(),
            total_capacity: self.workforce.total_capacity,
            allocated_total: self.workforce.allocated_total(),
            idle_count: self.workforce.idle_count(),
            next_housing_name: next_tier.map(|t| t.name.clone()),
            next_housing_capacity: next_tier.map(|t| t.capacity),
            next_housing_cost: next_tier.map(|t| t.cost_town_coins.round() as u64),
            morale_ration_enabled: false,
            morale_active: false,
            allocations,
        }
    }

    pub fn overview_dto(&self) -> Era3OverviewPanelDto {
        let cat = population_elders_catalog();
        let elders = cat
            .elders
            .iter()
            .map(|def| {
                let st = self.elders.get(&def.id);
                let rank = st.map(|s| s.rank).unwrap_or(1);
                let unlocked = st.is_some_and(|s| s.unlocked);
                let promote_cost = if unlocked && rank < def.max_rank {
                    Some(5_000.0 * (rank as f64) * (rank as f64))
                } else {
                    None
                };
                Era3ElderDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    tab_id: def.tab_id.clone(),
                    synergy_group: def.synergy_group.clone(),
                    effect_key: def.effect_key.clone(),
                    base_bonus: def.base_bonus,
                    unlocked,
                    stationed: st.is_some_and(|s| s.stationed),
                    rank,
                    max_rank: def.max_rank,
                    promote_cost,
                    workforce_cost: def.workforce_cost,
                }
            })
            .collect();
        let mut total_trait_holders = 0_u32;
        let trait_summary: Vec<Era3TraitSummaryDto> = cat
            .traits
            .iter()
            .filter_map(|tr| {
                let count = self.trait_counts.get(&tr.id).copied().unwrap_or(0);
                if count > 0 {
                    total_trait_holders += count;
                    Some(Era3TraitSummaryDto {
                        id: tr.id.clone(),
                        name: tr.name.clone(),
                        rarity: tr.rarity.clone(),
                        count,
                        bonus_value: tr.bonus_value,
                    })
                } else {
                    None
                }
            })
            .collect();
        Era3OverviewPanelDto {
            unlocked: self.unlocked,
            town_coins_display: self.town_coins.format_short(),
            town_coins_raw: self.town_coins.to_f64_clamped(),
            era3_earned_display: self.era3_total_town_coins_earned.format_short(),
            era3_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.estimated_town_coins_per_sec()).format_short()
            ),
            science_points: self.science_points,
            collective_flow_energy: self.collective_flow_energy.floor() as u32,
            collective_flow_energy_max: MAX_COLLECTIVE_FLOW_ENERGY as u32,
            village_overdrive_secs: self.village_overdrive_secs.ceil() as u32,
            militia_inspire_secs: self.militia_inspire_secs.ceil() as u32,
            guaranteed_gold_forge_charges: self.guaranteed_gold_forge_charges,
            active_preset: self.active_preset.clone(),
            active_synergy_count: self.active_synergy_count(),
            elder_mult: self.elder_output_multiplier(),
            trait_mult: self.trait_output_multiplier(),
            compendium_mult: self.progression.average_compendium_multiplier(),
            total_trait_holders,
            trait_summary,
            workforce: self.workforce_overview(),
            elders,
            unlocked_tabs: self.unlocked_tabs(),
            next_unlock_hint: self.next_unlock_hint(),
            secondary_gates: self.secondary_gates(),
        }
    }

    pub fn sync_m2_metrics(&mut self) {
        self.unlock_metrics.map01_explore_pct = self.wilderness.map_explore_pct("map_01");
        self.unlock_metrics.map02_explore_pct = self.wilderness.map_explore_pct("map_02");
        self.unlock_metrics.map03_explore_pct = self.wilderness.map_explore_pct("map_03");
        self.unlock_metrics.map04_explore_pct = self.wilderness.map_explore_pct("map_04");
        self.unlock_metrics.map07_unlocked =
            self.wilderness.maps.get("map_07").is_some_and(|m| m.unlocked);
        self.unlock_metrics.metallurgy_batches = self.metallurgy.total_batches;
        self.unlock_metrics.smithy_gear_crafted = self.metallurgy.smithy_gear_crafted;
        if self.metallurgy.highest_equip_tier >= 3 {
            self.unlock_metrics.iron_tools_unlocked = true;
        }
        self.unlock_metrics.active_shipping_routes = self.shipping.active_routes.len() as u32;
        self.unlock_metrics.hydro_total_kw = self.hydro.effective_output_kw;
        self.unlock_metrics.peak_morale_pct = self.civic.peak_morale_pct;
        self.unlock_metrics.clinic_tonics_brewed = self.civic.total_tonics_brewed;
        self.unlock_metrics.academy_level = self.research.academy_level;
        self.unlock_metrics.completed_topics_count = self.research.completed_topics.len();
        self.unlock_metrics.repaired_relics_count = self.research.repaired_relics.len();
        self.unlock_metrics.combat_stage_cleared = self.militia.max_stage_cleared;
        self.unlock_metrics.active_policy_slots = self.militia.active_policy_count();
        self.unlock_metrics.unlocked_techs_count = self.progression.unlocked_techs.len();
        self.unlock_metrics.discovered_compendium_count =
            self.progression.discovered_compendium.len();
        self.unlock_metrics.completed_trials_count = self.progression.completed_trials.len();
        self.unlock_metrics.town_charter_completed = self.progression.town_charter_completed;
        self.hydro.drought_trial_cleared = self
            .progression
            .completed_trials
            .iter()
            .any(|t| t == "trial_flood");
    }

    /// Ticks Era 3 subsystems; returns Era 2 ceramic jars produced.
    pub fn step_era3(
        &mut self,
        dt_secs: f64,
        focus_mult: f64,
        season: &str,
        era2_dish_variety: usize,
    ) -> u64 {
        self.step_era3_with_industry_mult(dt_secs, focus_mult, season, era2_dish_variety, 1.0)
    }

    pub fn step_era3_with_industry_mult(
        &mut self,
        dt_secs: f64,
        focus_mult: f64,
        season: &str,
        era2_dish_variety: usize,
        self_industry_mult: f64,
    ) -> u64 {
        if !self.unlocked || dt_secs <= 0.0 {
            return 0;
        }
        let overdrive_mult = if self.village_overdrive_secs > 0.0 { 2.0 } else { 1.0 };
        self.hydro.water_spirit_set_active = self.research.has_set("set_03");
        let maint_workers = self.workforce.allocated_on("brewer_weaver");
        let hydro_mult = self.hydro.step(dt_secs, season, maint_workers);

        self.civic.step(
            dt_secs,
            self.workforce.housing_level,
            self.workforce.allocated_on("public_chef"),
            self.workforce.allocated_on("tavern_server"),
            self.workforce.allocated_on("herbalist"),
            era2_dish_variety,
            self.shipping.pleasure_boat_morale_bonus(),
            focus_mult * overdrive_mult,
        );
        let morale_mult = self.civic.morale_output_multiplier();
        let fest_mult = self.militia.festival_multiplier();
        let tech_mult = self.progression.tech_output_multiplier();
        let elder_mult = self.elder_output_multiplier();
        let trait_mult = self.trait_output_multiplier();
        let comp_mult = self.progression.average_compendium_multiplier();
        let speed_mult = focus_mult
            * overdrive_mult
            * hydro_mult
            * morale_mult
            * fest_mult
            * tech_mult
            * elder_mult
            * trait_mult
            * comp_mult;
        let active_route_maps = self.shipping.active_route_map_ids();

        let gather_workers = self.workforce.allocated_on("farmer")
            + self.workforce.allocated_on("herder")
            + self.workforce.allocated_on("lumberjack")
            + self.workforce.allocated_on("quarryman")
            + self.workforce.allocated_on("miner");
        let w_clues =
            self.wilderness
                .step(dt_secs, gather_workers, speed_mult, &active_route_maps);
        for (cid, qty) in w_clues {
            *self.clues.entry(cid).or_insert(0) += qty;
        }
        let bonus_frags = self.wilderness.take_milestone_fragments();
        if bonus_frags > 0 {
            self.research.fragments_total += bonus_frags;
        }

        let mut workers_by_workshop = HashMap::new();
        workers_by_workshop.insert("smelter".to_string(), self.workforce.allocated_on("smelter"));
        workers_by_workshop.insert(
            "blacksmith".to_string(),
            self.workforce.allocated_on("blacksmith"),
        );
        workers_by_workshop.insert("kiln".to_string(), self.workforce.allocated_on("potter"));
        workers_by_workshop.insert(
            "lumber_stone".to_string(),
            self.workforce.allocated_on("carpenter") + self.workforce.allocated_on("mason"),
        );
        let ceramic_jars = self.metallurgy.step(
            dt_secs,
            &workers_by_workshop,
            speed_mult * self_industry_mult.max(1.0),
            &mut self.guaranteed_gold_forge_charges,
        );

        let river_fishers = self.workforce.allocated_on("river_fisher");
        let river_clues = self.shipping.step(dt_secs, river_fishers, speed_mult);
        if river_clues > 0 {
            *self.clues.entry("clue_river".to_string()).or_insert(0) += river_clues;
        }

        // Sync metrics before secondary gate checks for research/archaeology
        self.sync_m2_metrics();
        let arch_unlocked = self.secondary_gates().archaeology_relic_room_unlocked;
        let sci_mult = if self.progression.armillary_relic_owned {
            1.50
        } else {
            1.0
        };
        let prev_relics_len = self.research.repaired_relics.len();
        let prev_topics_len = self.research.completed_topics.len();
        let sci_earned = self.research.step(
            dt_secs,
            self.workforce.allocated_on("scholar"),
            self.workforce.allocated_on("archaeologist"),
            speed_mult * sci_mult * (1.0 + self.militia.policy_bonus("science")),
            arch_unlocked,
            &mut self.relic_accelerate_charges,
        );
        self.add_science(sci_earned);

        let prev_stage = self.militia.max_stage_cleared;
        let prev_policies_len = self.militia.ever_used_policies.len();
        let war_spirit = self.research.has_set("set_05");
        self.militia.step(
            dt_secs,
            self.workforce.allocated_on("militia"),
            self.metallurgy.highest_equip_tier,
            self.metallurgy.gold_gear_count,
            self.militia_inspire_secs > 0.0,
            war_spirit,
            &mut self.civic.battle_heal_charges,
            speed_mult,
        );

        self.run_governance_automation(dt_secs, season);
        self.progression.check_inspirations(
            self.workforce.total_capacity,
            self.civic.era2_vintages_consumed,
            self.research.completed_topics.len(),
            self.research.repaired_relics.len(),
            self.governance.enabled_rules.len(),
            self.governance.stable_run_secs,
        );

        self.sync_m2_metrics();
        // Auto-discover compendium entries only when counts change to keep 48h offline O(1).
        if self.research.repaired_relics.len() != prev_relics_len {
            let repaired_relics = self.research.repaired_relics.clone();
            for rid in &repaired_relics {
                if let Some(idx) = science_archaeology_militia_catalog()
                    .relics
                    .iter()
                    .position(|r| &r.id == rid)
                {
                    self.progression.discover_by_category_index("relic_frag", idx);
                }
            }
        }
        if self.research.completed_topics.len() != prev_topics_len {
            let completed_topics = self.research.completed_topics.clone();
            for tid in &completed_topics {
                if let Some(idx) = science_archaeology_militia_catalog()
                    .research_topics
                    .iter()
                    .position(|t| &t.id == tid)
                {
                    self.progression
                        .discover_by_category_index("relic_frag", 36 + idx);
                }
            }
        }
        if self.militia.max_stage_cleared != prev_stage {
            self.progression
                .discover_up_to_in_category("militia_foe", self.militia.max_stage_cleared as usize);
        }
        if self.militia.ever_used_policies.len() != prev_policies_len {
            let used_policies = self.militia.ever_used_policies.clone();
            for pid in &used_policies {
                if let Some(idx) = science_archaeology_militia_catalog()
                    .policies
                    .iter()
                    .position(|p| &p.id == pid)
                {
                    self.progression
                        .discover_by_category_index("militia_foe", 40 + idx);
                }
            }
        }
        if self.civic.total_tonics_brewed > 0 {
            if let Some(tid) = self.civic.selected_tonic_id.clone() {
                if let Some(idx) = market_tavern_clinic_catalog()
                    .tonics
                    .iter()
                    .position(|t| t.id == tid)
                {
                    self.progression
                        .discover_by_category_index("market_tonic", 28 + idx);
                }
            }
        }
        let max_merchants = self.secondary_gates().max_merchants_unlocked;
        self.market.step(dt_secs, max_merchants);
        ceramic_jars
    }

    pub fn collect_all_outputs(&mut self) -> u64 {
        let mut total = 0_u64;
        for (k, v) in self.wilderness.collect_all_pending() {
            self.discover_goods_in_compendium(&k);
            *self.goods.entry(k).or_insert(0) += v;
            total += v;
        }
        for (k, v) in self.metallurgy.collect_all_pending() {
            self.discover_goods_in_compendium(&k);
            *self.goods.entry(k).or_insert(0) += v;
            total += v;
        }
        for (k, v) in self.shipping.collect_all_pending() {
            self.discover_goods_in_compendium(&k);
            *self.goods.entry(k).or_insert(0) += v;
            total += v;
        }
        total
    }

    pub fn open_map(&mut self, map_id: &str) -> Result<f64, String> {
        let cost = self.wilderness.can_open_map(
            map_id,
            self.workforce.housing_level,
            self.unlock_metrics.iron_tools_unlocked,
            self.unlock_metrics.academy_level,
            self.unlock_metrics.combat_stage_cleared,
            self.unlock_metrics.clinic_tonics_brewed,
        )?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，开启地图需要 {cost:.0} 通宝"));
        }
        self.wilderness.unlock_map(map_id);
        self.sync_m2_metrics();
        Ok(cost)
    }

    pub fn upgrade_workshop_queues(&mut self, workshop_id: &str) -> Result<u8, String> {
        let cost = self.metallurgy.upgrade_queue_cost(workshop_id)?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，扩建并行队列需要 {cost:.0} 通宝"));
        }
        self.metallurgy.upgrade_queues(workshop_id)
    }

    pub fn build_ship(&mut self, ship_id: &str) -> Result<f64, String> {
        let cost = self.shipping.build_ship_cost(ship_id)?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，建造船只需要 {cost:.0} 通宝"));
        }
        self.shipping.add_ship(ship_id);
        if let Some(idx) = wilderness_shipping_catalog()
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        {
            self.progression
                .discover_by_category_index("hydro_ship", 12 + idx);
        }
        Ok(cost)
    }

    pub fn toggle_route(&mut self, route_id: &str) -> Result<bool, String> {
        let crew = self.workforce.allocated_on("river_fisher");
        let res = self.shipping.toggle_route(route_id, crew)?;
        if res {
            if let Some(idx) = wilderness_shipping_catalog()
                .routes
                .iter()
                .position(|r| r.id == route_id)
            {
                self.progression
                    .discover_by_category_index("hydro_ship", 22 + idx);
            }
        }
        self.sync_m2_metrics();
        Ok(res)
    }

    pub fn sell_all_overflow(&mut self) -> (u64, f64) {
        let (qty, coins) = self.market.sell_all_overflow(&mut self.goods);
        if coins > 0.0 {
            self.add_town_coins(coins);
        }
        (qty, coins)
    }

    pub fn open_mystery_box(&mut self, box_id: &str) -> Result<(String, u64), String> {
        let tier = self.secondary_gates().merchant_tier;
        let (cost, item_id, qty, clue_id) = self.market.open_mystery_box(box_id, tier)?;
        if !self.spend_town_coins(cost) {
            self.market.boxes_opened = self.market.boxes_opened.saturating_sub(1);
            return Err(format!("村镇通宝不足，开启盲盒需要 {cost:.0} 通宝"));
        }
        self.discover_goods_in_compendium(&item_id);
        if let Some(idx) = market_tavern_clinic_catalog()
            .mystery_boxes
            .iter()
            .position(|b| b.id == box_id)
        {
            self.progression
                .discover_by_category_index("market_tonic", 12 + idx);
        }
        *self.goods.entry(item_id.clone()).or_insert(0) += qty;
        *self.clues.entry(clue_id).or_insert(0) += 1;
        Ok((item_id, qty))
    }

    pub fn build_hydro_facility(&mut self, facility_id: &str) -> Result<f64, String> {
        let dam_unlocked = self.secondary_gates().dam_flywheel_unlocked;
        let cost = self.hydro.build_cost(facility_id, dam_unlocked)?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，建造水力设施需要 {cost:.0} 通宝"));
        }
        self.hydro.add_facility(facility_id);
        if let Some(idx) = metallurgy_hydro_catalog()
            .hydro_facilities
            .iter()
            .position(|f| f.id == facility_id)
        {
            self.progression
                .discover_by_category_index("hydro_ship", idx);
        }
        let season = self.hydro.current_season.clone();
        let maint = self.workforce.allocated_on("brewer_weaver");
        self.hydro.step(0.0, &season, maint);
        self.sync_m2_metrics();
        Ok(cost)
    }

    pub fn set_hydro_priority(&mut self, facility_id: &str, priority: u8) -> Result<(), String> {
        self.hydro.set_priority(facility_id, priority)?;
        let season = self.hydro.current_season.clone();
        let maint = self.workforce.allocated_on("brewer_weaver");
        self.hydro.step(0.0, &season, maint);
        Ok(())
    }

    pub fn upgrade_academy(&mut self) -> Result<(u8, String), String> {
        let (lvl, name, cost) = self.research.upgrade_academy_cost(self.workforce.total_capacity)?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，升级「{name}」需要 {cost:.0} 通宝"));
        }
        self.research.academy_level = lvl;
        self.sync_m2_metrics();
        Ok((lvl, name))
    }

    pub fn start_relic_repair(&mut self, relic_id: &str) -> Result<String, String> {
        self.sync_m2_metrics();
        let arch_unlocked = self.secondary_gates().archaeology_relic_room_unlocked;
        self.research.start_relic_repair(relic_id, arch_unlocked)
    }

    pub fn claim_battle_loot(&mut self) -> (f64, u64) {
        let (coins, frags) = self.militia.claim_pending_loot();
        if coins > 0.0 {
            self.add_town_coins(coins);
        }
        if frags > 0 {
            self.research.fragments_total += frags;
        }
        (coins, frags)
    }

    pub fn upgrade_defense(&mut self) -> Result<(u8, &'static str), String> {
        let (lvl, name, cost) = self.militia.upgrade_defense_cost()?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，修建「{name}」需要 {cost:.0} 通宝"));
        }
        self.militia.defense_level = lvl;
        Ok((lvl, name))
    }

    pub fn start_festival(&mut self, festival_id: &str) -> Result<String, String> {
        self.sync_m2_metrics();
        let unlocked = self.secondary_gates().festivals_unlocked;
        let (name, cost, dur, mult) = self.militia.validate_festival(festival_id, unlocked)?;
        if !self.spend_town_coins(cost) {
            return Err(format!("村镇通宝不足，举办「{name}」需要 {cost:.0} 通宝"));
        }
        self.militia.activate_festival(festival_id, name.clone(), dur, mult);
        Ok(name)
    }

    pub fn run_governance_automation(&mut self, dt_secs: f64, season: &str) {
        if !self.governance.master_enabled || self.governance.enabled_rules.is_empty() {
            return;
        }
        self.governance.stable_run_secs += dt_secs;
        if self.governance.has_group_rule("population") && self.workforce.idle_count() > 0 {
            if self.allocate_profession("miner", 1).is_ok() {
                self.governance.total_auto_actions += 1;
            }
        }
        if self.governance.has_group_rule("hydro_prod") {
            let collected = self.collect_all_outputs();
            if collected > 0 {
                self.governance.total_auto_actions += 1;
            }
        }
        if self.governance.has_group_rule("civic_clinic") && season == "winter" {
            if self.civic.selected_tonic_id.as_deref() != Some("tonic_01") {
                let _ = self.civic.select_tonic("tonic_01");
                self.governance.total_auto_actions += 1;
            }
        }
        if self.governance.has_group_rule("combat_market") {
            let (coins, frags) = self.claim_battle_loot();
            if coins > 0.0 || frags > 0 {
                self.governance.total_auto_actions += 1;
            }
            let (sold, _) = self.sell_all_overflow();
            if sold > 0 {
                self.governance.total_auto_actions += 1;
            }
        }
    }

    pub fn unlock_tech(&mut self, tech_id: &str) -> Result<String, String> {
        let (name, sci_cost, coin_cost) = self.progression.validate_unlock_tech(tech_id)?;
        if self.science_points + 1e-6 < sci_cost {
            return Err(format!("科研点数不足，研发「{name}」需要 {sci_cost:.0} 点"));
        }
        if !self.spend_town_coins(coin_cost) {
            return Err(format!("村镇通宝不足，研发「{name}」需要 {coin_cost:.0} 通宝"));
        }
        self.spend_science(sci_cost);
        self.progression.record_tech(tech_id);
        self.sync_m2_metrics();
        Ok(name)
    }

    pub fn use_clue(&mut self, clue_id: &str) -> Result<Option<String>, String> {
        let count = self.clues.get(clue_id).copied().unwrap_or(0);
        if count == 0 {
            return Err(format!("线索道具「{clue_id}」库存不足"));
        }
        let revealed = self.progression.use_clue(clue_id)?;
        if let Some(q) = self.clues.get_mut(clue_id) {
            *q -= 1;
        }
        if revealed.is_none() {
            self.add_town_coins(2_500.0);
            self.add_science(150.0);
        }
        self.sync_m2_metrics();
        Ok(revealed)
    }

    pub fn progress_score(&self) -> u64 {
        (self.workforce.total_capacity as u64) / 5
            + self.metallurgy.total_batches
            + (self.militia.max_stage_cleared as u64) * 2
            + (self.progression.unlocked_techs.len() as u64)
    }

    pub fn claim_milestone(&mut self, milestone_id: &str) -> Result<f64, String> {
        let reward = self
            .progression
            .claim_milestone(milestone_id, self.progress_score())?;
        self.add_town_coins(reward);
        Ok(reward)
    }

    pub fn claim_all_milestones(&mut self) -> (usize, f64) {
        let (cnt, reward) = self.progression.claim_all_milestones(self.progress_score());
        if reward > 0.0 {
            self.add_town_coins(reward);
        }
        (cnt, reward)
    }

    pub fn complete_trial(&mut self, trial_id: &str) -> Result<(String, String), String> {
        self.sync_m2_metrics();
        let res = self.progression.complete_trial(
            trial_id,
            self.hydro.effective_output_kw,
            self.militia.max_stage_cleared,
            self.metallurgy.total_batches,
        )?;
        self.sync_m2_metrics();
        Ok(res)
    }

    pub fn complete_town_charter(&mut self) -> Result<f64, String> {
        self.sync_m2_metrics();
        let cost = self.progression.complete_town_charter(
            self.workforce.total_capacity,
            self.militia.max_stage_cleared,
            self.research.repaired_relics.len(),
            self.town_coins.to_f64_clamped(),
        )?;
        self.spend_town_coins(cost);
        self.sync_m2_metrics();
        Ok(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::era3::catalog::*;

    #[test]
    fn six_era3_catalogs_load_with_exact_counts() {
        let pop = population_elders_catalog();
        assert_eq!(pop.housing_tiers.len(), 8);
        assert_eq!(pop.professions.len(), 18);
        assert_eq!(pop.presets.len(), 4);
        assert_eq!(pop.traits.len(), 48);
        assert_eq!(pop.elders.len(), 16);
        assert_eq!(pop.elder_synergies.len(), 4);
        assert!(pop.elders.iter().all(|e| e.workforce_cost == 0));

        let wild = wilderness_shipping_catalog();
        assert_eq!(wild.maps.len(), 8);
        let total_res: usize = wild.maps.iter().map(|m| m.resources.len()).sum();
        assert_eq!(total_res, 80);
        assert_eq!(wild.ships.len(), 10);
        assert_eq!(wild.routes.len(), 8);
        assert_eq!(wild.river_fish.len(), 40);

        let met = metallurgy_hydro_catalog();
        assert_eq!(met.recipes.len(), 84);
        assert_eq!(met.hydro_facilities.len(), 12);

        let mkt = market_tavern_clinic_catalog();
        assert_eq!(mkt.merchants.len(), 12);
        assert_eq!(mkt.mystery_boxes.len(), 16);
        assert_eq!(mkt.tavern_events.len(), 12);
        assert_eq!(mkt.tonics.len(), 24);

        let sci = science_archaeology_militia_catalog();
        assert_eq!(sci.academy_tiers.len(), 4);
        assert_eq!(sci.research_topics.len(), 16);
        assert_eq!(sci.relic_sets.len(), 6);
        assert_eq!(sci.relics.len(), 36);
        assert_eq!(sci.policies.len(), 24);
        assert_eq!(sci.festivals.len(), 16);
        assert_eq!(sci.militia_units.len(), 4);
        assert_eq!(sci.combat_stages.len(), 40);

        let auto = automation_tech_compendium_catalog();
        assert_eq!(auto.automation_rules.len(), 60);
        assert_eq!(auto.techs.len(), 180);
        assert_eq!(auto.inspirations.len(), 40);
        assert_eq!(auto.milestones.len(), 160);
        assert_eq!(auto.clues.len(), 6);
        assert_eq!(auto.compendium.len(), 520);
        assert_eq!(auto.trials.len(), 3);
    }

    #[test]
    fn housing_presets_traits_and_elders_work() {
        let mut s = Era3State::default();
        s.unlocked = true;
        assert_eq!(s.workforce.total_capacity, 30);

        s.add_town_coins(1_200.0);
        let (name, cap) = s.upgrade_housing().expect("upgrade to lv1");
        assert_eq!(name, "夯土农屋");
        assert_eq!(cap, 45);

        let preset_name = s.apply_profession_preset("science").expect("apply preset");
        assert_eq!(preset_name, "白天科研流");
        assert!(s.workforce.allocated_on("scholar") > 0);
        assert!(s.workforce.allocated_total() <= 45);

        s.add_villager_trait("trait_03", 4);
        assert!((s.trait_bonus("offline_rate") - 1.80).abs() < 1e-6);

        for eid in ["elder_01", "elder_09", "elder_12"] {
            s.elders.insert(
                eid.to_string(),
                ElderState {
                    unlocked: true,
                    stationed: false,
                    rank: 1,
                },
            );
            s.station_elder(eid, true).expect("station elder");
        }
        assert_eq!(s.active_synergy_count(), 1);
        assert_eq!(s.workforce.allocated_on("elder_01"), 0);
    }

    #[test]
    fn strict_and_gates_and_starting_coins_isolation() {
        let mut s = Era3State::default();
        s.unlocked = true;
        s.add_starting_town_coins(1_500.0);

        assert_eq!(s.unlocked_tabs(), vec!["wilderness", "market_warehouse", "e3_compendium"]);
        assert!(s.next_unlock_hint().is_some());
        assert_eq!(s.secondary_gates().merchant_tier, 0);

        // Even with map exploration >= 20% and pop >= 40, starting coins do NOT unlock metallurgy
        s.unlock_metrics.map01_explore_pct = 25.0;
        s.unlock_metrics.map02_explore_pct = 25.0;
        s.workforce.total_capacity = 45;
        assert!(!s.unlocked_tabs().contains(&"metallurgy".to_string()));

        // Once Era 3 earned coins >= 20,000, metallurgy unlocks (2,000 is not enough)
        s.add_town_coins(2_000.0);
        assert!(!s.unlocked_tabs().contains(&"metallurgy".to_string()));
        s.add_town_coins(18_000.0);
        assert!(s.unlocked_tabs().contains(&"metallurgy".to_string()));
        assert!(!s.unlocked_tabs().contains(&"shipping".to_string()));

        // Shipping requires metallurgy_batches >= 30 AND housing_level >= 3 AND earned >= 100,000
        s.unlock_metrics.metallurgy_batches = 30;
        s.workforce.housing_level = 3;
        assert!(!s.unlocked_tabs().contains(&"shipping".to_string()));
        s.add_town_coins(80_000.0);
        assert!(s.unlocked_tabs().contains(&"shipping".to_string()));
    }

    #[test]
    fn compendium_auto_discovery_and_multipliers_work() {
        let mut s = Era3State::default();
        s.unlocked = true;
        s.add_town_coins(50_000.0);
        let _ = s.allocate_profession("miner", 5);
        s.step_era3(120.0, 1.0, "spring", 0);
        let collected = s.collect_all_outputs();
        assert!(collected > 0);
        let after_collect = s.progression.discovered_compendium.len();
        assert!(after_collect > 0, "collecting outputs must discover compendium entries");

        let _ = s.build_hydro_facility("hydro_01");
        let _ = s.build_ship("ship_01");
        assert!(s.progression.discovered_compendium.len() > after_collect);

        let before_mult = s.elder_output_multiplier() * s.trait_output_multiplier();
        for eid in ["elder_01", "elder_09", "elder_12"] {
            s.elders.insert(
                eid.to_string(),
                ElderState {
                    unlocked: true,
                    stationed: false,
                    rank: 1,
                },
            );
            let _ = s.station_elder(eid, true);
        }
        s.add_villager_trait("trait_03", 4);
        let after_mult = s.elder_output_multiplier() * s.trait_output_multiplier();
        assert!(after_mult > before_mult);
    }

    #[test]
    fn enriched_panel_dtos_expose_full_catalog_items() {
        let s = Era3State::default();
        assert_eq!(s.metallurgy.panel_dto().recipes.len(), 84);
        assert_eq!(s.shipping.panel_dto().ships.len(), 10);
        assert_eq!(s.shipping.panel_dto().routes.len(), 8);
        assert_eq!(s.market.panel_dto(&s.goods).mystery_boxes.len(), 16);
        assert_eq!(s.civic.panel_dto().tavern_events.len(), 12);
        assert_eq!(s.civic.panel_dto().tonics.len(), 24);
        let res_dto = s.research.panel_dto();
        assert_eq!(res_dto.topics.len(), 16);
        assert_eq!(res_dto.relic_sets.len(), 6);
        let total_relics: usize = res_dto.relic_sets.iter().map(|rs| rs.relics.len()).sum();
        assert_eq!(total_relics, 36);
        let mil_dto = s.militia.panel_dto(0, 0, 0, false, false);
        assert_eq!(mil_dto.policies.len(), 24);
        assert_eq!(mil_dto.festivals.len(), 16);
        assert_eq!(s.governance.panel_dto().rules.len(), 60);
        let prog_dto = s.progression.panel_dto(&s.clues, 30, 0, 0, 0.0, 0, 0);
        assert_eq!(prog_dto.techs.len(), 5);
        assert_eq!(prog_dto.total_techs_count, 180);
        assert_eq!(prog_dto.clues.len(), 6);
        assert_eq!(prog_dto.compendium_categories.len(), 7);
        assert_eq!(prog_dto.trials.len(), 3);
        assert_eq!(prog_dto.town_charter_checks.len(), 6);
    }

    #[test]
    fn profession_presets_leave_zero_idle_villagers() {
        let mut s = Era3State::default();
        s.unlocked = true;
        for cap in [30_u32, 45, 150, 520] {
            s.workforce.total_capacity = cap;
            for pid in ["balanced", "science", "infra", "militia"] {
                s.apply_profession_preset(pid).expect("preset");
                assert_eq!(
                    s.workforce.idle_count(),
                    0,
                    "preset {pid} at capacity {cap} left idle villagers"
                );
            }
        }
    }
}
