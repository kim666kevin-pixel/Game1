use serde::{Deserialize, Serialize};

use crate::weather::WeatherViewDto;

pub const SOLAR_TERM_DURATION_SECS: f64 = 240.0;
pub const MAX_PLOTS: usize = 16;
const MAX_ROTATION_STREAK: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CropCategory {
    FastVeg,
    Grain,
    Root,
    Legume,
    VineFruit,
    FiberHerb,
    Perennial,
}

impl CropCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::FastVeg => "速生菜",
            Self::Grain => "主粮",
            Self::Root => "根茎",
            Self::Legume => "豆科固氮",
            Self::VineFruit => "藤蔓瓜果",
            Self::FiberHerb => "纤维药草",
            Self::Perennial => "多年生果树",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicroTerrain {
    SunnySlope,
    LowlandWetland,
    Chernozem,
    GravelBank,
}

impl Default for MicroTerrain {
    fn default() -> Self {
        Self::SunnySlope
    }
}

impl MicroTerrain {
    pub fn label(self) -> &'static str {
        match self {
            Self::SunnySlope => "向阳坡",
            Self::LowlandWetland => "低洼湿地",
            Self::Chernozem => "黑钙沃土",
            Self::GravelBank => "砾石滩",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::SunnySlope => "瓜果与纤维药草产速 +30%",
            Self::LowlandWetland => "主粮（水稻/小麦等）产速 +40%",
            Self::Chernozem => "轮作连击倍率额外 +0.5x",
            Self::GravelBank => "收获有概率额外掉落矿屑与奇石",
        }
    }

    pub fn from_plot_id(plot_id: u32) -> Self {
        match plot_id % 4 {
            1 => Self::SunnySlope,
            2 => Self::LowlandWetland,
            3 => Self::Chernozem,
            _ => Self::GravelBank,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntercropKind {
    None,
    RiceFish,
    UnderstoryMushroom,
    FireflyAura,
}

impl Default for IntercropKind {
    fn default() -> Self {
        Self::None
    }
}

impl IntercropKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "无套种",
            Self::RiceFish => "稻田养鱼",
            Self::UnderstoryMushroom => "林下菌菇",
            Self::FireflyAura => "萤火虫光环",
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "rice_fish" => Some(Self::RiceFish),
            "understory_mushroom" => Some(Self::UnderstoryMushroom),
            "firefly_aura" => Some(Self::FireflyAura),
            _ => None,
        }
    }
}

pub fn land_tier_label(tier: u8) -> &'static str {
    match tier {
        0 => "荒地",
        1 => "熟地",
        2 => "良田",
        3 => "沃土",
        _ => "贡田",
    }
}

pub fn land_tier_multiplier(tier: u8) -> f64 {
    match tier {
        0 => 1.0,
        1 => 1.20,
        2 => 1.45,
        3 => 1.75,
        _ => 2.15,
    }
}

pub fn land_tier_upgrade_cost(tier: u8) -> Option<u64> {
    match tier {
        0 => Some(300),
        1 => Some(1_500),
        2 => Some(8_000),
        3 => Some(40_000),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CropDef {
    pub id: String,
    pub name: String,
    pub category: CropCategory,
    pub grow_secs: f64,
    pub base_yield: f64,
    pub base_price: f64,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolarTermDef {
    pub index: usize,
    pub name: String,
    pub season: String,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlotState {
    pub plot_id: u32,
    pub crop_id: String,
    pub progress_secs: f64,
    pub ready_count: u32,
    pub fertility: f64,
    pub moisture: f64,
    pub ph: f64,
    pub microbe: f64,
    pub last_category: Option<CropCategory>,
    pub rotation_streak: u32,
    pub terrain: MicroTerrain,
    pub land_tier: u8,
    pub intercrop: IntercropKind,
}

impl Default for PlotState {
    fn default() -> Self {
        Self {
            plot_id: 1,
            crop_id: "wheat".to_string(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 85.0,
            moisture: 85.0,
            ph: 6.8,
            microbe: 75.0,
            last_category: Some(CropCategory::Grain),
            rotation_streak: 0,
            terrain: MicroTerrain::SunnySlope,
            land_tier: 0,
            intercrop: IntercropKind::None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CropCatalogItemDto {
    pub id: String,
    pub name: String,
    pub category: CropCategory,
    pub category_label: String,
    pub grow_secs: f64,
    pub base_yield: f64,
    pub base_price: f64,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotViewDto {
    pub plot_id: u32,
    pub crop_id: String,
    pub crop_name: String,
    pub category: CropCategory,
    pub progress_pct: u8,
    pub ready_count: u32,
    pub fertility_pct: u8,
    pub moisture_pct: u8,
    pub ph: f64,
    pub microbe_pct: u8,
    pub rotation_streak: u32,
    pub terrain: MicroTerrain,
    pub terrain_label: String,
    pub terrain_desc: String,
    pub land_tier: u8,
    pub land_tier_label: String,
    pub upgrade_cost: Option<u64>,
    pub intercrop: IntercropKind,
    pub intercrop_label: String,
    pub tended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ActiveReclaim {
    pub target_plot_id: u32,
    pub elapsed_secs: f64,
    pub duration_secs: f64,
}

impl Default for ActiveReclaim {
    fn default() -> Self {
        Self {
            target_plot_id: 4,
            elapsed_secs: 0.0,
            duration_secs: 300.0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReclaimQueueState {
    pub active: Option<ActiveReclaim>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReclaimViewDto {
    pub target_plot_id: u32,
    pub progress_pct: u8,
    pub remaining_secs: u32,
}

/// Returns `(coin_cost, duration_secs, min_hoe_tier)` for unlocking `target_plot_id` (4..=16).
pub fn reclaim_plot_spec(target_plot_id: u32) -> (u64, f64, u8) {
    match target_plot_id {
        1..=3 => (0, 10.0, 0),
        4 => (400, 300.0, 0),
        5 => (1_500, 900.0, 1),
        6 => (4_000, 1_800.0, 1),
        7 => (10_000, 3_600.0, 2),
        8 => (18_000, 4_800.0, 2),
        9 => (28_000, 6_000.0, 2),
        10 => (40_000, 7_200.0, 2),
        11 => (100_000, 10_800.0, 3),
        12 => (160_000, 14_400.0, 3),
        13 => (230_000, 18_000.0, 3),
        14 => (310_000, 21_600.0, 3),
        15 => (400_000, 25_200.0, 3),
        _ => (500_000, 28_800.0, 3),
    }
}

pub fn irrigation_tier_label(tier: u8) -> &'static str {
    match tier {
        0 => "手动提水",
        1 => "水井挑水",
        2 => "自流沟渠",
        _ => "木制水车",
    }
}

/// Returns `(coin_cost, min_plots_required, desc)` for upgrading irrigation from `current_tier`.
pub fn irrigation_upgrade_spec(current_tier: u8) -> Option<(u64, usize, &'static str)> {
    match current_tier {
        0 => Some((600, 3, "水井挑水：在岗农田效率 ×0.85，自动维持湿度 ≥65%")),
        1 => Some((3_500, 4, "自流沟渠：不占人口，恒定湿度 ≥75% 且干旱蒸发减半")),
        2 => Some((18_000, 6, "木制水车：不占人口，永久锁 95% 湿度且免疫普通干旱")),
        _ => None,
    }
}

pub fn apply_irrigation_tier_to_plot(plot: &mut PlotState, irrigation_tier: u8) {
    match irrigation_tier {
        1 => plot.moisture = plot.moisture.max(65.0),
        2 => plot.moisture = plot.moisture.max(75.0),
        3 => plot.moisture = plot.moisture.max(95.0),
        _ => {}
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FarmingPanelDto {
    pub solar_term: String,
    pub season: String,
    pub solar_effect: String,
    pub unlock_cost: u64,
    pub can_unlock_more: bool,
    pub max_plots: usize,
    pub irrigation_tier: u8,
    pub irrigation_label: String,
    pub next_irrigation_cost: Option<u64>,
    pub next_irrigation_desc: Option<String>,
    pub reclaim_active: Option<ReclaimViewDto>,
    pub reclaim_next_duration_secs: Option<u32>,
    pub reclaim_gate_desc: Option<String>,
    pub reclaim_gate_met: bool,
    pub weather: WeatherViewDto,
    pub plots: Vec<PlotViewDto>,
    pub catalog: Vec<CropCatalogItemDto>,
    pub tended_plots_count: usize,
    pub tend_capacity: usize,
    pub auto_harvest_secs_per_plot: f64,
}

/// Complete 42 Era 1 crops & perennial trees across 7 categories.
pub fn default_crops() -> Vec<CropDef> {
    vec![
        // 1. 速生菜 (6)
        CropDef { id: "radish".into(), name: "小萝卜".into(), category: CropCategory::FastVeg, grow_secs: 15.0, base_yield: 6.0, base_price: 2.0, asset_key: "farming/crop_radish".into() },
        CropDef { id: "bokchoy".into(), name: "青菜".into(), category: CropCategory::FastVeg, grow_secs: 25.0, base_yield: 9.0, base_price: 3.0, asset_key: "farming/crop_bokchoy".into() },
        CropDef { id: "spinach".into(), name: "菠菜".into(), category: CropCategory::FastVeg, grow_secs: 35.0, base_yield: 13.0, base_price: 4.0, asset_key: "farming/crop_spinach".into() },
        CropDef { id: "lettuce".into(), name: "生菜".into(), category: CropCategory::FastVeg, grow_secs: 42.0, base_yield: 15.0, base_price: 4.5, asset_key: "farming/crop_lettuce".into() },
        CropDef { id: "scallion".into(), name: "葱蒜".into(), category: CropCategory::FastVeg, grow_secs: 50.0, base_yield: 17.0, base_price: 5.0, asset_key: "farming/crop_scallion".into() },
        CropDef { id: "chive".into(), name: "韭菜".into(), category: CropCategory::FastVeg, grow_secs: 60.0, base_yield: 21.0, base_price: 5.5, asset_key: "farming/crop_chive".into() },

        // 2. 主粮 (6)
        CropDef { id: "wheat".into(), name: "小麦".into(), category: CropCategory::Grain, grow_secs: 30.0, base_yield: 12.0, base_price: 4.0, asset_key: "farming/crop_wheat".into() },
        CropDef { id: "early_rice".into(), name: "早稻".into(), category: CropCategory::Grain, grow_secs: 45.0, base_yield: 18.0, base_price: 5.0, asset_key: "farming/crop_early_rice".into() },
        CropDef { id: "late_rice".into(), name: "晚稻".into(), category: CropCategory::Grain, grow_secs: 55.0, base_yield: 22.0, base_price: 5.5, asset_key: "farming/crop_late_rice".into() },
        CropDef { id: "corn".into(), name: "玉米".into(), category: CropCategory::Grain, grow_secs: 60.0, base_yield: 26.0, base_price: 6.0, asset_key: "farming/crop_corn".into() },
        CropDef { id: "sorghum".into(), name: "高粱".into(), category: CropCategory::Grain, grow_secs: 70.0, base_yield: 29.0, base_price: 6.5, asset_key: "farming/crop_sorghum".into() },
        CropDef { id: "buckwheat".into(), name: "荞麦".into(), category: CropCategory::Grain, grow_secs: 80.0, base_yield: 34.0, base_price: 7.0, asset_key: "farming/crop_buckwheat".into() },

        // 3. 根茎 (6)
        CropDef { id: "potato".into(), name: "马铃薯".into(), category: CropCategory::Root, grow_secs: 50.0, base_yield: 20.0, base_price: 6.0, asset_key: "farming/crop_potato".into() },
        CropDef { id: "sweet_potato".into(), name: "红薯".into(), category: CropCategory::Root, grow_secs: 70.0, base_yield: 30.0, base_price: 7.0, asset_key: "farming/crop_sweet_potato".into() },
        CropDef { id: "yam".into(), name: "山药".into(), category: CropCategory::Root, grow_secs: 85.0, base_yield: 34.0, base_price: 8.5, asset_key: "farming/crop_yam".into() },
        CropDef { id: "taro".into(), name: "芋头".into(), category: CropCategory::Root, grow_secs: 75.0, base_yield: 30.0, base_price: 8.0, asset_key: "farming/crop_taro".into() },
        CropDef { id: "carrot".into(), name: "胡萝卜".into(), category: CropCategory::Root, grow_secs: 55.0, base_yield: 22.0, base_price: 6.5, asset_key: "farming/crop_carrot".into() },
        CropDef { id: "beet".into(), name: "甜菜".into(), category: CropCategory::Root, grow_secs: 65.0, base_yield: 25.0, base_price: 7.5, asset_key: "farming/crop_beet".into() },

        // 4. 豆科固氮 (5)
        CropDef { id: "soybean".into(), name: "黄豆".into(), category: CropCategory::Legume, grow_secs: 45.0, base_yield: 14.0, base_price: 5.0, asset_key: "farming/crop_soybean".into() },
        CropDef { id: "mungbean".into(), name: "绿豆".into(), category: CropCategory::Legume, grow_secs: 55.0, base_yield: 18.0, base_price: 6.0, asset_key: "farming/crop_mungbean".into() },
        CropDef { id: "redbean".into(), name: "红豆".into(), category: CropCategory::Legume, grow_secs: 60.0, base_yield: 20.0, base_price: 6.5, asset_key: "farming/crop_redbean".into() },
        CropDef { id: "peanut".into(), name: "花生".into(), category: CropCategory::Legume, grow_secs: 70.0, base_yield: 24.0, base_price: 7.5, asset_key: "farming/crop_peanut".into() },
        CropDef { id: "broadbean".into(), name: "蚕豆".into(), category: CropCategory::Legume, grow_secs: 65.0, base_yield: 22.0, base_price: 7.0, asset_key: "farming/crop_broadbean".into() },

        // 5. 藤蔓与瓜果 (6)
        CropDef { id: "pumpkin".into(), name: "南瓜".into(), category: CropCategory::VineFruit, grow_secs: 90.0, base_yield: 36.0, base_price: 9.0, asset_key: "farming/crop_pumpkin".into() },
        CropDef { id: "watermelon".into(), name: "西瓜".into(), category: CropCategory::VineFruit, grow_secs: 110.0, base_yield: 42.0, base_price: 11.0, asset_key: "farming/crop_watermelon".into() },
        CropDef { id: "winter_melon".into(), name: "冬瓜".into(), category: CropCategory::VineFruit, grow_secs: 100.0, base_yield: 40.0, base_price: 9.5, asset_key: "farming/crop_winter_melon".into() },
        CropDef { id: "cucumber".into(), name: "黄瓜".into(), category: CropCategory::VineFruit, grow_secs: 55.0, base_yield: 22.0, base_price: 7.0, asset_key: "farming/crop_cucumber".into() },
        CropDef { id: "tomato".into(), name: "番茄".into(), category: CropCategory::VineFruit, grow_secs: 65.0, base_yield: 26.0, base_price: 8.0, asset_key: "farming/crop_tomato".into() },
        CropDef { id: "strawberry".into(), name: "草莓".into(), category: CropCategory::VineFruit, grow_secs: 80.0, base_yield: 28.0, base_price: 12.0, asset_key: "farming/crop_strawberry".into() },

        // 6. 纤维与经济药草 (5)
        CropDef { id: "cotton".into(), name: "棉花".into(), category: CropCategory::FiberHerb, grow_secs: 95.0, base_yield: 32.0, base_price: 10.0, asset_key: "farming/crop_cotton".into() },
        CropDef { id: "flax".into(), name: "亚麻".into(), category: CropCategory::FiberHerb, grow_secs: 85.0, base_yield: 28.0, base_price: 9.5, asset_key: "farming/crop_flax".into() },
        CropDef { id: "sunflower".into(), name: "向日葵".into(), category: CropCategory::FiberHerb, grow_secs: 105.0, base_yield: 35.0, base_price: 11.5, asset_key: "farming/crop_sunflower".into() },
        CropDef { id: "mint".into(), name: "薄荷".into(), category: CropCategory::FiberHerb, grow_secs: 50.0, base_yield: 18.0, base_price: 8.5, asset_key: "farming/crop_mint".into() },
        CropDef { id: "wild_chrysanthemum".into(), name: "野菊".into(), category: CropCategory::FiberHerb, grow_secs: 75.0, base_yield: 25.0, base_price: 10.5, asset_key: "farming/crop_chrysanthemum".into() },

        // 7. 多年生果树与经济林 (8)
        CropDef { id: "apple_tree".into(), name: "苹果树".into(), category: CropCategory::Perennial, grow_secs: 1800.0, base_yield: 420.0, base_price: 12.0, asset_key: "farming/tree_apple".into() },
        CropDef { id: "pear_tree".into(), name: "梨树".into(), category: CropCategory::Perennial, grow_secs: 2000.0, base_yield: 470.0, base_price: 12.5, asset_key: "farming/tree_pear".into() },
        CropDef { id: "peach_tree".into(), name: "桃树".into(), category: CropCategory::Perennial, grow_secs: 2100.0, base_yield: 500.0, base_price: 13.0, asset_key: "farming/tree_peach".into() },
        CropDef { id: "citrus_tree".into(), name: "柑橘树".into(), category: CropCategory::Perennial, grow_secs: 2200.0, base_yield: 540.0, base_price: 13.5, asset_key: "farming/tree_citrus".into() },
        CropDef { id: "jujube_tree".into(), name: "枣树".into(), category: CropCategory::Perennial, grow_secs: 2300.0, base_yield: 580.0, base_price: 14.0, asset_key: "farming/tree_jujube".into() },
        CropDef { id: "mulberry_tree".into(), name: "桑树".into(), category: CropCategory::Perennial, grow_secs: 2350.0, base_yield: 610.0, base_price: 14.5, asset_key: "farming/tree_mulberry".into() },
        CropDef { id: "tea_tree".into(), name: "茶树".into(), category: CropCategory::Perennial, grow_secs: 2400.0, base_yield: 650.0, base_price: 15.0, asset_key: "farming/tree_tea".into() },
        CropDef { id: "walnut_tree".into(), name: "核桃树".into(), category: CropCategory::Perennial, grow_secs: 2600.0, base_yield: 720.0, base_price: 16.0, asset_key: "farming/tree_walnut".into() },
    ]
}

pub fn default_solar_terms() -> Vec<SolarTermDef> {
    let items = [
        ("立春", "春", "发芽加速 +15%"),
        ("雨水", "春", "湿度自然回升"),
        ("惊蛰", "春", "全作物产速 +10%，昆虫活跃"),
        ("春分", "春", "均衡生长 +10%"),
        ("清明", "春", "多年生茶果 +30%"),
        ("谷雨", "春", "全地块自动补湿"),
        ("立夏", "夏", "瓜菜生长 +15%"),
        ("小满", "夏", "谷物产速 +20%"),
        ("芒种", "夏", "收割收益 +15%"),
        ("夏至", "夏", "日照充足 +15%"),
        ("小暑", "夏", "水分蒸发略增"),
        ("大暑", "夏", "果树糖分 +25%"),
        ("立秋", "秋", "谷物成熟 +15%"),
        ("处暑", "秋", "轮作效率 +15%"),
        ("白露", "秋", "纤维药草品质 +25%"),
        ("秋分", "秋", "全作物均衡 +10%"),
        ("寒露", "秋", "根茎类蓄糖 +20%"),
        ("霜降", "秋", "根茎售价 x2.0"),
        ("立冬", "冬", "常规菜略缓"),
        ("小雪", "冬", "根茎耐寒 +15%"),
        ("大雪", "冬", "蓄水保墒"),
        ("冬至", "冬", "离线沙漏蓄能 +10%"),
        ("小寒", "冬", "果树休眠蓄力"),
        ("大寒", "冬", "迎春蓄势 +10%"),
    ];
    items
        .into_iter()
        .enumerate()
        .map(|(index, (name, season, effect_desc))| SolarTermDef {
            index,
            name: name.to_string(),
            season: season.to_string(),
            effect_desc: effect_desc.to_string(),
        })
        .collect()
}

pub fn starter_plots() -> Vec<PlotState> {
    vec![
        PlotState {
            plot_id: 1,
            crop_id: "radish".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 90.0,
            moisture: 85.0,
            ph: 6.8,
            microbe: 80.0,
            last_category: Some(CropCategory::FastVeg),
            rotation_streak: 0,
            terrain: MicroTerrain::SunnySlope,
            land_tier: 0,
            intercrop: IntercropKind::None,
        },
        PlotState {
            plot_id: 2,
            crop_id: "wheat".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 85.0,
            moisture: 80.0,
            ph: 6.7,
            microbe: 75.0,
            last_category: Some(CropCategory::Grain),
            rotation_streak: 0,
            terrain: MicroTerrain::LowlandWetland,
            land_tier: 0,
            intercrop: IntercropKind::None,
        },
        PlotState {
            plot_id: 3,
            crop_id: "soybean".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 80.0,
            moisture: 85.0,
            ph: 6.9,
            microbe: 78.0,
            last_category: Some(CropCategory::Legume),
            rotation_streak: 0,
            terrain: MicroTerrain::Chernozem,
            land_tier: 0,
            intercrop: IntercropKind::None,
        },
    ]
}

pub fn current_solar_term(world_time_secs: f64, terms: &[SolarTermDef]) -> &SolarTermDef {
    let idx = ((world_time_secs.max(0.0) / SOLAR_TERM_DURATION_SECS).floor() as usize) % terms.len();
    &terms[idx]
}

pub fn find_crop<'a>(crops: &'a [CropDef], crop_id: &str) -> Option<&'a CropDef> {
    crops.iter().find(|c| c.id == crop_id)
}

pub fn switch_plot_crop(plot: &mut PlotState, new_crop: &CropDef) {
    if plot.crop_id == new_crop.id {
        return;
    }
    if let Some(prev) = plot.last_category {
        if prev != new_crop.category {
            plot.rotation_streak = (plot.rotation_streak + 1).min(MAX_ROTATION_STREAK);
        } else if new_crop.category != CropCategory::Perennial {
            plot.rotation_streak = 0;
        }
    }
    plot.last_category = Some(new_crop.category);
    plot.crop_id = new_crop.id.clone();
    plot.progress_secs = 0.0;
}

pub fn apply_green_manure(plot: &mut PlotState) {
    plot.microbe = (plot.microbe + 30.0).min(100.0);
    plot.fertility = (plot.fertility + 20.0).min(100.0);
    plot.ph = plot.ph + (6.8 - plot.ph) * 0.5;
}

pub fn advance_plot(
    plot: &mut PlotState,
    crop: &CropDef,
    term: &SolarTermDef,
    speed_mult: f64,
    weather_speed_mult: f64,
    weather_moisture_delta: f64,
    weather_fertility_delta: f64,
    dt_secs: f64,
    tended: bool,
) {
    if term.name == "谷雨" || term.name == "雨水" {
        plot.moisture = (plot.moisture + 0.3 * dt_secs).min(100.0);
    } else {
        let evap = if term.name == "小暑" || term.name == "大暑" {
            0.08
        } else {
            0.04
        };
        plot.moisture = (plot.moisture - evap * dt_secs).max(15.0);
    }

    if weather_moisture_delta != 0.0 {
        plot.moisture = (plot.moisture + weather_moisture_delta * dt_secs).clamp(10.0, 100.0);
    }
    if weather_fertility_delta != 0.0 {
        plot.fertility = (plot.fertility + weather_fertility_delta * dt_secs).clamp(15.0, 100.0);
    }

    let term_mult = match (term.name.as_str(), crop.category) {
        ("立春", _) => 1.15,
        ("惊蛰", _) => 1.10,
        ("清明", CropCategory::Perennial) => 1.30,
        ("小满", CropCategory::Grain) => 1.20,
        ("白露", CropCategory::FiberHerb) => 1.25,
        ("霜降", CropCategory::Root) => 1.50,
        _ => 1.0,
    };

    let terrain_mult = match (plot.terrain, crop.category) {
        (MicroTerrain::SunnySlope, CropCategory::VineFruit | CropCategory::FiberHerb) => 1.30,
        (MicroTerrain::LowlandWetland, CropCategory::Grain) => 1.40,
        _ => 1.0,
    };

    let fertility_mult = 0.5 + 0.5 * (plot.fertility / 100.0);
    let moisture_mult = if plot.moisture < 30.0 {
        0.50
    } else if plot.moisture < 70.0 {
        1.0
    } else {
        1.25
    };
    let ph_deviation = (plot.ph - 6.8).abs();
    let ph_mult = if ph_deviation <= 0.7 {
        1.0
    } else {
        (1.0 - (ph_deviation - 0.7) * 0.15).max(0.65)
    };
    let microbe_mult = 0.75 + 0.25 * (plot.microbe / 100.0);

    let chernozem_bonus = if plot.terrain == MicroTerrain::Chernozem && plot.rotation_streak > 0 {
        0.5
    } else {
        0.0
    };
    let rotation_mult =
        1.0 + 0.15 * (plot.rotation_streak.min(MAX_ROTATION_STREAK) as f64) + chernozem_bonus;

    let tier_mult = land_tier_multiplier(plot.land_tier);
    let firefly_mult = if plot.intercrop == IntercropKind::FireflyAura {
        1.25
    } else {
        1.0
    };

    if !tended && plot.ready_count >= 1 {
        plot.progress_secs = 0.0;
        return;
    }

    let effective_dt = dt_secs
        * speed_mult
        * weather_speed_mult
        * term_mult
        * terrain_mult
        * fertility_mult
        * moisture_mult
        * ph_mult
        * microbe_mult
        * rotation_mult
        * tier_mult
        * firefly_mult;
    plot.progress_secs += effective_dt;

    while plot.progress_secs >= crop.grow_secs {
        plot.progress_secs -= crop.grow_secs;
        plot.ready_count = plot.ready_count.saturating_add(1);
        if crop.category == CropCategory::Legume {
            plot.fertility = (plot.fertility + 22.0).min(100.0);
            plot.microbe = (plot.microbe + 5.0).min(100.0);
            plot.ph = plot.ph + (6.8 - plot.ph) * 0.25;
        } else {
            plot.fertility = (plot.fertility - 6.0).max(20.0);
            plot.microbe = (plot.microbe - 2.0).max(15.0);
            plot.ph = (plot.ph - 0.04).max(4.8);
        }
        if !tended {
            plot.ready_count = 1;
            plot.progress_secs = 0.0;
            break;
        }
    }
}

pub fn next_plot_unlock_cost(current_plot_count: usize) -> u64 {
    let target_id = (current_plot_count + 1) as u32;
    reclaim_plot_spec(target_id).0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_catalog_has_42_entries_across_7_categories() {
        let crops = default_crops();
        assert_eq!(crops.len(), 42);
    }

    #[test]
    fn solar_term_rotates_every_240_secs() {
        let terms = default_solar_terms();
        assert_eq!(current_solar_term(0.0, &terms).name, "立春");
        assert_eq!(current_solar_term(240.0, &terms).name, "雨水");
        assert_eq!(current_solar_term(24.0 * 240.0, &terms).name, "立春");
    }

    #[test]
    fn legume_restores_fertility_and_rotation_increases_streak() {
        let crops = default_crops();
        let terms = default_solar_terms();
        let wheat = find_crop(&crops, "wheat").unwrap();
        let soybean = find_crop(&crops, "soybean").unwrap();

        let mut plot = starter_plots()[0].clone();
        plot.fertility = 40.0;
        switch_plot_crop(&mut plot, wheat);
        assert_eq!(plot.rotation_streak, 1);

        switch_plot_crop(&mut plot, soybean);
        assert_eq!(plot.rotation_streak, 2);

        advance_plot(&mut plot, soybean, &terms[0], 1.0, 1.0, 0.0, 0.0, 60.0, true);
        assert!(plot.ready_count >= 1);
        assert!(plot.fertility > 50.0);
    }

    #[test]
    fn green_manure_restores_soil_ph_and_microbe() {
        let mut plot = starter_plots()[0].clone();
        plot.ph = 5.2;
        plot.microbe = 30.0;
        plot.fertility = 40.0;
        apply_green_manure(&mut plot);
        assert!(plot.microbe >= 60.0);
        assert!(plot.fertility >= 60.0);
        assert!(plot.ph > 5.8);
    }

    #[test]
    fn plot_grows_and_harvests_yield() {
        let crops = default_crops();
        let terms = default_solar_terms();
        let radish = find_crop(&crops, "radish").unwrap();
        let mut plot = starter_plots()[0].clone();
        advance_plot(&mut plot, radish, &terms[0], 1.0, 1.0, 0.0, 0.0, 30.0, true);
        assert!(plot.ready_count >= 1);

        // Untended plot caps at ready_count == 1 waiting for manual harvest.
        let mut untended = starter_plots()[0].clone();
        advance_plot(&mut untended, radish, &terms[0], 1.0, 1.0, 0.0, 0.0, 120.0, false);
        assert_eq!(untended.ready_count, 1);
        assert_eq!(untended.progress_secs, 0.0);
    }

    #[test]
    fn reclaim_specs_and_irrigation_tiers_cover_16_plots() {
        assert_eq!(MAX_PLOTS, 16);
        let (c4, d4, t4) = reclaim_plot_spec(4);
        assert_eq!((c4, d4, t4), (400, 300.0, 0));
        let (c16, d16, t16) = reclaim_plot_spec(16);
        assert_eq!((c16, d16, t16), (500_000, 28_800.0, 3));

        let mut p = starter_plots()[0].clone();
        p.moisture = 20.0;
        apply_irrigation_tier_to_plot(&mut p, 3);
        assert!(p.moisture >= 95.0);
    }
}
