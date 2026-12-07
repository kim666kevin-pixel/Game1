use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const MASTER_FLORIST_UNLOCK_COST: u64 = 4_500;
pub const MAX_ACTIVE_AURAS: usize = 4;
pub const APIARY_INTERVAL_SECS: f64 = 600.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GreenhouseZone {
    Tropical,
    Mediterranean,
    Alpine,
}

impl GreenhouseZone {
    pub fn id(self) -> &'static str {
        match self {
            GreenhouseZone::Tropical => "tropical",
            GreenhouseZone::Mediterranean => "mediterranean",
            GreenhouseZone::Alpine => "alpine",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GreenhouseZone::Tropical => "热带雨林区",
            GreenhouseZone::Mediterranean => "地中海暖干区",
            GreenhouseZone::Alpine => "高寒荫棚区",
        }
    }

    pub fn unlock_cost(self) -> (u64, u64) {
        match self {
            GreenhouseZone::Tropical => (2_000, 50),
            GreenhouseZone::Mediterranean => (12_000, 200),
            GreenhouseZone::Alpine => (45_000, 500),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreenhouseCropDef {
    pub id: String,
    pub name: String,
    pub zone: GreenhouseZone,
    pub grow_secs: f64,
    pub base_silver_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoneyProductDef {
    pub id: String,
    pub name: String,
    pub base_silver_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FragranceDef {
    pub id: String,
    pub name: String,
    pub distill_secs: f64,
    pub base_silver_price: u64,
    pub raw_craft_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManorAuraDef {
    pub id: String,
    pub name: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColdStorageTierDef {
    pub tier: u8,
    pub name: String,
    pub silver_cost: u64,
    pub price_mult: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogisticsDef {
    pub id: String,
    pub name: String,
    pub silver_cost: u64,
    pub speed_bonus_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GreenhouseZoneState {
    pub zone: GreenhouseZone,
    pub unlocked: bool,
    pub crop_id: String,
    pub progress_secs: f64,
}

impl Default for GreenhouseZoneState {
    fn default() -> Self {
        Self {
            zone: GreenhouseZone::Tropical,
            unlocked: false,
            crop_id: "gh_coffee".to_string(),
            progress_secs: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GreenhouseState {
    pub zones: Vec<GreenhouseZoneState>,
    pub apiary_accum_secs: f64,
    pub apiary_cycle_index: usize,
    pub distill_recipe_id: String,
    pub distill_progress_secs: f64,
    pub distill_loop: bool,
    pub greenhouse_stock: HashMap<String, u64>,
    pub apiary_stock: HashMap<String, u64>,
    pub fragrance_stock: HashMap<String, u64>,
    pub active_auras: Vec<String>,
    pub cold_storage_tier: u8,
    pub unlocked_logistics: Vec<String>,
    pub master_florist_unlocked: bool,
    pub master_florist_enabled: bool,
    pub total_greenhouse_harvests: u64,
    pub total_fragrances_distilled: u64,
    pub last_coffee_day: u64,
    pub continuous_fuel_secs: f64,
}

impl Default for GreenhouseState {
    fn default() -> Self {
        Self {
            zones: default_zone_states(),
            apiary_accum_secs: 0.0,
            apiary_cycle_index: 0,
            distill_recipe_id: "frag_01".to_string(),
            distill_progress_secs: 0.0,
            distill_loop: true,
            greenhouse_stock: HashMap::new(),
            apiary_stock: HashMap::new(),
            fragrance_stock: HashMap::new(),
            active_auras: Vec::new(),
            cold_storage_tier: 0,
            unlocked_logistics: Vec::new(),
            master_florist_unlocked: false,
            master_florist_enabled: false,
            total_greenhouse_harvests: 0,
            total_fragrances_distilled: 0,
            last_coffee_day: 0,
            continuous_fuel_secs: 0.0,
        }
    }
}

impl GreenhouseState {
    pub fn ensure_zones(&mut self) {
        if self.zones.is_empty() {
            self.zones = default_zone_states();
        }
    }

    pub fn logistics_speed_multiplier(&self) -> f64 {
        1.0 + (self.unlocked_logistics.len() as f64) * 0.06
    }

    pub fn cold_storage_price_multiplier(&self) -> f64 {
        cold_storage_tiers()
            .into_iter()
            .find(|t| t.tier == self.cold_storage_tier)
            .map(|t| t.price_mult)
            .unwrap_or(1.0)
    }

    pub fn has_aura(&self, aura_id: &str) -> bool {
        self.active_auras.iter().any(|a| a == aura_id)
    }
}

fn default_zone_states() -> Vec<GreenhouseZoneState> {
    vec![
        GreenhouseZoneState {
            zone: GreenhouseZone::Tropical,
            unlocked: false,
            crop_id: "gh_coffee".to_string(),
            progress_secs: 0.0,
        },
        GreenhouseZoneState {
            zone: GreenhouseZone::Mediterranean,
            unlocked: false,
            crop_id: "gh_01".to_string(),
            progress_secs: 0.0,
        },
        GreenhouseZoneState {
            zone: GreenhouseZone::Alpine,
            unlocked: false,
            crop_id: "gh_29".to_string(),
            progress_secs: 0.0,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreenhouseZoneViewDto {
    pub zone_id: String,
    pub zone_name: String,
    pub unlocked: bool,
    pub unlock_cost: u64,
    pub unlock_rep: u64,
    pub crop_id: String,
    pub crop_name: String,
    pub progress_pct: u8,
    pub powered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreenhouseStockItemDto {
    pub id: String,
    pub category: String,
    pub name: String,
    pub quantity: u64,
    pub unit_silver_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreenhousePanelDto {
    pub zones: Vec<GreenhouseZoneViewDto>,
    pub crops: Vec<GreenhouseCropDef>,
    pub honey_products: Vec<HoneyProductDef>,
    pub fragrances: Vec<FragranceDef>,
    pub auras: Vec<ManorAuraDef>,
    pub active_auras: Vec<String>,
    pub max_active_auras: usize,
    pub distill_recipe_id: String,
    pub distill_progress_pct: u8,
    pub distill_loop: bool,
    pub cold_storage_tier: u8,
    pub cold_storage_name: String,
    pub cold_storage_mult_pct: u32,
    pub next_cold_storage_cost: Option<u64>,
    pub next_cold_storage_name: Option<String>,
    pub logistics: Vec<LogisticsDef>,
    pub unlocked_logistics: Vec<String>,
    pub logistics_speed_pct: u32,
    pub total_stock_count: u64,
    pub stock_items: Vec<GreenhouseStockItemDto>,
    pub coffee_bean_count: u64,
    pub master_florist_unlocked: bool,
    pub master_florist_enabled: bool,
    pub master_florist_cost: u64,
    pub total_greenhouse_harvests: u64,
    pub total_fragrances_distilled: u64,
    pub continuous_fuel_secs: u64,
}

pub fn default_greenhouse_crops() -> Vec<GreenhouseCropDef> {
    let mut list = Vec::with_capacity(38);
    let specs: &[(&str, &str, GreenhouseZone, f64, u64)] = &[
        // Spices (8) -> Mediterranean
        ("gh_01", "番红花", GreenhouseZone::Mediterranean, 2400.0, 950),
        ("gh_02", "马达加斯加香草荚", GreenhouseZone::Tropical, 2100.0, 820),
        ("gh_03", "黑胡椒", GreenhouseZone::Tropical, 1500.0, 480),
        ("gh_04", "锡兰肉桂", GreenhouseZone::Tropical, 1650.0, 520),
        ("gh_05", "绿豆蔻", GreenhouseZone::Mediterranean, 1800.0, 620),
        ("gh_06", "丁香花蕾", GreenhouseZone::Tropical, 1950.0, 710),
        ("gh_07", "肉豆蔻", GreenhouseZone::Tropical, 2200.0, 880),
        ("gh_08", "地中海迷迭香", GreenhouseZone::Mediterranean, 900.0, 320),
        // Tropical Fruits & Drinks (10) -> Tropical
        ("gh_coffee", "阿拉比卡咖啡豆", GreenhouseZone::Tropical, 1200.0, 420),
        ("gh_10", "厄瓜多尔可可豆", GreenhouseZone::Tropical, 1350.0, 460),
        ("gh_11", "金煌芒果", GreenhouseZone::Tropical, 1500.0, 510),
        ("gh_12", "红心火龙果", GreenhouseZone::Tropical, 1600.0, 560),
        ("gh_13", "哈斯牛油果", GreenhouseZone::Mediterranean, 1800.0, 680),
        ("gh_14", "波姬红无花果", GreenhouseZone::Mediterranean, 1400.0, 490),
        ("gh_15", "百香果", GreenhouseZone::Tropical, 1100.0, 380),
        ("gh_16", "金钻菠萝", GreenhouseZone::Tropical, 1700.0, 600),
        ("gh_17", "妃子笑荔枝", GreenhouseZone::Tropical, 2000.0, 790),
        ("gh_18", "猫山王榴莲", GreenhouseZone::Tropical, 2700.0, 1250),
        // Rare Flowers (10) -> Mediterranean / Alpine
        ("gh_19", "素冠荷鼎墨兰", GreenhouseZone::Alpine, 3600.0, 2100),
        ("gh_20", "蓝色妖姬玫瑰", GreenhouseZone::Mediterranean, 2800.0, 1350),
        ("gh_21", "黑郁金香", GreenhouseZone::Mediterranean, 2400.0, 1100),
        ("gh_22", "洛阳魏紫牡丹", GreenhouseZone::Mediterranean, 3000.0, 1500),
        ("gh_23", "大马士革玫瑰", GreenhouseZone::Mediterranean, 1800.0, 720),
        ("gh_24", "普罗旺斯薰衣草", GreenhouseZone::Mediterranean, 1200.0, 440),
        ("gh_25", "白茉莉", GreenhouseZone::Tropical, 1100.0, 390),
        ("gh_26", "夜来香", GreenhouseZone::Tropical, 1450.0, 520),
        ("gh_27", "大花君子兰", GreenhouseZone::Alpine, 2900.0, 1420),
        ("gh_28", "天山雪莲观赏种", GreenhouseZone::Alpine, 4800.0, 3400),
        // Rare Herbs (10) -> Alpine
        ("gh_29", "铁皮石斛", GreenhouseZone::Alpine, 3000.0, 1650),
        ("gh_30", "金线莲", GreenhouseZone::Alpine, 3300.0, 1850),
        ("gh_31", "培育冬虫夏草", GreenhouseZone::Alpine, 5400.0, 4500),
        ("gh_32", "长白山参", GreenhouseZone::Alpine, 4200.0, 2900),
        ("gh_33", "紫灵芝", GreenhouseZone::Alpine, 3600.0, 2200),
        ("gh_34", "藏红花蕊", GreenhouseZone::Alpine, 3900.0, 2500),
        ("gh_35", "九制何首乌", GreenhouseZone::Alpine, 2700.0, 1380),
        ("gh_36", "川贝母", GreenhouseZone::Alpine, 3100.0, 1720),
        ("gh_37", "乌天麻", GreenhouseZone::Alpine, 2800.0, 1480),
        ("gh_38", "野生灵芝培育种", GreenhouseZone::Alpine, 4500.0, 3200),
    ];
    for (id, name, zone, grow_secs, price) in specs {
        list.push(GreenhouseCropDef {
            id: (*id).to_string(),
            name: (*name).to_string(),
            zone: *zone,
            grow_secs: *grow_secs,
            base_silver_price: *price,
        });
    }
    list
}

pub fn default_honey_products() -> Vec<HoneyProductDef> {
    let names = [
        "百花蜜", "枣花蜜", "柑橘蜜", "野茶蜜", "槐花蜜", "椴树雪蜜", "薰衣草蜜",
        "番红花蜜", "松露蜜", "高山野花蜜", "天然蜂胶", "精炼蜂蜡", "黄金蜂花粉", "皇家蜂王浆",
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, n)| HoneyProductDef {
            id: format!("honey_{:02}", i + 1),
            name: (*n).to_string(),
            base_silver_price: 85 + (i as u64) * 55,
        })
        .collect()
}

pub fn default_fragrances() -> Vec<FragranceDef> {
    let names = [
        // 10 single oils
        "玫瑰精油", "薰衣草精油", "薄荷精油", "柑橘精油", "茶树精油",
        "迷迭香精油", "雪松精油", "檀香精油", "茉莉精油", "橙花精油",
        // 8 salon perfumes
        "《晨露田园》沙龙香", "《雨后松林》沙龙香", "《仲夏果园》沙龙香", "《琥珀酒窖》沙龙香",
        "《雪夜壁炉》沙龙香", "《丝路番红》沙龙香", "《墨兰幽谷》沙龙香", "《庄园之魂》沙龙香",
        // 8 soaps & incense
        "蜂蜜燕麦皂", "山羊奶冷制皂", "薄荷清凉皂", "玫瑰精油皂",
        "松木蜂蜡烛", "安神熏香盘", "驱动专注香膏", "驱虫草本香囊",
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, n)| FragranceDef {
            id: format!("frag_{:02}", i + 1),
            name: (*n).to_string(),
            distill_secs: 300.0 + (i as f64) * 24.0,
            base_silver_price: 220 + (i as u64) * 140,
            raw_craft_cost: 4.0 + (i as f64) * 0.5,
        })
        .collect()
}

pub fn default_manor_auras() -> Vec<ManorAuraDef> {
    vec![
        ManorAuraDef { id: "aura_01".into(), name: "蜂场 + 果园".into(), desc: "蜂场产蜜速度 +40%".into() },
        ManorAuraDef { id: "aura_02".into(), name: "花圃 + 牧场".into(), desc: "家畜异色突变率 +25%".into() },
        ManorAuraDef { id: "aura_03".into(), name: "酒窖 + 冰窖".into(), desc: "酒窖陈酿升阶提速 +20%".into() },
        ManorAuraDef { id: "aura_04".into(), name: "温室 + 香氛坊".into(), desc: "精油与香水蒸馏产出翻倍".into() },
        ManorAuraDef { id: "aura_05".into(), name: "灶台 + 酒窖".into(), desc: "料理 Buff 持续时长 +30%".into() },
        ManorAuraDef { id: "aura_06".into(), name: "石磨 + 牧场".into(), desc: "精饲料消耗效率 +25%".into() },
        ManorAuraDef { id: "aura_07".into(), name: "榨油 + 温室".into(), desc: "温室燃料消耗降低 30%".into() },
        ManorAuraDef { id: "aura_08".into(), name: "染坊 + 蜂场".into(), desc: "天然蜂蜡染色溢价 +20%".into() },
        ManorAuraDef { id: "aura_09".into(), name: "冰窖 + 乳品坊".into(), desc: "奶酪与奶油保鲜溢价 +25%".into() },
        ManorAuraDef { id: "aura_10".into(), name: "木工 + 宅院".into(), desc: "宅院家具舒适度联动 +15%".into() },
    ]
}

pub fn cold_storage_tiers() -> Vec<ColdStorageTierDef> {
    vec![
        ColdStorageTierDef { tier: 0, name: "普通木仓".into(), silver_cost: 0, price_mult: 1.0 },
        ColdStorageTierDef { tier: 1, name: "防潮青砖仓".into(), silver_cost: 2_500, price_mult: 1.25 },
        ColdStorageTierDef { tier: 2, name: "恒温冰窖".into(), silver_cost: 40_000, price_mult: 1.60 },
        ColdStorageTierDef { tier: 3, name: "真空珍品库".into(), silver_cost: 200_000, price_mult: 2.00 },
    ]
}

pub fn default_logistics_facilities() -> Vec<LogisticsDef> {
    let names = [
        "手推木轨", "高空滑轮索道", "风力谷物传送带", "水渠漂浮运槽",
        "役马定时专线", "自动分拣漏斗", "恒温鲜奶管道", "庄园中央物流调度枢纽",
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, n)| LogisticsDef {
            id: format!("log_{:02}", i + 1),
            name: (*n).to_string(),
            silver_cost: 800 * 2_u64.pow(i as u32),
            speed_bonus_pct: 6,
        })
        .collect()
}

pub fn cached_greenhouse_crops() -> &'static [GreenhouseCropDef] {
    static CACHE: OnceLock<Vec<GreenhouseCropDef>> = OnceLock::new();
    CACHE.get_or_init(default_greenhouse_crops)
}

pub fn cached_honey_products() -> &'static [HoneyProductDef] {
    static CACHE: OnceLock<Vec<HoneyProductDef>> = OnceLock::new();
    CACHE.get_or_init(default_honey_products)
}

pub fn cached_fragrances() -> &'static [FragranceDef] {
    static CACHE: OnceLock<Vec<FragranceDef>> = OnceLock::new();
    CACHE.get_or_init(default_fragrances)
}

pub fn advance_greenhouse(
    gh: &mut GreenhouseState,
    raw_craft_pool: &mut f64,
    silver_coins: &mut f64,
    greenhouse_workers: u32,
    focus_speed_mult: f64,
    dt_secs: f64,
) -> Vec<String> {
    if dt_secs <= 0.0 {
        return Vec::new();
    }
    gh.ensure_zones();
    let mut events = Vec::new();
    let crops = cached_greenhouse_crops();
    let honey_defs = cached_honey_products();
    let fragrances = cached_fragrances();

    let powered_cap = if gh.master_florist_enabled {
        gh.zones.len() + 1
    } else {
        greenhouse_workers as usize
    };

    // 1. Advance unlocked climate zones
    let has_aura_07 = gh.has_aura("aura_07");
    let logistics_mult = gh.logistics_speed_multiplier();
    let mut fuel_paid_any = false;
    let mut rem_workers = powered_cap;
    for z in &mut gh.zones {
        if !z.unlocked {
            continue;
        }
        if rem_workers == 0 {
            break;
        }
        rem_workers -= 1;

        let fuel_cost = 0.5 * (dt_secs / 60.0) * if has_aura_07 { 0.7 } else { 1.0 };
        if *silver_coins >= fuel_cost {
            *silver_coins -= fuel_cost;
            fuel_paid_any = true;
        }
        if let Some(crop) = crops.iter().find(|c| c.id == z.crop_id) {
            z.progress_secs += dt_secs * focus_speed_mult * logistics_mult;
            if z.progress_secs >= crop.grow_secs {
                let qty = (z.progress_secs / crop.grow_secs).floor() as u64;
                z.progress_secs %= crop.grow_secs;
                *gh.greenhouse_stock.entry(crop.id.clone()).or_insert(0) += qty;
                gh.total_greenhouse_harvests += qty;
            }
        }
    }
    if fuel_paid_any {
        gh.continuous_fuel_secs += dt_secs;
    }

    // 2. Apiary honey settlement every 600s
    let apiary_speed = if gh.has_aura("aura_01") { 1.4 } else { 1.0 };
    gh.apiary_accum_secs += dt_secs * apiary_speed;
    if gh.apiary_accum_secs >= APIARY_INTERVAL_SECS {
        let cycles = (gh.apiary_accum_secs / APIARY_INTERVAL_SECS).floor() as usize;
        gh.apiary_accum_secs %= APIARY_INTERVAL_SECS;
        for _ in 0..cycles {
            let h = &honey_defs[gh.apiary_cycle_index % honey_defs.len()];
            gh.apiary_cycle_index = (gh.apiary_cycle_index + 1) % honey_defs.len();
            *gh.apiary_stock.entry(h.id.clone()).or_insert(0) += 2;
        }
    }

    // 3. Fragrance distillation
    if powered_cap > 0 && (gh.distill_loop || gh.distill_progress_secs > 0.0) {
        if let Some(frag) = fragrances.iter().find(|f| f.id == gh.distill_recipe_id) {
            let need = frag.raw_craft_cost * (dt_secs / 60.0);
            let supply_mult = if *raw_craft_pool >= need {
                *raw_craft_pool -= need;
                1.0
            } else {
                0.85
            };
            gh.distill_progress_secs += dt_secs * focus_speed_mult * supply_mult;
            if gh.distill_progress_secs >= frag.distill_secs {
                let batches = (gh.distill_progress_secs / frag.distill_secs).floor() as u64;
                if gh.distill_loop {
                    gh.distill_progress_secs %= frag.distill_secs;
                } else {
                    gh.distill_progress_secs = 0.0;
                }
                let aura_mult = if gh.has_aura("aura_04") { 2 } else { 1 };
                let qty = batches * aura_mult;
                *gh.fragrance_stock.entry(frag.id.clone()).or_insert(0) += qty;
                gh.total_fragrances_distilled += qty;
                events.push(format!("香氛蒸馏完成【{}】×{qty}", frag.name));
            }
        }
    }

    events
}
