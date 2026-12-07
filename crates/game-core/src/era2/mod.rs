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

pub fn nobility_level_for_rep(rep: u64) -> u8 {
    match rep {
        0..=99 => 1,
        100..=299 => 2,
        300..=699 => 3,
        700..=1_499 => 4,
        1_500..=2_999 => 5,
        3_000..=5_999 => 6,
        6_000..=11_999 => 7,
        12_000..=23_999 => 8,
        24_000..=49_999 => 9,
        _ => 10,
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
    #[serde(default = "default_true")]
    pub warehouse_auto_lock: bool,
}

fn default_true() -> bool {
    true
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
            warehouse_auto_lock: true,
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
        self.unlocked_tabs_with_compendium(0)
    }

    pub fn unlocked_tabs_with_compendium(&self, _discovered_compendium: usize) -> Vec<String> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.total_silver_earned.to_f64_clamped();
        let barns_cnt = self.livestock.barns.len();
        let harvests = self.livestock.total_animal_harvests;
        let batches = self.workshops.total_batches;
        let techs = self.progression.unlocked_techs.len();
        let uncorked = self.cellar.total_uncorked;
        let tier2_uncorked = self.cellar.tier2_plus_uncorked;
        let orders = self.commerce.total_orders_completed;
        let nobles = self.commerce.total_noble_orders_completed;
        let auctions = self.commerce.auctions_completed;
        let cooked = self.kitchen.total_cooked;
        let crafted = self.crafts.total_crafted;
        let nob_lv = nobility_level_for_rep(self.reputation);
        let legacy = self.progression.expo_completed;

        let mut tabs = vec![
            "trusteeship".to_string(),
            "livestock".to_string(),
            "warehouse".to_string(),
            "e2_compendium".to_string(),
        ];
        if legacy || batches > 0 || (barns_cnt >= 2 && harvests >= 60 && earned >= 15_000.0) {
            tabs.push("workshops".to_string());
        }
        if legacy || techs > 0 || (batches >= 25 && earned >= 60_000.0) {
            tabs.push("e2_tech".to_string());
        }
        if legacy || uncorked > 0 || (batches >= 80 && barns_cnt >= 3 && techs >= 8) {
            tabs.push("cellar".to_string());
        }
        if legacy
            || orders > 0
            || (uncorked >= 3 && tier2_uncorked >= 1 && earned >= 250_000.0)
        {
            tabs.push("commerce".to_string());
        }
        if legacy || cooked > 0 || (orders >= 10 && self.reputation >= 60 && techs >= 18) {
            tabs.push("kitchen".to_string());
        }
        if legacy || crafted > 0 || (cooked >= 20 && nob_lv >= 3 && earned >= 1_000_000.0) {
            tabs.push("crafts".to_string());
        }
        if legacy
            || self.greenhouse.total_greenhouse_harvests > 0
            || (crafted >= 15 && self.reputation >= 200 && techs >= 35)
        {
            tabs.push("greenhouse".to_string());
        }
        if legacy
            || !self.manor.owned_furniture.is_empty()
            || (nobles >= 3 && auctions >= 2 && nob_lv >= 5)
        {
            tabs.push("manor".to_string());
        }
        tabs
    }

    pub fn unlock_roadmap(&self) -> Vec<crate::command::UnlockRoadmapItemDto> {
        use crate::command::{UnlockConditionDto, UnlockRoadmapItemDto};
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.total_silver_earned.to_f64_clamped();
        let earned_s = BigNumber::from_f64(earned).format_short();
        let barns_cnt = self.livestock.barns.len();
        let harvests = self.livestock.total_animal_harvests;
        let batches = self.workshops.total_batches;
        let techs = self.progression.unlocked_techs.len();
        let uncorked = self.cellar.total_uncorked;
        let tier2_uncorked = self.cellar.tier2_plus_uncorked;
        let orders = self.commerce.total_orders_completed;
        let nobles = self.commerce.total_noble_orders_completed;
        let auctions = self.commerce.auctions_completed;
        let cooked = self.kitchen.total_cooked;
        let crafted = self.crafts.total_crafted;
        let nob_lv = nobility_level_for_rep(self.reputation);
        let tabs = self.unlocked_tabs();
        let has = |id: &str| tabs.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "workshops".to_string(),
                tab_name: "四系加工坊".to_string(),
                unlocked: has("workshops"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("牧舍 {barns_cnt}/2"),
                        met: barns_cnt >= 2,
                        source_hint: Some("在「牧舍畜牧」建造第 2 座牧舍".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("牧场收获 {harvests}/60"),
                        met: harvests >= 60,
                        source_hint: Some("派驻雇工自动收获牧舍物产".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增银币 {earned_s}/15k"),
                        met: earned >= 15_000.0,
                        source_hint: Some("在「庄园仓库」出售牧舍物产".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "e2_tech".to_string(),
                tab_name: "工艺科技".to_string(),
                unlocked: has("e2_tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("加工 {batches}/25 批"),
                        met: batches >= 25,
                        source_hint: Some("在「四系加工坊」派驻雇工加工".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增银币 {earned_s}/60k"),
                        met: earned >= 60_000.0,
                        source_hint: Some("出售加工品累计庄园银币".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "cellar".to_string(),
                tab_name: "地下陈酿酒窖".to_string(),
                unlocked: has("cellar"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("加工 {batches}/80 批"),
                        met: batches >= 80,
                        source_hint: Some("在「四系加工坊」累计加工".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("牧舍 {barns_cnt}/3"),
                        met: barns_cnt >= 3,
                        source_hint: Some("在「牧舍畜牧」扩建至 3 座牧舍".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {techs}/8"),
                        met: techs >= 8,
                        source_hint: Some("在「工艺科技」研发 8 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "commerce".to_string(),
                tab_name: "订单沙龙与拍卖".to_string(),
                unlocked: has("commerce"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("出窖 {uncorked}/3 桶"),
                        met: uncorked >= 3,
                        source_hint: Some("在「地下陈酿酒窖」入桶并开窖".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("含2阶+陈酿 {tier2_uncorked}/1"),
                        met: tier2_uncorked >= 1,
                        source_hint: Some("等待酒桶达 2 阶陈酿后开窖".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增银币 {earned_s}/250k"),
                        met: earned >= 250_000.0,
                        source_hint: Some("出售陈酿与加工品累计银币".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "kitchen".to_string(),
                tab_name: "灶台料理与套餐".to_string(),
                unlocked: has("kitchen"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("订单 {orders}/10 单"),
                        met: orders >= 10,
                        source_hint: Some("在「订单沙龙与拍卖」交付商会订单".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("口碑 {}/60", self.reputation),
                        met: self.reputation >= 60,
                        source_hint: Some("完成订单、科技或沙龙提升口碑".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {techs}/18"),
                        met: techs >= 18,
                        source_hint: Some("在「工艺科技」研发 18 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "crafts".to_string(),
                tab_name: "纺织印染与手工艺".to_string(),
                unlocked: has("crafts"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("料理 {cooked}/20 道"),
                        met: cooked >= 20,
                        source_hint: Some("在「灶台料理与套餐」烹制菜肴".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("爵位 {nob_lv}/3 级"),
                        met: nob_lv >= 3,
                        source_hint: Some("积累庄园口碑晋升爵位".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增银币 {earned_s}/1M"),
                        met: earned >= 1_000_000.0,
                        source_hint: Some("持续经营加工、订单与料理".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "greenhouse".to_string(),
                tab_name: "温室蜂场与内部物流".to_string(),
                unlocked: has("greenhouse"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("工艺品 {crafted}/15 件"),
                        met: crafted >= 15,
                        source_hint: Some("在「纺织印染与手工艺」制作工艺品".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("口碑 {}/200", self.reputation),
                        met: self.reputation >= 200,
                        source_hint: Some("完成贵族订单与沙龙提升口碑".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {techs}/35"),
                        met: techs >= 35,
                        source_hint: Some("在「工艺科技」研发 35 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "manor".to_string(),
                tab_name: "宅院装潢".to_string(),
                unlocked: has("manor"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("贵族单 {nobles}/3 套"),
                        met: nobles >= 3,
                        source_hint: Some("在「订单沙龙与拍卖」交付贵族订单".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("拍卖 {auctions}/2 场"),
                        met: auctions >= 2,
                        source_hint: Some("在「订单沙龙与拍卖」举办私密拍卖".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("爵位 {nob_lv}/5 级"),
                        met: nob_lv >= 5,
                        source_hint: Some("积累庄园口碑晋升至 5 级爵位".to_string()),
                    },
                ],
            },
        ]
    }

    pub fn next_unlock_hint(&self, _discovered_compendium: usize) -> Option<String> {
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
