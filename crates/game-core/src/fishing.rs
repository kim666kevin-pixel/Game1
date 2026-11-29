use std::collections::HashSet;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const JOURNAL_TOTAL_FRAGMENTS: u32 = 24;
pub const BAIT_DURATION_SECS: f64 = 1800.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishingSpotDef {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub cast_secs: f64,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishDef {
    pub id: String,
    pub name: String,
    pub spot_id: String,
    pub weight: u32,
    pub value: f64,
    pub is_bottle: bool,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaitDef {
    pub id: String,
    pub name: String,
    pub cost: u64,
    pub speed_mult: f64,
    pub double_chance_pct: u32,
    pub bottle_bonus_pct: u32,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FishingState {
    pub active_spot_id: String,
    pub unlocked_spots: Vec<String>,
    pub cast_progress_secs: f64,
    pub bottle_count: u32,
    pub total_catches: u64,
    pub discovered_fish: Vec<String>,
    pub active_bait_id: Option<String>,
    pub bait_remaining_secs: f64,
    pub journal_fragments: u32,
    pub mystery_slates: u32,
}

impl Default for FishingState {
    fn default() -> Self {
        Self {
            active_spot_id: "creek".to_string(),
            unlocked_spots: vec!["creek".to_string()],
            cast_progress_secs: 0.0,
            bottle_count: 0,
            total_catches: 0,
            discovered_fish: Vec::new(),
            active_bait_id: None,
            bait_remaining_secs: 0.0,
            journal_fragments: 0,
            mystery_slates: 0,
        }
    }
}

impl FishingState {
    pub fn journal_chapters(&self) -> u32 {
        (self.journal_fragments.min(JOURNAL_TOTAL_FRAGMENTS)) / 4
    }

    pub fn journal_multiplier(&self) -> f64 {
        1.0 + 0.08 * (self.journal_chapters() as f64)
    }
}

#[derive(Debug, Clone)]
pub struct FishCatch {
    pub fish_id: String,
    pub fish_name: String,
    pub value: f64,
    pub is_bottle: bool,
    pub newly_discovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishingSpotViewDto {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub cast_secs: f64,
    pub unlocked: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaitViewDto {
    pub id: String,
    pub name: String,
    pub cost: u64,
    pub desc: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishingPanelDto {
    pub active_spot_id: String,
    pub cast_progress_pct: u8,
    pub bottle_count: u32,
    pub total_catches: u64,
    pub discovered_count: usize,
    pub total_fish_count: usize,
    pub active_bait_name: Option<String>,
    pub bait_remaining_secs: u32,
    pub journal_fragments: u32,
    pub journal_chapters: u32,
    pub journal_mult_pct: u32,
    pub spots: Vec<FishingSpotViewDto>,
    pub baits: Vec<BaitViewDto>,
}

pub fn default_spots() -> Vec<FishingSpotDef> {
    vec![
        FishingSpotDef { id: "creek".into(), name: "浅滩小溪".into(), unlock_cost: 0, cast_secs: 45.0, asset_key: "fishing/spot_creek".into() },
        FishingSpotDef { id: "reed_pond".into(), name: "芦苇浅塘".into(), unlock_cost: 12_000, cast_secs: 75.0, asset_key: "fishing/spot_reed_pond".into() },
        FishingSpotDef { id: "deep_pool".into(), name: "柳荫深潭".into(), unlock_cost: 250_000, cast_secs: 120.0, asset_key: "fishing/spot_deep_pool".into() },
        FishingSpotDef { id: "waterfall_pool".into(), name: "瀑布水潭".into(), unlock_cost: 600_000, cast_secs: 135.0, asset_key: "fishing/spot_waterfall".into() },
        FishingSpotDef { id: "storm_rapids".into(), name: "雨夜激流".into(), unlock_cost: 900_000, cast_secs: 110.0, asset_key: "fishing/spot_storm_rapids".into() },
        FishingSpotDef { id: "foggy_river".into(), name: "雾锁寒江".into(), unlock_cost: 1_500_000, cast_secs: 140.0, asset_key: "fishing/spot_foggy_river".into() },
        FishingSpotDef { id: "underground_river".into(), name: "地下暗河口".into(), unlock_cost: 2_500_000, cast_secs: 160.0, asset_key: "fishing/spot_underground".into() },
    ]
}

pub fn default_baits() -> Vec<BaitDef> {
    vec![
        BaitDef { id: "corn_mash".into(), name: "玉米碴窝料".into(), cost: 120, speed_mult: 1.20, double_chance_pct: 10, bottle_bonus_pct: 0, desc: "抛竿速度 +20%，10% 双倍上钩".into() },
        BaitDef { id: "soy_cake".into(), name: "碎豆饼饵".into(), cost: 260, speed_mult: 1.25, double_chance_pct: 15, bottle_bonus_pct: 5, desc: "抛竿速度 +25%，15% 双倍上钩".into() },
        BaitDef { id: "worm_powder".into(), name: "蚯蚓腥粉".into(), cost: 450, speed_mult: 1.35, double_chance_pct: 15, bottle_bonus_pct: 10, desc: "抛竿速度 +35%，漂流瓶权重 +10%".into() },
        BaitDef { id: "lees_bait".into(), name: "酒糟发酵饵".into(), cost: 800, speed_mult: 1.30, double_chance_pct: 25, bottle_bonus_pct: 10, desc: "抛竿 +30%，25% 双倍上钩".into() },
        BaitDef { id: "berry_mash".into(), name: "野果清香饵".into(), cost: 1_200, speed_mult: 1.40, double_chance_pct: 20, bottle_bonus_pct: 20, desc: "抛竿 +40%，漂流瓶权重 +20%".into() },
        BaitDef { id: "wheat_bran".into(), name: "麸皮香诱饵".into(), cost: 2_000, speed_mult: 1.45, double_chance_pct: 30, bottle_bonus_pct: 15, desc: "抛竿 +45%，30% 双倍上钩".into() },
        BaitDef { id: "shrimp_meat".into(), name: "鲜虾肉泥".into(), cost: 4_500, speed_mult: 1.55, double_chance_pct: 35, bottle_bonus_pct: 20, desc: "深潭鱼王偏爱，抛竿 +55%".into() },
        BaitDef { id: "matsutake_bait".into(), name: "菌香秘制窝料".into(), cost: 9_000, speed_mult: 1.65, double_chance_pct: 40, bottle_bonus_pct: 30, desc: "抛竿 +65%，40% 双倍上钩".into() },
        BaitDef { id: "ice_crystal_bait".into(), name: "冰晶寒潭饵".into(), cost: 18_000, speed_mult: 1.75, double_chance_pct: 45, bottle_bonus_pct: 35, desc: "寒江奇物偏爱，抛竿 +75%".into() },
        BaitDef { id: "abyss_bait".into(), name: "暗河荧光诱饵".into(), cost: 35_000, speed_mult: 1.90, double_chance_pct: 55, bottle_bonus_pct: 50, desc: "地下暗河专属，抛竿 +90%，55% 双倍".into() },
    ]
}

/// Complete 64 Era 1 fish, aquatic creatures, curios & drift bottles across 7 spots.
pub fn default_fish() -> Vec<FishDef> {
    vec![
        // 1. creek (9)
        FishDef { id: "crucian".into(), name: "鲫鱼".into(), spot_id: "creek".into(), weight: 30, value: 3.0, is_bottle: false, asset_key: "fishing/fish_crucian".into() },
        FishDef { id: "chub".into(), name: "溪哥".into(), spot_id: "creek".into(), weight: 26, value: 4.0, is_bottle: false, asset_key: "fishing/fish_chub".into() },
        FishDef { id: "river_shrimp".into(), name: "河虾".into(), spot_id: "creek".into(), weight: 16, value: 6.0, is_bottle: false, asset_key: "fishing/fish_shrimp".into() },
        FishDef { id: "river_mussel".into(), name: "河蚌".into(), spot_id: "creek".into(), weight: 10, value: 8.0, is_bottle: false, asset_key: "fishing/fish_mussel".into() },
        FishDef { id: "loach".into(), name: "花泥鳅".into(), spot_id: "creek".into(), weight: 8, value: 10.0, is_bottle: false, asset_key: "fishing/fish_loach".into() },
        FishDef { id: "creek_goby".into(), name: "溪吻虾虎".into(), spot_id: "creek".into(), weight: 7, value: 12.0, is_bottle: false, asset_key: "fishing/fish_goby".into() },
        FishDef { id: "creek_crab".into(), name: "小溪蟹".into(), spot_id: "creek".into(), weight: 6, value: 14.0, is_bottle: false, asset_key: "fishing/fish_creek_crab".into() },
        FishDef { id: "pebble_seal".into(), name: "鹅卵石印章".into(), spot_id: "creek".into(), weight: 3, value: 26.0, is_bottle: false, asset_key: "fishing/curio_pebble_seal".into() },
        FishDef { id: "creek_bottle".into(), name: "溪流漂流瓶".into(), spot_id: "creek".into(), weight: 3, value: 8.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        // 2. reed_pond (9)
        FishDef { id: "carp".into(), name: "鲤鱼".into(), spot_id: "reed_pond".into(), weight: 28, value: 15.0, is_bottle: false, asset_key: "fishing/fish_carp".into() },
        FishDef { id: "hairy_crab".into(), name: "大闸蟹".into(), spot_id: "reed_pond".into(), weight: 20, value: 25.0, is_bottle: false, asset_key: "fishing/fish_crab".into() },
        FishDef { id: "pond_snail".into(), name: "田螺".into(), spot_id: "reed_pond".into(), weight: 18, value: 18.0, is_bottle: false, asset_key: "fishing/fish_snail".into() },
        FishDef { id: "grass_carp".into(), name: "草鱼".into(), spot_id: "reed_pond".into(), weight: 14, value: 32.0, is_bottle: false, asset_key: "fishing/fish_grass_carp".into() },
        FishDef { id: "silver_carp".into(), name: "白鲢".into(), spot_id: "reed_pond".into(), weight: 10, value: 36.0, is_bottle: false, asset_key: "fishing/fish_silver_carp".into() },
        FishDef { id: "softshell_turtle".into(), name: "中华鳖".into(), spot_id: "reed_pond".into(), weight: 6, value: 48.0, is_bottle: false, asset_key: "fishing/fish_turtle".into() },
        FishDef { id: "lotus_root_jar".into(), name: "淤泥古陶罐".into(), spot_id: "reed_pond".into(), weight: 5, value: 65.0, is_bottle: false, asset_key: "fishing/curio_jar".into() },
        FishDef { id: "old_wood_box".into(), name: "水底旧木箱".into(), spot_id: "reed_pond".into(), weight: 6, value: 55.0, is_bottle: false, asset_key: "fishing/curio_wood_box".into() },
        FishDef { id: "pond_bottle".into(), name: "芦塘漂流瓶".into(), spot_id: "reed_pond".into(), weight: 5, value: 25.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        // 3. deep_pool (9)
        FishDef { id: "mandarin_fish".into(), name: "鳜鱼".into(), spot_id: "deep_pool".into(), weight: 26, value: 80.0, is_bottle: false, asset_key: "fishing/fish_mandarin".into() },
        FishDef { id: "snakehead".into(), name: "黑鱼".into(), spot_id: "deep_pool".into(), weight: 22, value: 110.0, is_bottle: false, asset_key: "fishing/fish_snakehead".into() },
        FishDef { id: "yellow_catfish".into(), name: "黄颡鱼".into(), spot_id: "deep_pool".into(), weight: 18, value: 95.0, is_bottle: false, asset_key: "fishing/fish_yellow_catfish".into() },
        FishDef { id: "pearl_mussel".into(), name: "珍珠蚌".into(), spot_id: "deep_pool".into(), weight: 14, value: 160.0, is_bottle: false, asset_key: "fishing/curio_pearl_mussel".into() },
        FishDef { id: "eel".into(), name: "青鳝".into(), spot_id: "deep_pool".into(), weight: 10, value: 140.0, is_bottle: false, asset_key: "fishing/fish_eel".into() },
        FishDef { id: "century_turtle".into(), name: "百年老龟".into(), spot_id: "deep_pool".into(), weight: 8, value: 240.0, is_bottle: false, asset_key: "fishing/curio_turtle".into() },
        FishDef { id: "jade_stone".into(), name: "天然玉髓石".into(), spot_id: "deep_pool".into(), weight: 6, value: 320.0, is_bottle: false, asset_key: "fishing/curio_jade".into() },
        FishDef { id: "bronze_mirror".into(), name: "古潭铜镜".into(), spot_id: "deep_pool".into(), weight: 4, value: 420.0, is_bottle: false, asset_key: "fishing/curio_mirror".into() },
        FishDef { id: "deep_bottle".into(), name: "深潭漂流瓶".into(), spot_id: "deep_pool".into(), weight: 6, value: 120.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        // 4. waterfall_pool (9)
        FishDef { id: "rainbow_trout".into(), name: "虹鳟".into(), spot_id: "waterfall_pool".into(), weight: 25, value: 220.0, is_bottle: false, asset_key: "fishing/fish_trout".into() },
        FishDef { id: "rock_grouper".into(), name: "石斑鱼".into(), spot_id: "waterfall_pool".into(), weight: 22, value: 260.0, is_bottle: false, asset_key: "fishing/fish_grouper".into() },
        FishDef { id: "rapid_silverfish".into(), name: "激流银鱼".into(), spot_id: "waterfall_pool".into(), weight: 18, value: 290.0, is_bottle: false, asset_key: "fishing/fish_silverfish".into() },
        FishDef { id: "mountain_crab".into(), name: "石涧巨蟹".into(), spot_id: "waterfall_pool".into(), weight: 14, value: 330.0, is_bottle: false, asset_key: "fishing/fish_mountain_crab".into() },
        FishDef { id: "waterfall_salmon".into(), name: "溯溪鲑".into(), spot_id: "waterfall_pool".into(), weight: 10, value: 380.0, is_bottle: false, asset_key: "fishing/fish_salmon".into() },
        FishDef { id: "chalcedony".into(), name: "水冲玛瑙".into(), spot_id: "waterfall_pool".into(), weight: 7, value: 480.0, is_bottle: false, asset_key: "fishing/curio_agate".into() },
        FishDef { id: "waterfall_jade".into(), name: "瀑布翠玉".into(), spot_id: "waterfall_pool".into(), weight: 5, value: 620.0, is_bottle: false, asset_key: "fishing/curio_waterfall_jade".into() },
        FishDef { id: "iron_anchor".into(), name: "古渡铁锚".into(), spot_id: "waterfall_pool".into(), weight: 4, value: 700.0, is_bottle: false, asset_key: "fishing/curio_anchor".into() },
        FishDef { id: "waterfall_bottle".into(), name: "水潭漂流瓶".into(), spot_id: "waterfall_pool".into(), weight: 6, value: 240.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        // 5. storm_rapids (9)
        FishDef { id: "thunder_catfish".into(), name: "雷公鲶".into(), spot_id: "storm_rapids".into(), weight: 24, value: 480.0, is_bottle: false, asset_key: "fishing/fish_thunder_catfish".into() },
        FishDef { id: "golden_koi".into(), name: "黄金鲤".into(), spot_id: "storm_rapids".into(), weight: 18, value: 620.0, is_bottle: false, asset_key: "fishing/fish_golden_koi".into() },
        FishDef { id: "storm_sturgeon".into(), name: "暴雨小鲟".into(), spot_id: "storm_rapids".into(), weight: 16, value: 550.0, is_bottle: false, asset_key: "fishing/fish_storm_sturgeon".into() },
        FishDef { id: "jade_perch".into(), name: "翠鳞鲈".into(), spot_id: "storm_rapids".into(), weight: 15, value: 510.0, is_bottle: false, asset_key: "fishing/fish_jade_perch".into() },
        FishDef { id: "thunder_clam".into(), name: "雷纹巨蚌".into(), spot_id: "storm_rapids".into(), weight: 10, value: 780.0, is_bottle: false, asset_key: "fishing/curio_thunder_clam".into() },
        FishDef { id: "lightning_carp".into(), name: "赤电锦鲤".into(), spot_id: "storm_rapids".into(), weight: 8, value: 920.0, is_bottle: false, asset_key: "fishing/fish_lightning_carp".into() },
        FishDef { id: "storm_chest".into(), name: "激流铁木箱".into(), spot_id: "storm_rapids".into(), weight: 6, value: 1100.0, is_bottle: false, asset_key: "fishing/curio_storm_chest".into() },
        FishDef { id: "river_dragon_scale".into(), name: "似鳞古玉片".into(), spot_id: "storm_rapids".into(), weight: 4, value: 1450.0, is_bottle: false, asset_key: "fishing/curio_scale".into() },
        FishDef { id: "storm_bottle".into(), name: "激流漂流瓶".into(), spot_id: "storm_rapids".into(), weight: 6, value: 420.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        // 6. foggy_river (9)
        FishDef { id: "ice_crystal_fish".into(), name: "冰晶鱼".into(), spot_id: "foggy_river".into(), weight: 24, value: 920.0, is_bottle: false, asset_key: "fishing/fish_ice_crystal".into() },
        FishDef { id: "white_jade_sturgeon".into(), name: "白玉鲟".into(), spot_id: "foggy_river".into(), weight: 18, value: 1200.0, is_bottle: false, asset_key: "fishing/fish_white_sturgeon".into() },
        FishDef { id: "phantom_loach".into(), name: "雾影幽鱼".into(), spot_id: "foggy_river".into(), weight: 18, value: 1050.0, is_bottle: false, asset_key: "fishing/fish_phantom".into() },
        FishDef { id: "frost_shrimp".into(), name: "寒江玉虾".into(), spot_id: "foggy_river".into(), weight: 14, value: 980.0, is_bottle: false, asset_key: "fishing/fish_frost_shrimp".into() },
        FishDef { id: "cold_river_eel".into(), name: "雪鳗".into(), spot_id: "foggy_river".into(), weight: 10, value: 1350.0, is_bottle: false, asset_key: "fishing/fish_snow_eel".into() },
        FishDef { id: "sunken_bell_shard".into(), name: "沉没古钟碎片".into(), spot_id: "foggy_river".into(), weight: 7, value: 1800.0, is_bottle: false, asset_key: "fishing/curio_bell_shard".into() },
        FishDef { id: "frozen_coral".into(), name: "寒玉珊瑚枝".into(), spot_id: "foggy_river".into(), weight: 5, value: 2100.0, is_bottle: false, asset_key: "fishing/curio_coral".into() },
        FishDef { id: "winter_pearl".into(), name: "凝霜夜明珠".into(), spot_id: "foggy_river".into(), weight: 4, value: 2600.0, is_bottle: false, asset_key: "fishing/curio_winter_pearl".into() },
        FishDef { id: "fog_bottle".into(), name: "寒江漂流瓶".into(), spot_id: "foggy_river".into(), weight: 6, value: 800.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },

        // 7. underground_river (10 -> total 64)
        FishDef { id: "blind_glowfish".into(), name: "盲眼发光鱼".into(), spot_id: "underground_river".into(), weight: 22, value: 1900.0, is_bottle: false, asset_key: "fishing/fish_blind_glow".into() },
        FishDef { id: "abyss_catfish".into(), name: "暗河银鲶".into(), spot_id: "underground_river".into(), weight: 18, value: 2200.0, is_bottle: false, asset_key: "fishing/fish_abyss_catfish".into() },
        FishDef { id: "cave_salamander".into(), name: "晶背鲵".into(), spot_id: "underground_river".into(), weight: 14, value: 2600.0, is_bottle: false, asset_key: "fishing/fish_salamander".into() },
        FishDef { id: "luminous_shrimp".into(), name: "荧光洞虾".into(), spot_id: "underground_river".into(), weight: 14, value: 2100.0, is_bottle: false, asset_key: "fishing/fish_luminous_shrimp".into() },
        FishDef { id: "ancient_amber".into(), name: "远古琥珀".into(), spot_id: "underground_river".into(), weight: 10, value: 3400.0, is_bottle: false, asset_key: "fishing/curio_ancient_amber".into() },
        FishDef { id: "mystery_slate".into(), name: "神秘石板残片".into(), spot_id: "underground_river".into(), weight: 8, value: 4200.0, is_bottle: false, asset_key: "fishing/curio_mystery_slate".into() },
        FishDef { id: "obsidian_fish".into(), name: "玄石骨鱼".into(), spot_id: "underground_river".into(), weight: 6, value: 3900.0, is_bottle: false, asset_key: "fishing/fish_obsidian".into() },
        FishDef { id: "subterranean_lotus".into(), name: "石乳玉莲".into(), spot_id: "underground_river".into(), weight: 4, value: 4800.0, is_bottle: false, asset_key: "fishing/curio_stone_lotus".into() },
        FishDef { id: "relic_compass".into(), name: "先民星盘残件".into(), spot_id: "underground_river".into(), weight: 3, value: 6000.0, is_bottle: false, asset_key: "fishing/curio_compass".into() },
        FishDef { id: "abyss_bottle".into(), name: "暗河漂流瓶".into(), spot_id: "underground_river".into(), weight: 6, value: 1600.0, is_bottle: true, asset_key: "fishing/curio_bottle".into() },
    ]
}

pub fn advance_fishing(
    state: &mut FishingState,
    spots: &[FishingSpotDef],
    fish: &[FishDef],
    baits: &[BaitDef],
    speed_mult: f64,
    spot_env_mult: f64,
    focus_pct: f64,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Vec<FishCatch> {
    let Some(spot) = spots.iter().find(|s| s.id == state.active_spot_id) else {
        return Vec::new();
    };
    let pool: Vec<&FishDef> = fish.iter().filter(|f| f.spot_id == spot.id).collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let active_bait = state
        .active_bait_id
        .as_ref()
        .and_then(|bid| baits.iter().find(|b| &b.id == bid));
    let (bait_speed, double_chance, bottle_bonus) = if state.bait_remaining_secs > 0.0 {
        active_bait
            .map(|b| (b.speed_mult, b.double_chance_pct, b.bottle_bonus_pct))
            .unwrap_or((1.0, 0, 0))
    } else {
        (1.0, 0, 0)
    };

    if state.bait_remaining_secs > 0.0 {
        state.bait_remaining_secs = (state.bait_remaining_secs - dt_secs).max(0.0);
        if state.bait_remaining_secs <= 0.0 {
            state.active_bait_id = None;
        }
    }

    let focus_bonus = 1.0 + 0.5 * (focus_pct / 100.0);
    let capped_speed = softcap(speed_mult * bait_speed * spot_env_mult, 3.2, 0.5);
    state.cast_progress_secs += dt_secs * capped_speed * focus_bonus;

    let mut catches = Vec::new();
    let total_weight: u32 = pool
        .iter()
        .map(|f| {
            if f.is_bottle {
                f.weight.saturating_add(bottle_bonus / 5)
            } else {
                f.weight
            }
        })
        .sum();
    let mut known: HashSet<String> = state.discovered_fish.iter().cloned().collect();

    while state.cast_progress_secs >= spot.cast_secs {
        state.cast_progress_secs -= spot.cast_secs;
        let copies = if double_chance > 0 && (rng.next_u32() % 100) < double_chance {
            2
        } else {
            1
        };

        for _ in 0..copies {
            state.total_catches += 1;

            let mut roll = (rng.next_u32() % total_weight.max(1)) + 1;
            let mut chosen = pool[0];
            for f in &pool {
                let w = if f.is_bottle {
                    f.weight.saturating_add(bottle_bonus / 5)
                } else {
                    f.weight
                };
                if roll <= w {
                    chosen = f;
                    break;
                }
                roll -= w;
            }

            if chosen.is_bottle {
                state.bottle_count = state.bottle_count.saturating_add(1);
            }
            if chosen.id == "mystery_slate" {
                state.mystery_slates = state.mystery_slates.saturating_add(1);
            }
            let newly_discovered = known.insert(chosen.id.clone());
            if newly_discovered {
                state.discovered_fish.push(chosen.id.clone());
            }
            catches.push(FishCatch {
                fish_id: chosen.id.clone(),
                fish_name: chosen.name.clone(),
                value: chosen.value,
                is_bottle: chosen.is_bottle,
                newly_discovered,
            });
        }
    }

    catches
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn era1_fishing_has_7_spots_64_fish_and_10_baits() {
        assert_eq!(default_spots().len(), 7);
        assert_eq!(default_fish().len(), 64);
        assert_eq!(default_baits().len(), 10);
    }

    #[test]
    fn auto_fishing_catches_and_discovers_fish() {
        let mut state = FishingState::default();
        let spots = default_spots();
        let fish = default_fish();
        let baits = default_baits();
        let mut rng = ChaCha8Rng::from_seed([3u8; 32]);

        let catches = advance_fishing(
            &mut state,
            &spots,
            &fish,
            &baits,
            1.0,
            1.0,
            50.0,
            120.0,
            &mut rng,
        );
        assert!(!catches.is_empty());
        assert_eq!(state.total_catches as usize, catches.len());
        assert!(!state.discovered_fish.is_empty());
    }
}
