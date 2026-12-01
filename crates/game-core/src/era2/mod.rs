pub mod cellar;
pub mod commerce;
pub mod crafts;
pub mod greenhouse;
pub mod kitchen;
pub mod livestock;
pub mod manor;
pub mod progression;
pub mod trusteeship;
pub mod workshops;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::workforce::{HousingTierDef, WorkforceNodeMeta, WorkforceOverviewDto, WorkforcePool};

use self::cellar::CellarState;
use self::commerce::CommerceState;
use self::crafts::CraftsState;
use self::greenhouse::GreenhouseState;
use self::kitchen::KitchenState;
use self::livestock::LivestockState;
use self::manor::ManorState;
use self::progression::Era2ProgressionState;
use self::trusteeship::TrusteeshipState;
use self::workshops::WorkshopsState;

pub const MAX_CRAFTSMANSHIP_ENERGY: f64 = 150.0;
pub const MAX_ERA2_WORKFORCE_CAPACITY: u32 = 36;
pub const ERA2_STARTING_SILVER_CAP: f64 = 5_000.0;
pub const ERA2_OVERDRIVE_DURATION_SECS: f64 = 900.0;

pub fn era2_dorm_tiers() -> Vec<HousingTierDef> {
    vec![
        HousingTierDef { level: 0, name: "庄园初始雇工舍".into(), capacity: 12, cost: 0 },
        HousingTierDef { level: 1, name: "西厢竹舍 · 一进".into(), capacity: 14, cost: 600 },
        HousingTierDef { level: 2, name: "西厢竹舍 · 扩建".into(), capacity: 16, cost: 1_800 },
        HousingTierDef { level: 3, name: "青瓦长工院 · 一进".into(), capacity: 18, cost: 4_500 },
        HousingTierDef { level: 4, name: "青瓦长工院 · 扩建".into(), capacity: 20, cost: 11_000 },
        HousingTierDef { level: 5, name: "青瓦长工院 · 满编".into(), capacity: 22, cost: 26_000 },
        HousingTierDef { level: 6, name: "工坊石砌宿舎 · 一进".into(), capacity: 24, cost: 60_000 },
        HousingTierDef { level: 7, name: "工坊石砌宿舎 · 扩建".into(), capacity: 26, cost: 140_000 },
        HousingTierDef { level: 8, name: "工坊石砌宿舎 · 厢房".into(), capacity: 28, cost: 320_000 },
        HousingTierDef { level: 9, name: "庄园偏院 · 一进".into(), capacity: 30, cost: 700_000 },
        HousingTierDef { level: 10, name: "庄园偏院 · 扩建".into(), capacity: 32, cost: 1_500_000 },
        HousingTierDef { level: 11, name: "庄园大总管府邸舍".into(), capacity: MAX_ERA2_WORKFORCE_CAPACITY, cost: 3_200_000 },
    ]
}

pub fn era2_workforce_nodes() -> Vec<WorkforceNodeMeta> {
    vec![
        WorkforceNodeMeta { node_id: "pasture".into(), label: "牧场照料".into(), default_cap: 12 },
        WorkforceNodeMeta { node_id: "livestock_breeding".into(), label: "百兽育种".into(), default_cap: 4 },
        WorkforceNodeMeta { node_id: "workshops".into(), label: "四系加工坊".into(), default_cap: 12 },
        WorkforceNodeMeta { node_id: "cellar".into(), label: "地下陈酿酒窖".into(), default_cap: 6 },
        WorkforceNodeMeta { node_id: "kitchen".into(), label: "家庭灶台".into(), default_cap: 4 },
        WorkforceNodeMeta { node_id: "crafts".into(), label: "纺织与手工艺".into(), default_cap: 6 },
        WorkforceNodeMeta { node_id: "greenhouse".into(), label: "温室与香氛坊".into(), default_cap: 6 },
    ]
}

pub fn market_saturation_multiplier(sold_count: u32) -> f64 {
    match sold_count {
        0..=20 => 1.0,
        21..=60 => 0.85,
        61..=120 => 0.70,
        121..=250 => 0.50,
        _ => 0.30,
    }
}

pub fn nobility_title_for_rep(rep: u64) -> &'static str {
    match rep {
        0..=99 => "1 级 · 见习庄主",
        100..=299 => "2 级 · 田舍主",
        300..=699 => "3 级 · 乡绅",
        700..=1_499 => "4 级 · 勋爵",
        1_500..=2_999 => "5 级 · 男爵",
        3_000..=5_999 => "6 级 · 子爵",
        6_000..=11_999 => "7 级 · 伯爵",
        12_000..=23_999 => "8 级 · 侯爵",
        24_000..=49_999 => "9 级 · 公爵",
        _ => "10 级 · 大领主",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Era2State {
    pub unlocked: bool,
    pub silver_coins: BigNumber,
    pub total_silver_earned: BigNumber,
    pub reputation: u64,
    pub craftsmanship_energy: f64,
    pub workshop_overdrive_secs: f64,
    pub breeding_shiny_catalyst_active: bool,
    pub craft_engrave_charges: u32,
    pub cellar_warp_count: u64,
    pub workforce: WorkforcePool,
    pub trusteeship: TrusteeshipState,
    pub livestock: LivestockState,
    pub workshops: WorkshopsState,
    pub cellar: CellarState,
    pub kitchen: KitchenState,
    pub crafts: CraftsState,
    pub greenhouse: GreenhouseState,
    pub commerce: CommerceState,
    pub manor: ManorState,
    pub progression: Era2ProgressionState,
    pub goods: HashMap<String, u64>,
    pub market_sales_count: HashMap<String, u32>,
}

impl Default for Era2State {
    fn default() -> Self {
        Self {
            unlocked: false,
            silver_coins: BigNumber::zero(),
            total_silver_earned: BigNumber::zero(),
            reputation: 0,
            craftsmanship_energy: 0.0,
            workshop_overdrive_secs: 0.0,
            breeding_shiny_catalyst_active: false,
            craft_engrave_charges: 0,
            cellar_warp_count: 0,
            workforce: WorkforcePool {
                pool_id: "era2_manor".to_string(),
                display_name: "庄园雇工".to_string(),
                housing_level: 0,
                total_capacity: 12,
                allocations: HashMap::new(),
                morale_ration_enabled: false,
            },
            trusteeship: TrusteeshipState::default(),
            livestock: LivestockState::default(),
            workshops: WorkshopsState::default(),
            cellar: CellarState::default(),
            kitchen: KitchenState::default(),
            crafts: CraftsState::default(),
            greenhouse: GreenhouseState::default(),
            commerce: CommerceState::default(),
            manor: ManorState::default(),
            progression: Era2ProgressionState::default(),
            goods: HashMap::new(),
            market_sales_count: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2OverviewPanelDto {
    pub unlocked: bool,
    pub silver_display: String,
    pub silver_raw: f64,
    pub reputation: u64,
    pub nobility_title: String,
    pub craftsmanship_energy: u32,
    pub craftsmanship_energy_max: u32,
    pub workshop_overdrive_secs: u32,
    pub breeding_shiny_catalyst_active: bool,
    pub craft_engrave_charges: u32,
    pub cellar_warp_count: u64,
    pub workforce: WorkforceOverviewDto,
    pub unlocked_tabs: Vec<String>,
}

impl Era2State {
    pub fn add_silver(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.silver_coins.to_f64_clamped() + amount;
        self.silver_coins = BigNumber::from_f64(next);
        let earned = self.total_silver_earned.to_f64_clamped() + amount;
        self.total_silver_earned = BigNumber::from_f64(earned);
    }

    pub fn spend_silver(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        let cur = self.silver_coins.to_f64_clamped();
        if cur + 1e-6 < amount {
            return false;
        }
        self.silver_coins = BigNumber::from_f64((cur - amount).max(0.0));
        true
    }

    pub fn unlocked_tabs(&self) -> Vec<String> {
        if !self.unlocked {
            return Vec::new();
        }
        let mut tabs = vec!["trusteeship".to_string(), "livestock".to_string()];
        if self.livestock.total_animal_harvests >= 1
            || self.reputation >= 10
            || self.silver_coins.to_f64_clamped() >= 200.0
        {
            tabs.push("workshops".to_string());
        }
        if self.workshops.total_batches >= 1
            || self.reputation >= 25
            || self.livestock.barns.len() >= 2
        {
            tabs.push("cellar".to_string());
        }
        if self.cellar.total_uncorked >= 1 || self.reputation >= 40 || self.workshops.total_batches >= 3 {
            tabs.push("kitchen".to_string());
        }
        if self.kitchen.total_cooked >= 1 || self.reputation >= 60 {
            tabs.push("crafts".to_string());
        }
        if self.crafts.total_crafted >= 1
            || self.reputation >= 80
            || self.silver_coins.to_f64_clamped() >= 3_000.0
        {
            tabs.push("greenhouse".to_string());
        }
        if self.livestock.total_animal_harvests >= 1
            || self.reputation >= 15
            || self.silver_coins.to_f64_clamped() >= 500.0
        {
            tabs.push("commerce".to_string());
        }
        if self.commerce.total_orders_completed >= 1
            || self.commerce.auctions_completed >= 1
            || self.reputation >= 100
        {
            tabs.push("manor".to_string());
        }
        if self.livestock.total_animal_harvests >= 1
            || self.reputation >= 15
            || self.silver_coins.to_f64_clamped() >= 300.0
        {
            tabs.push("e2_tech".to_string());
            tabs.push("e2_compendium".to_string());
        }
        tabs
    }

    pub fn workforce_overview(&self) -> WorkforceOverviewDto {
        let tiers = era2_dorm_tiers();
        let cur_tier = tiers
            .iter()
            .find(|t| t.level == self.workforce.housing_level)
            .unwrap_or(&tiers[0]);
        let next_tier = tiers.iter().find(|t| t.level == self.workforce.housing_level + 1);
        let allocations = era2_workforce_nodes()
            .into_iter()
            .map(|node| crate::workforce::WorkforceAllocationDto {
                allocated: self.workforce.allocated_on(&node.node_id),
                node_id: node.node_id,
                label: node.label,
                cap: node.default_cap,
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
            next_housing_cost: next_tier.map(|t| t.cost),
            morale_ration_enabled: false,
            morale_active: false,
            allocations,
        }
    }
}
