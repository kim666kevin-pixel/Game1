use std::collections::HashMap;
use std::sync::OnceLock;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

pub const MAX_BARNS: usize = 12;
pub const BARNS_PER_WORKER: usize = 4;
pub const ANIMAL_BREEDING_DURATION_SECS: f64 = 3600.0;
pub const MASTER_ANIU_UNLOCK_COST: u64 = 1_500;
pub const ANIMAL_BREEDING_SILVER_COST: u64 = 250;
pub const PUREBLOOD_REQUIRED_STREAK: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraitRarity {
    White,
    Blue,
    Purple,
    Gold,
}

impl TraitRarity {
    pub fn label(self) -> &'static str {
        match self {
            TraitRarity::White => "白",
            TraitRarity::Blue => "蓝",
            TraitRarity::Purple => "紫",
            TraitRarity::Gold => "金",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarnTierDef {
    pub tier: u8,
    pub name: String,
    pub build_secs: f64,
    pub silver_cost: u64,
    pub speed_mult: f64,
    pub manure_mult: f64,
    pub required_rep: u64,
    pub min_barns: usize,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivestockSpeciesDef {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub cycle_secs: f64,
    pub product_id: String,
    pub product_name: String,
    pub base_yield: u64,
    pub base_silver_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedDef {
    pub id: String,
    pub name: String,
    pub speed_bonus: f64,
    pub yield_bonus: f64,
    pub breed_bonus: f64,
    pub raw_feed_cost: f64,
    pub silver_fallback_cost: u64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PedigreeTraitDef {
    pub id: String,
    pub name: String,
    pub rarity: TraitRarity,
    pub category: String,
    pub bonus_desc: String,
    pub yield_bonus_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShinySubspeciesDef {
    pub id: String,
    pub species_id: String,
    pub name: String,
    pub bonus_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BarnSlotState {
    pub barn_id: u32,
    pub tier: u8,
    pub species_id: String,
    pub feed_id: String,
    pub progress_secs: f64,
    pub ready_count: u64,
}

impl Default for BarnSlotState {
    fn default() -> Self {
        Self {
            barn_id: 1,
            tier: 1,
            species_id: "free_range_chicken".to_string(),
            feed_id: "basic_grain_feed".to_string(),
            progress_secs: 0.0,
            ready_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBarnBuild {
    pub barn_id: u32,
    pub target_tier: u8,
    pub progress_secs: f64,
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveAnimalBreeding {
    pub species_id: String,
    pub progress_secs: f64,
    pub duration_secs: f64,
    pub catalyst_used: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LivestockState {
    pub barns: Vec<BarnSlotState>,
    pub active_build: Option<ActiveBarnBuild>,
    pub species_mastery: HashMap<String, u32>,
    pub discovered_traits: Vec<String>,
    pub discovered_shinies: Vec<String>,
    pub pureblood_streak: HashMap<String, u8>,
    pub pureblood_certified: Vec<String>,
    pub active_breeding: Option<ActiveAnimalBreeding>,
    pub master_aniu_unlocked: bool,
    pub master_aniu_enabled: bool,
    pub total_animal_harvests: u64,
    pub total_manure_produced: u64,
}

impl Default for LivestockState {
    fn default() -> Self {
        Self {
            barns: vec![BarnSlotState::default()],
            active_build: None,
            species_mastery: HashMap::new(),
            discovered_traits: Vec::new(),
            discovered_shinies: Vec::new(),
            pureblood_streak: HashMap::new(),
            pureblood_certified: Vec::new(),
            active_breeding: None,
            master_aniu_unlocked: false,
            master_aniu_enabled: false,
            total_animal_harvests: 0,
            total_manure_produced: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarnSlotViewDto {
    pub barn_id: u32,
    pub tier: u8,
    pub tier_name: String,
    pub species_id: String,
    pub species_name: String,
    pub feed_id: String,
    pub feed_name: String,
    pub product_name: String,
    pub progress_pct: u8,
    pub ready_count: u64,
    pub tended: bool,
    pub pureblood: bool,
    pub next_tier_cost: Option<u64>,
    pub next_tier_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2GoodStockDto {
    pub good_id: String,
    pub name: String,
    pub quantity: u64,
    pub unit_silver_price: u64,
    pub saturation_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivestockPanelDto {
    pub barns: Vec<BarnSlotViewDto>,
    pub max_barns: usize,
    pub can_build_new_barn: bool,
    pub new_barn_cost: u64,
    pub active_build_desc: Option<String>,
    pub active_build_pct: u8,
    pub tended_barns_count: usize,
    pub tend_capacity: usize,
    pub species_catalog: Vec<LivestockSpeciesDef>,
    pub feed_catalog: Vec<FeedDef>,
    pub species_mastery: HashMap<String, u32>,
    pub traits_discovered_count: usize,
    pub traits_total: usize,
    pub shinies_discovered_count: usize,
    pub shinies_total: usize,
    pub pureblood_certified: Vec<String>,
    pub active_breeding_species: Option<String>,
    pub active_breeding_pct: u8,
    pub master_aniu_unlocked: bool,
    pub master_aniu_enabled: bool,
    pub master_aniu_cost: u64,
    pub goods: Vec<Era2GoodStockDto>,
    pub total_animal_harvests: u64,
}

pub fn barn_tiers() -> Vec<BarnTierDef> {
    vec![
        BarnTierDef {
            tier: 1,
            name: "1 阶木栅栏".into(),
            build_secs: 120.0,
            silver_cost: 50,
            speed_mult: 1.0,
            manure_mult: 1.0,
            required_rep: 0,
            min_barns: 0,
            desc: "养禽类（6 种），单棚产速 100%".into(),
        },
        BarnTierDef {
            tier: 2,
            name: "2 阶防风砖棚".into(),
            build_secs: 900.0,
            silver_cost: 800,
            speed_mult: 1.25,
            manure_mult: 1.2,
            required_rep: 50,
            min_barns: 2,
            desc: "解锁中小畜（7 种），产速 +25%".into(),
        },
        BarnTierDef {
            tier: 3,
            name: "3 阶恒温牧舍".into(),
            build_secs: 3600.0,
            silver_cost: 12_000,
            speed_mult: 1.60,
            manure_mult: 1.5,
            required_rep: 300,
            min_barns: 3,
            desc: "解锁大牲畜（6 种），产速 +60%，免疫寒暑".into(),
        },
        BarnTierDef {
            tier: 4,
            name: "4 阶生态牧场".into(),
            build_secs: 14_400.0,
            silver_cost: 150_000,
            speed_mult: 2.20,
            manure_mult: 2.0,
            required_rep: 1_200,
            min_barns: 4,
            desc: "解锁珍禽异兽（5 种），产速 +120%，厩肥翻倍".into(),
        },
    ]
}

pub fn cached_barn_tiers() -> &'static [BarnTierDef] {
    static CACHE: OnceLock<Vec<BarnTierDef>> = OnceLock::new();
    CACHE.get_or_init(barn_tiers)
}

pub fn cached_livestock_species() -> &'static [LivestockSpeciesDef] {
    static CACHE: OnceLock<Vec<LivestockSpeciesDef>> = OnceLock::new();
    CACHE.get_or_init(default_livestock_species)
}

pub fn cached_feeds() -> &'static [FeedDef] {
    static CACHE: OnceLock<Vec<FeedDef>> = OnceLock::new();
    CACHE.get_or_init(default_feeds)
}

pub fn find_barn_tier(tier: u8) -> BarnTierDef {
    cached_barn_tiers()
        .iter()
        .find(|b| b.tier == tier)
        .cloned()
        .unwrap_or_else(|| cached_barn_tiers()[0].clone())
}

pub fn default_livestock_species() -> Vec<LivestockSpeciesDef> {
    let raw: &[(&str, &str, u8, f64, &str, &str, u64, u64)] = &[
        // Tier 1: Poultry (6)
        ("free_range_chicken", "散养土鸡", 1, 60.0, "egg", "土鸡蛋", 3, 12),
        ("stream_duck", "溪边白鸭", 1, 80.0, "duck_egg", "青壳鸭蛋", 3, 16),
        ("guard_goose", "看院大鹅", 1, 120.0, "goose_down", "白鹅绒", 2, 28),
        ("plump_turkey", "肥硕火鸡", 1, 150.0, "turkey_meat", "火鸡肉", 2, 34),
        ("high_yield_quail", "高产鹌鹑", 1, 45.0, "quail_egg", "鹌鹑蛋", 5, 9),
        ("homing_pigeon", "传书肉鸽", 1, 110.0, "pigeon_meat", "乳鸽肉", 2, 26),
        // Tier 2: Small & Medium (7)
        ("fine_wool_sheep", "细毛绵羊", 2, 300.0, "wool", "细羊毛", 3, 75),
        ("dairy_goat", "奶山羊", 2, 320.0, "goat_milk", "鲜山羊奶", 3, 82),
        ("angora_rabbit", "安哥拉绒兔", 2, 360.0, "rabbit_fur", "安哥拉兔绒", 2, 115),
        ("domestic_pig", "家养肉猪", 2, 420.0, "pork", "生态猪肉", 3, 105),
        ("black_boar", "黑毛山猪", 2, 540.0, "truffle_pork", "松露黑猪肉", 2, 180),
        ("water_mink", "水貂", 2, 600.0, "mink_pelt", "水貂绒皮", 1, 320),
        ("alpaca", "羊驼", 2, 660.0, "alpaca_wool", "羊驼绒", 2, 260),
        // Tier 3: Large Livestock (6)
        ("holstein_cow", "荷斯坦奶牛", 3, 1200.0, "fresh_milk", "巴氏原奶", 5, 240),
        ("jersey_cow", "泽西高脂奶牛", 3, 1500.0, "rich_milk", "高脂浓奶", 4, 340),
        ("draft_ox", "大力黄牛", 3, 1600.0, "beef", "雪花牛肉", 3, 460),
        ("paddy_buffalo", "水田水牛", 3, 1800.0, "buffalo_milk", "水牛奶", 4, 410),
        ("draft_horse", "挽力役马", 3, 2100.0, "horsehair", "马鬃工艺材", 2, 720),
        ("endurance_mule", "耐力驴骡", 3, 2400.0, "leather_hide", "厚实生皮", 3, 580),
        // Tier 4: Exotic (5)
        ("peacock", "蓝绿孔雀", 4, 2700.0, "peacock_feather", "孔雀华羽", 2, 1400),
        ("sika_deer", "梅花鹿", 4, 3000.0, "deer_antler", "珍稀鹿茸", 2, 1800),
        ("giant_ostrich", "巨型鸵鸟", 4, 3200.0, "ostrich_egg", "鸵鸟巨蛋", 2, 1650),
        ("white_swan", "白天鹅", 4, 3400.0, "swan_down", "天鹅绒羽", 2, 1950),
        ("tame_red_fox", "驯养赤狐", 4, 3600.0, "fox_fur", "赤狐珍绒", 1, 3200),
    ];
    raw.iter()
        .map(
            |(id, name, tier, cycle_secs, product_id, product_name, base_yield, price)| {
                LivestockSpeciesDef {
                    id: (*id).to_string(),
                    name: (*name).to_string(),
                    tier: *tier,
                    cycle_secs: *cycle_secs,
                    product_id: (*product_id).to_string(),
                    product_name: (*product_name).to_string(),
                    base_yield: *base_yield,
                    base_silver_price: *price,
                }
            },
        )
        .collect()
}

pub fn find_species(id: &str) -> Option<LivestockSpeciesDef> {
    cached_livestock_species().iter().find(|s| s.id == id).cloned()
}

pub fn default_feeds() -> Vec<FeedDef> {
    let raw: &[(&str, &str, f64, f64, f64, f64, u64, &str)] = &[
        ("basic_grain_feed", "基础粗粮料", 0.0, 0.0, 0.0, 1.0, 2, "低成本日常喂养"),
        ("soy_cake_feed", "高蛋白豆饼料", 0.10, 0.15, 0.0, 2.0, 6, "产率 +15%、产速 +10%"),
        ("egg_boost_feed", "催蛋虫粉料", 0.40, 0.10, 0.0, 3.0, 12, "禽类催蛋产速 +40%"),
        ("high_fat_milk_feed", "高脂催奶料", 0.15, 0.50, 0.0, 4.0, 18, "产奶与乳脂产出 +50%"),
        ("glossy_coat_feed", "亮毛油饼料", 0.15, 0.35, 0.05, 4.0, 16, "毛皮羽饰产出 +35%"),
        ("winter_warm_feed", "越冬暖身料", 0.25, 0.25, 0.0, 5.0, 22, "全天候恒温产速 +25%"),
        ("truffle_lure_feed", "松露诱食料", 0.20, 0.40, 0.10, 6.0, 30, "山猪与珍品产出 +40%"),
        ("breeding_boost_feed", "育种强化料", 0.10, 0.15, 0.30, 6.0, 35, "基因继承与突变率 +30%"),
        ("herbal_vital_feed", "草本健体料", 0.25, 0.30, 0.10, 5.0, 28, "提升熟练度积累效率"),
        ("aquatic_mineral_feed", "河鲜矿质料", 0.30, 0.35, 0.05, 7.0, 40, "鸭鹅水牛产率 +35%"),
        ("exotic_fruit_feed", "珍禽果蔬料", 0.35, 0.60, 0.15, 8.0, 65, "4 阶珍禽异兽专属精料"),
        ("royal_compound_feed", "庄园秘制全价料", 0.50, 0.80, 0.25, 10.0, 120, "全系产速 +50%、产率 +80%"),
    ];
    raw.iter()
        .map(
            |(id, name, speed, yld, breed, raw_cost, silver_cost, desc)| FeedDef {
                id: (*id).to_string(),
                name: (*name).to_string(),
                speed_bonus: *speed,
                yield_bonus: *yld,
                breed_bonus: *breed,
                raw_feed_cost: *raw_cost,
                silver_fallback_cost: *silver_cost,
                desc: (*desc).to_string(),
            },
        )
        .collect()
}

pub fn find_feed(id: &str) -> FeedDef {
    cached_feeds()
        .iter()
        .find(|f| f.id == id)
        .cloned()
        .unwrap_or_else(|| cached_feeds()[0].clone())
}

pub fn default_pedigree_traits() -> Vec<PedigreeTraitDef> {
    let mut list = Vec::with_capacity(48);
    let specs: &[(&str, TraitRarity, &str, &str, f64)] = &[
        // White (16)
        ("健壮体格", TraitRarity::White, "产出", "基础产出 +5%", 5.0),
        ("食量精简", TraitRarity::White, "产出", "饲料效率 +5%", 5.0),
        ("早熟雏羽", TraitRarity::White, "产出", "生长周期 -5%", 5.0),
        ("温顺乖巧", TraitRarity::White, "协同", "同棚产出 +4%", 4.0),
        ("晨鸣报晓", TraitRarity::White, "产出", "白天产率 +6%", 6.0),
        ("耐湿体质", TraitRarity::White, "反哺", "湿地适应 +5%", 5.0),
        ("勤奋觅食", TraitRarity::White, "产出", "副产物 +5%", 5.0),
        ("厚实绒毛", TraitRarity::White, "产出", "毛羽产出 +6%", 6.0),
        ("稳定产蛋", TraitRarity::White, "产出", "蛋类稳定 +5%", 5.0),
        ("强健蹄足", TraitRarity::White, "反哺", "耕作助力 +4%", 4.0),
        ("警觉嗅觉", TraitRarity::White, "反哺", "防盗警戒 +5%", 5.0),
        ("圆润体型", TraitRarity::White, "产出", "肉品产出 +6%", 6.0),
        ("光泽皮毛", TraitRarity::White, "经济", "售价 +5%", 5.0),
        ("易消化", TraitRarity::White, "产出", "饲料转化 +5%", 5.0),
        ("耐热皮质", TraitRarity::White, "反哺", "夏季稳定 +5%", 5.0),
        ("亲近雇工", TraitRarity::White, "协同", "照料效率 +5%", 5.0),
        // Blue (14)
        ("双黄蛋", TraitRarity::Blue, "产出", "蛋类产出 +12%", 12.0),
        ("高乳脂", TraitRarity::Blue, "产出", "奶类产出 +14%", 14.0),
        ("丝滑驼绒", TraitRarity::Blue, "产出", "毛绒产出 +14%", 14.0),
        ("极速蜕毛", TraitRarity::Blue, "产出", "周期缩短 +10%", 10.0),
        ("肥力之源", TraitRarity::Blue, "反哺", "厩肥产出 +25%", 10.0),
        ("温顺光环", TraitRarity::Blue, "协同", "同棚产出 +12%", 12.0),
        ("铁蹄耕作", TraitRarity::Blue, "反哺", "农田效率 +15%", 10.0),
        ("警觉护院", TraitRarity::Blue, "反哺", "免疫偷粮损耗", 8.0),
        ("多子多福", TraitRarity::Blue, "协同", "育种耗时 -15%", 10.0),
        ("清亮鸣啼", TraitRarity::Blue, "协同", "专注充能 +8%", 8.0),
        ("耐寒厚脂", TraitRarity::Blue, "反哺", "霜冻抗性 +20%", 10.0),
        ("丰腴肉质", TraitRarity::Blue, "产出", "肉类产出 +15%", 15.0),
        ("松露嗅觉", TraitRarity::Blue, "产出", "珍品概率 +12%", 12.0),
        ("稳健代谢", TraitRarity::Blue, "协同", "离线产出 +12%", 12.0),
        // Purple (12)
        ("金蛋基因", TraitRarity::Purple, "产出", "蛋类产出 +28%", 28.0),
        ("丰腴鹿茸", TraitRarity::Purple, "产出", "珍稀产出 +30%", 30.0),
        ("深耕水牛", TraitRarity::Purple, "反哺", "水田产率 +25%", 20.0),
        ("领头羊", TraitRarity::Purple, "协同", "全牧场暴击 +10%", 25.0),
        ("拍卖宠儿", TraitRarity::Purple, "经济", "拍卖估价 +50%", 25.0),
        ("百毒不侵", TraitRarity::Purple, "反哺", "全天候免疫减产", 20.0),
        ("繁育大师", TraitRarity::Purple, "协同", "育种耗时 -30%", 22.0),
        ("乳酪之母", TraitRarity::Purple, "产出", "乳品加工 +25%", 25.0),
        ("华羽天成", TraitRarity::Purple, "产出", "工艺原料 +28%", 28.0),
        ("夜行代谢", TraitRarity::Purple, "协同", "夜间离线 +25%", 25.0),
        ("灵犀通人", TraitRarity::Purple, "协同", "大师效率 +20%", 22.0),
        ("丰收瑞气", TraitRarity::Purple, "反哺", "全庄园产出 +18%", 18.0),
        // Gold (6)
        ("黄金血脉", TraitRarity::Gold, "传世", "全牧场基础产出 +50%", 50.0),
        ("天选瑞兽", TraitRarity::Gold, "传世", "全牧场暴击与掉宝翻倍", 45.0),
        ("时空代谢", TraitRarity::Gold, "传世", "离线产速 x2", 60.0),
        ("心流共鸣", TraitRarity::Gold, "传世", "键鼠专注收益翻倍", 50.0),
        ("百兽之王", TraitRarity::Gold, "传世", "全物种协同 +40%", 40.0),
        ("永驻青春", TraitRarity::Gold, "传世", "纯血认证产率再 +50%", 50.0),
    ];
    for (idx, (name, rarity, category, bonus_desc, pct)) in specs.iter().enumerate() {
        list.push(PedigreeTraitDef {
            id: format!("trait_{:02}", idx + 1),
            name: (*name).to_string(),
            rarity: *rarity,
            category: (*category).to_string(),
            bonus_desc: (*bonus_desc).to_string(),
            yield_bonus_pct: *pct,
        });
    }
    list
}

pub fn default_shiny_subspecies() -> Vec<ShinySubspeciesDef> {
    let species = default_livestock_species();
    let mut out = Vec::with_capacity(48);
    for sp in species {
        out.push(ShinySubspeciesDef {
            id: format!("shiny_{}_gold", sp.id),
            species_id: sp.id.clone(),
            name: format!("鎏金·{}", sp.name),
            bonus_pct: 25.0,
        });
        out.push(ShinySubspeciesDef {
            id: format!("shiny_{}_frost", sp.id),
            species_id: sp.id,
            name: format!("霜华·{}", sp.name),
            bonus_pct: 25.0,
        });
    }
    out
}

pub fn build_or_upgrade_barn(
    livestock: &mut LivestockState,
    silver_coins: &mut f64,
    reputation: u64,
    barn_id: Option<u32>,
    target_tier: u8,
) -> Result<String, String> {
    if livestock.active_build.is_some() {
        return Err("已有牧舍正在扩建中".to_string());
    }
    let tier_def = barn_tiers()
        .into_iter()
        .find(|t| t.tier == target_tier)
        .ok_or_else(|| "未知牧舍阶位".to_string())?;
    if reputation < tier_def.required_rep {
        return Err(format!("需要庄园口碑达到 {}", tier_def.required_rep));
    }
    if livestock.barns.len() < tier_def.min_barns {
        return Err(format!("需要至少拥有 {} 座牧舍", tier_def.min_barns));
    }
    if *silver_coins < tier_def.silver_cost as f64 {
        return Err(format!("需要 {} 银币", tier_def.silver_cost));
    }

    let resolved_id = match barn_id {
        Some(id) => {
            let Some(existing) = livestock.barns.iter().find(|b| b.barn_id == id) else {
                return Err("牧舍不存在".to_string());
            };
            if existing.tier >= target_tier {
                return Err("该牧舍已达到或超过目标阶位".to_string());
            }
            id
        }
        None => {
            if livestock.barns.len() >= MAX_BARNS {
                return Err("已达最大牧舍数量上限".to_string());
            }
            (livestock.barns.len() as u32) + 1
        }
    };

    *silver_coins -= tier_def.silver_cost as f64;
    livestock.active_build = Some(ActiveBarnBuild {
        barn_id: resolved_id,
        target_tier,
        progress_secs: 0.0,
        duration_secs: tier_def.build_secs,
    });
    Ok(format!("开始建造/升级 #{} {}", resolved_id, tier_def.name))
}

/// Advances barn construction, livestock production, and pedigree breeding.
pub fn advance_livestock(
    livestock: &mut LivestockState,
    goods: &mut HashMap<String, u64>,
    raw_feed_pool: &mut f64,
    silver_coins: &mut f64,
    pasture_workers: u32,
    breeding_workers: u32,
    focus_speed_mult: f64,
    dt_secs: f64,
) -> (u64, Vec<String>) {
    advance_livestock_with_bonus(
        livestock,
        goods,
        raw_feed_pool,
        silver_coins,
        pasture_workers,
        breeding_workers,
        focus_speed_mult,
        1.0,
        1.0,
        dt_secs,
    )
}

pub fn advance_livestock_with_bonus(
    livestock: &mut LivestockState,
    goods: &mut HashMap<String, u64>,
    raw_feed_pool: &mut f64,
    silver_coins: &mut f64,
    pasture_workers: u32,
    breeding_workers: u32,
    focus_speed_mult: f64,
    feed_cost_mult: f64,
    yield_bonus_mult: f64,
    dt_secs: f64,
) -> (u64, Vec<String>) {
    if dt_secs <= 0.0 {
        return (0, Vec::new());
    }

    let mut events = Vec::new();
    let worker_coop = if pasture_workers > 0 {
        1.0 + (pasture_workers.saturating_sub(1) as f64) * 0.25
    } else {
        1.0
    };

    // 1. Advance active barn construction (requires >=1 pasture worker or Master Aniu)
    if (pasture_workers > 0 || livestock.master_aniu_enabled) && livestock.active_build.is_some() {
        let mut completed: Option<ActiveBarnBuild> = None;
        if let Some(build) = &mut livestock.active_build {
            build.progress_secs += dt_secs * worker_coop * focus_speed_mult;
            if build.progress_secs >= build.duration_secs {
                completed = Some(build.clone());
            }
        }
        if let Some(done) = completed {
            livestock.active_build = None;
            if let Some(existing) = livestock.barns.iter_mut().find(|b| b.barn_id == done.barn_id) {
                existing.tier = done.target_tier;
            } else {
                livestock.barns.push(BarnSlotState {
                    barn_id: done.barn_id,
                    tier: done.target_tier,
                    species_id: "free_range_chicken".to_string(),
                    feed_id: "basic_grain_feed".to_string(),
                    progress_secs: 0.0,
                    ready_count: 0,
                });
            }
            events.push(format!("牧舍 #{} 扩建完成（{} 阶）", done.barn_id, done.target_tier));
        }
    }

    // 2. Advance barns (tending cap: 4 barns/worker or all barns when Master Aniu enabled)
    let tend_capacity = if livestock.master_aniu_enabled {
        usize::MAX
    } else {
        (pasture_workers as usize) * BARNS_PER_WORKER
    };
    let trait_bonus_mult = 1.0 + (livestock.discovered_traits.len() as f64) * 0.02;
    let shiny_bonus_mult = 1.0 + (livestock.discovered_shinies.len() as f64) * 0.03;

    let mut harvested_total = 0_u64;
    for (idx, barn) in livestock.barns.iter_mut().enumerate() {
        let tended = idx < tend_capacity;
        let Some(sp) = find_species(&barn.species_id) else {
            continue;
        };
        let tier_def = find_barn_tier(barn.tier);
        let feed_def = find_feed(&barn.feed_id);

        if !tended && barn.ready_count >= 1 {
            barn.progress_secs = 0.0;
            continue;
        }

        // Feed consumption (prefer Era 1 raw_feed_supply_pool, fallback to small silver)
        let feed_cost = feed_def.raw_feed_cost * (dt_secs / 60.0) * feed_cost_mult;
        let feed_active = if *raw_feed_pool >= feed_cost {
            *raw_feed_pool -= feed_cost;
            true
        } else {
            let silver_need = (feed_def.silver_fallback_cost as f64) * (dt_secs / 60.0) * feed_cost_mult;
            if *silver_coins >= silver_need {
                *silver_coins -= silver_need;
                true
            } else {
                false
            }
        };

        let feed_speed = if feed_active { 1.0 + feed_def.speed_bonus } else { 0.85 };
        let feed_yield = if feed_active { 1.0 + feed_def.yield_bonus } else { 1.0 };
        let pureblood_mult = if livestock.pureblood_certified.contains(&sp.id) {
            2.0
        } else {
            1.0
        };
        let mastery_lv = livestock.species_mastery.get(&sp.id).copied().unwrap_or(0);
        let mastery_mult = 1.0 + (mastery_lv as f64) * 0.02;

        let speed = tier_def.speed_mult * feed_speed * focus_speed_mult * worker_coop;
        barn.progress_secs += dt_secs * speed;

        if barn.progress_secs >= sp.cycle_secs {
            let cycles = (barn.progress_secs / sp.cycle_secs).floor() as u64;
            barn.progress_secs %= sp.cycle_secs;
            let per_cycle_yield = ((sp.base_yield as f64)
                * feed_yield
                * pureblood_mult
                * mastery_mult
                * trait_bonus_mult
                * shiny_bonus_mult
                * yield_bonus_mult)
                .round()
                .max(1.0) as u64;

            if tended {
                let qty = cycles.saturating_mul(per_cycle_yield);
                *goods.entry(sp.product_id.clone()).or_insert(0) += qty;
                let entry = livestock.species_mastery.entry(sp.id.clone()).or_insert(0);
                *entry = (*entry).saturating_add(cycles as u32);
                livestock.total_animal_harvests = livestock.total_animal_harvests.saturating_add(qty);
                livestock.total_manure_produced = livestock
                    .total_manure_produced
                    .saturating_add((cycles as f64 * tier_def.manure_mult) as u64);
                harvested_total = harvested_total.saturating_add(qty);
            } else {
                barn.ready_count = 1;
                barn.progress_secs = 0.0;
            }
        }
    }

    // 3. Advance active breeding
    if (breeding_workers > 0 || livestock.master_aniu_enabled) && livestock.active_breeding.is_some() {
        let mut finished = false;
        if let Some(breeding) = &mut livestock.active_breeding {
            let breed_coop = 1.0 + (breeding_workers.saturating_sub(1) as f64) * 0.25;
            breeding.progress_secs += dt_secs * breed_coop * focus_speed_mult;
            if breeding.progress_secs >= breeding.duration_secs {
                finished = true;
            }
        }
        if finished {
            events.push("《百兽血统谱》配种完成，可领取幼崽".to_string());
        }
    }

    (harvested_total, events)
}

pub fn claim_animal_breeding(
    livestock: &mut LivestockState,
    rng: &mut ChaCha8Rng,
) -> Result<String, String> {
    claim_animal_breeding_with_bonus(livestock, rng, 1.0)
}

pub fn claim_animal_breeding_with_bonus(
    livestock: &mut LivestockState,
    rng: &mut ChaCha8Rng,
    shiny_mult: f64,
) -> Result<String, String> {
    let Some(breeding) = livestock.active_breeding.clone() else {
        return Err("当前没有进行中的配种".to_string());
    };
    if breeding.progress_secs < breeding.duration_secs {
        return Err("幼崽尚未诞生".to_string());
    }
    livestock.active_breeding = None;

    let traits = default_pedigree_traits();
    let roll = (rng.next_u32() % 100) as u32;
    let purple_gold_threshold = if breeding.catalyst_used { 65 } else { 35 };
    let target_rarity = if roll < 12 && breeding.catalyst_used {
        TraitRarity::Gold
    } else if roll < purple_gold_threshold {
        TraitRarity::Purple
    } else if roll < 75 {
        TraitRarity::Blue
    } else {
        TraitRarity::White
    };

    let candidates: Vec<&PedigreeTraitDef> = traits
        .iter()
        .filter(|t| t.rarity == target_rarity)
        .collect();
    let chosen_trait = candidates[(rng.next_u32() as usize) % candidates.len()];
    if !livestock.discovered_traits.contains(&chosen_trait.id) {
        livestock.discovered_traits.push(chosen_trait.id.clone());
    }

    // Update pureblood streak
    if matches!(chosen_trait.rarity, TraitRarity::Purple | TraitRarity::Gold) {
        let streak = livestock
            .pureblood_streak
            .entry(breeding.species_id.clone())
            .or_insert(0);
        *streak = (*streak).saturating_add(1);
        if *streak >= PUREBLOOD_REQUIRED_STREAK
            && !livestock.pureblood_certified.contains(&breeding.species_id)
        {
            livestock.pureblood_certified.push(breeding.species_id.clone());
        }
    } else {
        livestock.pureblood_streak.insert(breeding.species_id.clone(), 0);
    }

    // Shiny variant roll (15% base, 30% with catalyst, boosted by aura/trial/style)
    let base_shiny = if breeding.catalyst_used { 30.0 } else { 15.0 };
    let shiny_chance = (base_shiny * shiny_mult).round().clamp(0.0, 95.0) as u32;
    let mut shiny_msg = String::new();
    if (rng.next_u32() % 100) < shiny_chance {
        let shinies: Vec<ShinySubspeciesDef> = default_shiny_subspecies()
            .into_iter()
            .filter(|s| s.species_id == breeding.species_id)
            .collect();
        if !shinies.is_empty() {
            let pick = &shinies[(rng.next_u32() as usize) % shinies.len()];
            if !livestock.discovered_shinies.contains(&pick.id) {
                livestock.discovered_shinies.push(pick.id.clone());
            }
            shiny_msg = format!("，并诞生闪光亚种【{}】", pick.name);
        }
    }

    Ok(format!(
        "育出幼崽并继承词条【{}（{}）】{}",
        chosen_trait.name,
        chosen_trait.rarity.label(),
        shiny_msg
    ))
}
