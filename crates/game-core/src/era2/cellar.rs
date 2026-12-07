use std::sync::OnceLock;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

pub const MAX_CELLAR_SLOTS: usize = 36;
pub const CELLAR_SLOTS_PER_WORKER: usize = 6;
pub const MASTER_BREWER_UNLOCK_COST: u64 = 3_000;
pub const CELLAR_WARP_SECS: f64 = 10_800.0; // +3 hours

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellarCategory {
    FruitWine,
    GrainSpirit,
    HoneyLiqueur,
    AgedCheese,
    Condiment,
}

impl CellarCategory {
    pub fn label(self) -> &'static str {
        match self {
            CellarCategory::FruitWine => "果酒",
            CellarCategory::GrainSpirit => "谷物烈酒",
            CellarCategory::HoneyLiqueur => "花蜜露酒",
            CellarCategory::AgedCheese => "窖藏奶酪",
            CellarCategory::Condiment => "古法调味",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellarRecipeDef {
    pub id: String,
    pub name: String,
    pub category: CellarCategory,
    pub base_silver_value: u64,
    pub raw_craft_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarrelTypeDef {
    pub id: String,
    pub name: String,
    pub silver_cost: u64,
    pub value_mult: f64,
    pub speed_mult: f64,
    pub affix_mult: f64,
    pub condiment_bonus: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CellarSlotState {
    pub slot_id: u32,
    pub recipe_id: Option<String>,
    pub barrel_id: String,
    pub elapsed_secs: f64,
    pub target_tier: u8,
}

impl Default for CellarSlotState {
    fn default() -> Self {
        Self {
            slot_id: 1,
            recipe_id: None,
            barrel_id: "oak".to_string(),
            elapsed_secs: 0.0,
            target_tier: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CellarState {
    pub slot_capacity: usize,
    pub slots: Vec<CellarSlotState>,
    pub unlocked_barrels: Vec<String>,
    pub master_brewer_unlocked: bool,
    pub master_brewer_enabled: bool,
    pub master_brewer_target_tier: u8,
    pub total_uncorked: u64,
    #[serde(default)]
    pub tier2_plus_uncorked: u64,
    pub legendary_uncorked: u64,
}

impl Default for CellarState {
    fn default() -> Self {
        Self {
            slot_capacity: 6,
            slots: (1..=6)
                .map(|id| CellarSlotState {
                    slot_id: id as u32,
                    ..CellarSlotState::default()
                })
                .collect(),
            unlocked_barrels: vec!["oak".to_string()],
            master_brewer_unlocked: false,
            master_brewer_enabled: false,
            master_brewer_target_tier: 3,
            total_uncorked: 0,
            tier2_plus_uncorked: 0,
            legendary_uncorked: 0,
        }
    }
}

impl CellarState {
    pub fn ensure_slots(&mut self) {
        if self.slot_capacity < 6 {
            self.slot_capacity = 6;
        }
        while self.slots.len() < self.slot_capacity {
            let id = (self.slots.len() as u32) + 1;
            self.slots.push(CellarSlotState {
                slot_id: id,
                ..CellarSlotState::default()
            });
        }
        if !self.unlocked_barrels.contains(&"oak".to_string()) {
            self.unlocked_barrels.push("oak".to_string());
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellarSlotViewDto {
    pub slot_id: u32,
    pub recipe_id: Option<String>,
    pub recipe_name: Option<String>,
    pub barrel_id: String,
    pub barrel_name: String,
    pub elapsed_hours: f64,
    pub current_tier: u8,
    pub current_tier_name: String,
    pub value_mult: f64,
    pub target_tier: u8,
    pub estimated_silver: u64,
    pub powered: bool,
    pub ready_to_uncork: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellarPanelDto {
    pub slot_capacity: usize,
    pub max_slots: usize,
    pub next_expand_cost: Option<u64>,
    pub next_expand_rep: Option<u64>,
    pub slots: Vec<CellarSlotViewDto>,
    pub recipes: Vec<CellarRecipeDef>,
    pub barrels: Vec<BarrelTypeDef>,
    pub unlocked_barrels: Vec<String>,
    pub master_brewer_unlocked: bool,
    pub master_brewer_enabled: bool,
    pub master_brewer_target_tier: u8,
    pub master_brewer_cost: u64,
    pub powered_slots_cap: usize,
    pub total_uncorked: u64,
    #[serde(default)]
    pub tier2_plus_uncorked: u64,
    pub legendary_uncorked: u64,
}

pub fn aging_tier_for_secs(elapsed_secs: f64) -> (u8, &'static str, f64, u32) {
    if elapsed_secs >= 604_800.0 {
        (7, "7阶·传世孤品", 1200.0, 100)
    } else if elapsed_secs >= 345_600.0 {
        (6, "6阶·十年窖藏", 350.0, 100)
    } else if elapsed_secs >= 172_800.0 {
        (5, "5阶·三年珍酿", 100.0, 100)
    } else if elapsed_secs >= 86_400.0 {
        (4, "4阶·周年藏", 30.0, 70)
    } else if elapsed_secs >= 43_200.0 {
        (3, "3阶·百日陈", 10.0, 40)
    } else if elapsed_secs >= 10_800.0 {
        (2, "2阶·醇香", 3.0, 15)
    } else if elapsed_secs >= 1_800.0 {
        (1, "1阶·新酿", 1.0, 0)
    } else {
        (0, "酝酿中", 0.5, 0)
    }
}

pub fn cellar_expand_spec(current_capacity: usize) -> Option<(usize, u64, u64)> {
    match current_capacity {
        6 => Some((12, 1_500, 100)),
        12 => Some((18, 6_000, 300)),
        18 => Some((24, 24_000, 700)),
        24 => Some((30, 80_000, 1_500)),
        30 => Some((36, 250_000, 3_000)),
        _ => None,
    }
}

pub fn default_barrel_types() -> Vec<BarrelTypeDef> {
    vec![
        BarrelTypeDef {
            id: "oak".into(),
            name: "法国橡木桶".into(),
            silver_cost: 0,
            value_mult: 1.30,
            speed_mult: 1.0,
            affix_mult: 1.0,
            condiment_bonus: 1.0,
            desc: "香草木香，陈酿售价 +30%".into(),
        },
        BarrelTypeDef {
            id: "cedar".into(),
            name: "雪松木桶".into(),
            silver_cost: 1_200,
            value_mult: 1.0,
            speed_mult: 1.25,
            affix_mult: 1.0,
            condiment_bonus: 1.0,
            desc: "加速升阶 20%（时间推进 ×1.25）".into(),
        },
        BarrelTypeDef {
            id: "cherry".into(),
            name: "樱桃木桶".into(),
            silver_cost: 3_500,
            value_mult: 1.15,
            speed_mult: 1.0,
            affix_mult: 2.0,
            condiment_bonus: 1.0,
            desc: "风味词条触发率翻倍".into(),
        },
        BarrelTypeDef {
            id: "chestnut".into(),
            name: "栗木桶".into(),
            silver_cost: 8_000,
            value_mult: 1.20,
            speed_mult: 1.10,
            affix_mult: 1.25,
            condiment_bonus: 1.0,
            desc: "离线稳定性最高，综合 +20% 价值与 +10% 速度".into(),
        },
        BarrelTypeDef {
            id: "clay_jar".into(),
            name: "古法陶坛".into(),
            silver_cost: 18_000,
            value_mult: 1.10,
            speed_mult: 1.0,
            affix_mult: 1.0,
            condiment_bonus: 1.40,
            desc: "中式谷物酒与酱醋产率 +40%".into(),
        },
        BarrelTypeDef {
            id: "ice_urn".into(),
            name: "冰晶石瓮".into(),
            silver_cost: 65_000,
            value_mult: 1.50,
            speed_mult: 1.10,
            affix_mult: 1.5,
            condiment_bonus: 1.0,
            desc: "突破传世上限，售价 +50%".into(),
        },
    ]
}

pub fn cached_barrel_types() -> &'static [BarrelTypeDef] {
    static CACHE: OnceLock<Vec<BarrelTypeDef>> = OnceLock::new();
    CACHE.get_or_init(default_barrel_types)
}

pub fn find_barrel(id: &str) -> BarrelTypeDef {
    cached_barrel_types()
        .iter()
        .find(|b| b.id == id)
        .cloned()
        .unwrap_or_else(|| cached_barrel_types()[0].clone())
}

pub fn default_flavor_affixes() -> Vec<&'static str> {
    vec![
        "橡木焦香", "余韵悠长", "琥珀光泽", "果香馥郁", "冰冽清甜", "醇厚挂杯", "松烟微醺",
        "百花蜜韵", "陈年酱香", "奶脂丝滑", "山野菌鲜", "丝路辛香", "矿质回甘", "窖藏幽香",
        "金箔御贡", "传世绝响",
    ]
}

pub fn default_cellar_recipes() -> Vec<CellarRecipeDef> {
    let mut list = Vec::with_capacity(42);
    let specs: &[(&str, CellarCategory, u64)] = &[
        // FruitWine (10)
        ("红葡萄酒", CellarCategory::FruitWine, 120),
        ("白葡萄酒", CellarCategory::FruitWine, 125),
        ("桃红起泡酒", CellarCategory::FruitWine, 140),
        ("苹果西打", CellarCategory::FruitWine, 100),
        ("梨子白兰地", CellarCategory::FruitWine, 180),
        ("蜜桃果酒", CellarCategory::FruitWine, 135),
        ("桑葚酒", CellarCategory::FruitWine, 145),
        ("柑橘利口酒", CellarCategory::FruitWine, 160),
        ("草莓甜酒", CellarCategory::FruitWine, 150),
        ("传世冰酒", CellarCategory::FruitWine, 320),
        // GrainSpirit (10)
        ("小麦精酿啤酒", CellarCategory::GrainSpirit, 95),
        ("庄园黑啤", CellarCategory::GrainSpirit, 110),
        ("古法黄酒", CellarCategory::GrainSpirit, 130),
        ("桂花米酒", CellarCategory::GrainSpirit, 115),
        ("高粱烧酒", CellarCategory::GrainSpirit, 175),
        ("玉米威士忌", CellarCategory::GrainSpirit, 210),
        ("荞麦烧酌", CellarCategory::GrainSpirit, 190),
        ("燕麦世涛", CellarCategory::GrainSpirit, 155),
        ("陈年朗姆酒", CellarCategory::GrainSpirit, 260),
        ("极地伏特加", CellarCategory::GrainSpirit, 240),
        // HoneyLiqueur (8)
        ("传统蜂蜜酒", CellarCategory::HoneyLiqueur, 150),
        ("枣花蜜酒", CellarCategory::HoneyLiqueur, 170),
        ("柑橘蜜酒", CellarCategory::HoneyLiqueur, 180),
        ("桂花陈酿", CellarCategory::HoneyLiqueur, 200),
        ("玫瑰露酒", CellarCategory::HoneyLiqueur, 220),
        ("薄荷利口酒", CellarCategory::HoneyLiqueur, 195),
        ("松露秘酿", CellarCategory::HoneyLiqueur, 340),
        ("皇家蜂王浆琼浆", CellarCategory::HoneyLiqueur, 420),
        // AgedCheese (8)
        ("帕玛森硬酪", CellarCategory::AgedCheese, 160),
        ("切达陈酪", CellarCategory::AgedCheese, 150),
        ("蓝纹奶酪", CellarCategory::AgedCheese, 210),
        ("卡门贝尔", CellarCategory::AgedCheese, 185),
        ("山羊灰皮奶酪", CellarCategory::AgedCheese, 230),
        ("烟熏高德", CellarCategory::AgedCheese, 200),
        ("核桃酒浸奶酪", CellarCategory::AgedCheese, 260),
        ("松露黑金奶酪", CellarCategory::AgedCheese, 380),
        // Condiment (6)
        ("头抽酱油", CellarCategory::Condiment, 90),
        ("古法老抽", CellarCategory::Condiment, 95),
        ("山西风味陈醋", CellarCategory::Condiment, 110),
        ("古法米醋", CellarCategory::Condiment, 100),
        ("红油豆瓣酱", CellarCategory::Condiment, 130),
        ("红方腐乳", CellarCategory::Condiment, 140),
    ];
    for (idx, (name, cat, base_val)) in specs.iter().enumerate() {
        list.push(CellarRecipeDef {
            id: format!("cellar_{:02}", idx + 1),
            name: (*name).to_string(),
            category: *cat,
            base_silver_value: *base_val,
            raw_craft_cost: 5.0 + (idx as f64) * 0.3,
        });
    }
    list
}

pub fn cached_cellar_recipes() -> &'static [CellarRecipeDef] {
    static CACHE: OnceLock<Vec<CellarRecipeDef>> = OnceLock::new();
    CACHE.get_or_init(default_cellar_recipes)
}

pub fn find_cellar_recipe(id: &str) -> Option<CellarRecipeDef> {
    cached_cellar_recipes().iter().find(|r| r.id == id).cloned()
}

pub fn warp_all_barrels(cellar: &mut CellarState, bonus_secs: f64) -> usize {
    let mut warped = 0;
    for slot in &mut cellar.slots {
        if slot.recipe_id.is_some() {
            slot.elapsed_secs += bonus_secs;
            warped += 1;
        }
    }
    warped
}

pub fn uncork_cellar_slot(
    cellar: &mut CellarState,
    slot_id: u32,
    rng: &mut ChaCha8Rng,
) -> Result<(f64, u64, String, bool), String> {
    let Some(slot) = cellar.slots.iter_mut().find(|s| s.slot_id == slot_id) else {
        return Err(format!("未找到酒窖槽位 #{slot_id}"));
    };
    let Some(recipe_id) = slot.recipe_id.take() else {
        return Err(format!("槽位 #{slot_id} 当前为空"));
    };
    let Some(recipe) = find_cellar_recipe(&recipe_id) else {
        return Err("未知酒窖配方".to_string());
    };
    let barrel = find_barrel(&slot.barrel_id);
    let (tier, tier_name, tier_mult, affix_chance) = aging_tier_for_secs(slot.elapsed_secs);
    slot.elapsed_secs = 0.0;

    let cat_mult = if matches!(recipe.category, CellarCategory::GrainSpirit | CellarCategory::Condiment) {
        barrel.condiment_bonus
    } else {
        1.0
    };
    let effective_affix_chance = ((affix_chance as f64) * barrel.affix_mult).min(100.0) as u32;
    let mut affix_mult = 1.0;
    let mut affix_label = String::new();
    if effective_affix_chance > 0 && (rng.next_u32() % 100) < effective_affix_chance {
        let affixes = default_flavor_affixes();
        let a1 = affixes[(rng.next_u32() as usize) % affixes.len()];
        affix_mult = if tier >= 6 { 1.35 } else { 1.15 };
        affix_label = format!(" [{a1}]");
    }

    let silver = (recipe.base_silver_value as f64) * tier_mult * barrel.value_mult * cat_mult * affix_mult;
    let rep_gain = ((tier as u64) * 5).max(2);
    cellar.total_uncorked += 1;
    if tier >= 2 {
        cellar.tier2_plus_uncorked += 1;
    }
    let is_legendary = tier >= 7;
    if is_legendary {
        cellar.legendary_uncorked += 1;
    }

    Ok((
        silver,
        rep_gain,
        format!(
            "槽位 #{slot_id} 出窖【{} · {}】{} → +{:.0} 银币，口碑 +{rep_gain}",
            recipe.name, tier_name, affix_label, silver
        ),
        is_legendary,
    ))
}

pub fn advance_cellar(
    cellar: &mut CellarState,
    raw_craft_pool: &mut f64,
    silver_coins: &mut f64,
    reputation: &mut u64,
    cellar_workers: u32,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> (f64, Vec<String>) {
    if dt_secs <= 0.0 {
        return (0.0, Vec::new());
    }
    cellar.ensure_slots();
    let powered_cap = if cellar.master_brewer_enabled {
        cellar.slot_capacity
    } else {
        (cellar_workers as usize) * CELLAR_SLOTS_PER_WORKER
    };

    let mut gained_silver = 0.0;
    let mut events = Vec::new();
    let mut to_auto_uncork: Vec<(u32, String)> = Vec::new();

    for (idx, slot) in cellar.slots.iter_mut().enumerate() {
        if idx >= powered_cap || slot.recipe_id.is_none() {
            continue;
        }
        let barrel = find_barrel(&slot.barrel_id);
        slot.elapsed_secs += dt_secs * barrel.speed_mult;
        if cellar.master_brewer_enabled {
            let (tier, _, _, _) = aging_tier_for_secs(slot.elapsed_secs);
            let target = slot.target_tier.max(cellar.master_brewer_target_tier);
            if tier >= target {
                if let Some(rid) = slot.recipe_id.clone() {
                    to_auto_uncork.push((slot.slot_id, rid));
                }
            }
        }
    }

    for (slot_id, rid) in to_auto_uncork {
        if let Ok((sv, rep, msg, is_leg)) = uncork_cellar_slot(cellar, slot_id, rng) {
            gained_silver += sv;
            *reputation += rep;
            if is_leg {
                events.push(msg);
            }
            // Reload same recipe automatically if supply allows
            if let Some(recipe) = find_cellar_recipe(&rid) {
                let can_reload = if *raw_craft_pool >= recipe.raw_craft_cost {
                    *raw_craft_pool -= recipe.raw_craft_cost;
                    true
                } else if *silver_coins >= recipe.raw_craft_cost * 3.0 {
                    *silver_coins -= recipe.raw_craft_cost * 3.0;
                    true
                } else {
                    false
                };
                if can_reload {
                    if let Some(slot) = cellar.slots.iter_mut().find(|s| s.slot_id == slot_id) {
                        slot.recipe_id = Some(rid);
                        slot.elapsed_secs = 0.0;
                    }
                }
            }
        }
    }

    (gained_silver, events)
}
