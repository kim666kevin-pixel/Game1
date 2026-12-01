use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const MASTER_CHEF_UNLOCK_COST: u64 = 2_500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DishCuisine {
    Appetizer,
    Staple,
    Soup,
    MainCourse,
    Dessert,
    Banquet,
}

impl DishCuisine {
    pub fn label(self) -> &'static str {
        match self {
            DishCuisine::Appetizer => "开胃前菜",
            DishCuisine::Staple => "主食烘焙",
            DishCuisine::Soup => "滋补汤煲",
            DishCuisine::MainCourse => "肉禽主菜",
            DishCuisine::Dessert => "甜品糕点",
            DishCuisine::Banquet => "庄园宴席",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DishDef {
    pub id: String,
    pub name: String,
    pub cuisine: DishCuisine,
    pub cook_secs: f64,
    pub buff_duration_secs: f64,
    pub speed_bonus: f64,
    pub silver_bonus: f64,
    pub raw_craft_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComboSetDef {
    pub id: String,
    pub name: String,
    pub dish_a: String,
    pub dish_b: String,
    pub needs_tea: bool,
    pub bonus_mult: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveDishBuff {
    pub dish_id: String,
    pub remaining_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KitchenState {
    pub selected_recipe_id: String,
    pub cook_progress_secs: f64,
    pub loop_cook: bool,
    pub cooked_stock: HashMap<String, u64>,
    pub discovered_dishes: Vec<String>,
    pub active_slot_1: Option<ActiveDishBuff>,
    pub active_slot_2: Option<ActiveDishBuff>,
    pub master_chef_unlocked: bool,
    pub master_chef_enabled: bool,
    pub total_cooked: u64,
}

impl Default for KitchenState {
    fn default() -> Self {
        Self {
            selected_recipe_id: "dish_01".to_string(),
            cook_progress_secs: 0.0,
            loop_cook: true,
            cooked_stock: HashMap::new(),
            discovered_dishes: Vec::new(),
            active_slot_1: None,
            active_slot_2: None,
            master_chef_unlocked: false,
            master_chef_enabled: false,
            total_cooked: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBuffViewDto {
    pub slot: u8,
    pub dish_id: String,
    pub dish_name: String,
    pub remaining_secs: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DishStockDto {
    pub dish_id: String,
    pub name: String,
    pub quantity: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KitchenPanelDto {
    pub selected_recipe_id: String,
    pub cook_progress_pct: u8,
    pub loop_cook: bool,
    pub dishes: Vec<DishDef>,
    pub combo_sets: Vec<ComboSetDef>,
    pub discovered_count: usize,
    pub active_buffs: Vec<ActiveBuffViewDto>,
    pub active_combo_name: Option<String>,
    pub active_combo_mult: f64,
    pub combined_speed_mult: f64,
    pub combined_silver_mult: f64,
    pub cooked_stock: Vec<DishStockDto>,
    pub master_chef_unlocked: bool,
    pub master_chef_enabled: bool,
    pub master_chef_cost: u64,
    pub total_cooked: u64,
}

pub fn default_dishes() -> Vec<DishDef> {
    let mut list = Vec::with_capacity(68);
    let specs: &[(&str, DishCuisine)] = &[
        // Appetizer (10)
        ("拍黄瓜", DishCuisine::Appetizer),
        ("凉拌黑木耳", DishCuisine::Appetizer),
        ("鹅肝酱脆片", DishCuisine::Appetizer),
        ("蜂蜜奶酪拼盘", DishCuisine::Appetizer),
        ("熏鱼冷盘", DishCuisine::Appetizer),
        ("油醋田园沙拉", DishCuisine::Appetizer),
        ("松露溏心蛋", DishCuisine::Appetizer),
        ("酸黄瓜火腿卷", DishCuisine::Appetizer),
        ("蒜香烤蘑菇", DishCuisine::Appetizer),
        ("山羊酪无花果", DishCuisine::Appetizer),
        // Staple (12)
        ("全麦酸面包", DishCuisine::Staple),
        ("黄油可颂", DishCuisine::Staple),
        ("黄金肉松卷", DishCuisine::Staple),
        ("火腿芝士披萨", DishCuisine::Staple),
        ("手擀牛肉面", DishCuisine::Staple),
        ("松茸焖饭", DishCuisine::Staple),
        ("黄金蛋炒饭", DishCuisine::Staple),
        ("焦糖南瓜馅饼", DishCuisine::Staple),
        ("葱油拌面", DishCuisine::Staple),
        ("蒜香法棍", DishCuisine::Staple),
        ("糯米八宝饭", DishCuisine::Staple),
        ("黑胡椒意面", DishCuisine::Staple),
        // Soup (12)
        ("松茸老母鸡汤", DishCuisine::Soup),
        ("鲫鱼豆腐汤", DishCuisine::Soup),
        ("老鸭冬瓜煲", DishCuisine::Soup),
        ("奶油南瓜浓汤", DishCuisine::Soup),
        ("番茄牛腩煲", DishCuisine::Soup),
        ("高丽参鸡汤", DishCuisine::Soup),
        ("十全大补鹿茸汤", DishCuisine::Soup),
        ("法式洋葱浓汤", DishCuisine::Soup),
        ("菌菇奶油汤", DishCuisine::Soup),
        ("山药排骨汤", DishCuisine::Soup),
        ("银耳雪梨羹", DishCuisine::Soup),
        ("海鲜杂烩浓汤", DishCuisine::Soup),
        // MainCourse (14)
        ("红烧鱼王", DishCuisine::MainCourse),
        ("蜜汁烤鸭", DishCuisine::MainCourse),
        ("战斧牛排", DishCuisine::MainCourse),
        ("红酒炖牛肉", DishCuisine::MainCourse),
        ("蒜香黄油煎鳟鱼", DishCuisine::MainCourse),
        ("炭烤羊排", DishCuisine::MainCourse),
        ("秘制东坡肉", DishCuisine::MainCourse),
        ("脆皮烤乳猪", DishCuisine::MainCourse),
        ("松露煎鸵鸟蛋", DishCuisine::MainCourse),
        ("黑椒猪颈肉", DishCuisine::MainCourse),
        ("迷迭香烤火鸡", DishCuisine::MainCourse),
        ("油封鸭腿", DishCuisine::MainCourse),
        ("清蒸大闸蟹", DishCuisine::MainCourse),
        ("黄油煎鹅胸", DishCuisine::MainCourse),
        // Dessert (10)
        ("经典提拉米苏", DishCuisine::Dessert),
        ("草莓奶油塔", DishCuisine::Dessert),
        ("焦糖布丁", DishCuisine::Dessert),
        ("黑森林蛋糕", DishCuisine::Dessert),
        ("蜂蜜松饼", DishCuisine::Dessert),
        ("核桃派", DishCuisine::Dessert),
        ("香草冰激凌", DishCuisine::Dessert),
        ("桂花米糕", DishCuisine::Dessert),
        ("蓝莓芝士蛋糕", DishCuisine::Dessert),
        ("榛子马卡龙", DishCuisine::Dessert),
        // Banquet (10)
        ("庄园佛跳墙", DishCuisine::Banquet),
        ("锦绣全鱼宴", DishCuisine::Banquet),
        ("草原全羊宴", DishCuisine::Banquet),
        ("山珍海味烩", DishCuisine::Banquet),
        ("黄金松露鹅肝盅", DishCuisine::Banquet),
        ("皇室九珍拼盘", DishCuisine::Banquet),
        ("金秋丰收烤全牛", DishCuisine::Banquet),
        ("百年陈酿醉八鲜", DishCuisine::Banquet),
        ("御膳鹿茸滋补席", DishCuisine::Banquet),
        ("大领主加冕长桌宴", DishCuisine::Banquet),
    ];

    for (idx, (name, cuisine)) in specs.iter().enumerate() {
        let tier_factor: f64 = match cuisine {
            DishCuisine::Appetizer => 1.0,
            DishCuisine::Staple => 1.2,
            DishCuisine::Soup => 1.4,
            DishCuisine::MainCourse => 1.7,
            DishCuisine::Dessert => 1.5,
            DishCuisine::Banquet => 2.5,
        };
        list.push(DishDef {
            id: format!("dish_{:02}", idx + 1),
            name: (*name).to_string(),
            cuisine: *cuisine,
            cook_secs: 60.0 + (idx as f64) * 3.5,
            buff_duration_secs: if matches!(cuisine, DishCuisine::Banquet) {
                28_800.0
            } else {
                7_200.0 + ((idx % 4) as f64) * 3_600.0
            },
            speed_bonus: (0.08 * tier_factor * 100.0).round() / 100.0,
            silver_bonus: (0.10 * tier_factor * 100.0).round() / 100.0,
            raw_craft_cost: 3.0 * tier_factor,
        });
    }
    list
}

pub fn cached_dishes() -> &'static [DishDef] {
    static CACHE: OnceLock<Vec<DishDef>> = OnceLock::new();
    CACHE.get_or_init(default_dishes)
}

pub fn cached_combo_sets() -> &'static [ComboSetDef] {
    static CACHE: OnceLock<Vec<ComboSetDef>> = OnceLock::new();
    CACHE.get_or_init(default_combo_sets)
}

pub fn find_dish(id: &str) -> Option<DishDef> {
    cached_dishes().iter().find(|d| d.id == id).cloned()
}

pub fn default_combo_sets() -> Vec<ComboSetDef> {
    let raw: &[(&str, &str, &str, &str, bool, f64, &str)] = &[
        ("combo_01", "打工人续命餐", "dish_15", "dish_49", true, 2.0, "手擀牛肉面 + 经典提拉米苏 + 茶饮 → 产速与收益 ×2.0"),
        ("combo_02", "英式庄园早茶", "dish_12", "dish_53", true, 1.8, "黄油可颂 + 蜂蜜松饼 + 茶饮 → 产速与收益 ×1.8"),
        ("combo_03", "冬日暖胃宴", "dish_23", "dish_38", false, 1.7, "松茸老母鸡汤 + 红酒炖牛肉 → 产速与收益 ×1.7"),
        ("combo_04", "田园清爽席", "dish_01", "dish_16", true, 1.6, "拍黄瓜 + 松茸焖饭 + 茶饮 → 产速与收益 ×1.6"),
        ("combo_05", "猎人庆功餐", "dish_37", "dish_40", false, 1.9, "战斧牛排 + 炭烤羊排 → 产速与收益 ×1.9"),
        ("combo_06", "湖鲜双绝", "dish_24", "dish_35", true, 1.8, "鲫鱼豆腐汤 + 红烧鱼王 + 茶饮 → 产速与收益 ×1.8"),
        ("combo_07", "宫廷滋补席", "dish_29", "dish_67", true, 2.2, "十全大补鹿茸汤 + 御膳鹿茸滋补席 + 茶饮 → ×2.2"),
        ("combo_08", "午后甜蜜暴击", "dish_50", "dish_55", true, 1.7, "草莓奶油塔 + 香草冰激凌 + 茶饮 → ×1.7"),
        ("combo_09", "法式沙龙餐", "dish_03", "dish_46", false, 1.85, "鹅肝酱脆片 + 油封鸭腿 → ×1.85"),
        ("combo_10", "东方古韵席", "dish_41", "dish_56", true, 1.75, "秘制东坡肉 + 桂花米糕 + 茶饮 → ×1.75"),
        ("combo_11", "松露奢享餐", "dish_07", "dish_43", false, 2.1, "松露溏心蛋 + 松露煎鸵鸟蛋 → ×2.1"),
        ("combo_12", "大领主满汉宴", "dish_59", "dish_68", true, 2.5, "庄园佛跳墙 + 大领主加冕长桌宴 + 茶饮 → ×2.5"),
    ];
    raw.iter()
        .map(|(id, name, a, b, needs_tea, mult, desc)| ComboSetDef {
            id: (*id).to_string(),
            name: (*name).to_string(),
            dish_a: (*a).to_string(),
            dish_b: (*b).to_string(),
            needs_tea: *needs_tea,
            bonus_mult: *mult,
            desc: (*desc).to_string(),
        })
        .collect()
}

pub fn kitchen_active_multipliers(
    kitchen: &KitchenState,
    has_era1_tea: bool,
) -> (f64, f64, Option<String>, f64) {
    let mut speed_mult = 1.0;
    let mut silver_mult = 1.0;

    let d1 = kitchen
        .active_slot_1
        .as_ref()
        .filter(|b| b.remaining_secs > 0.0)
        .and_then(|b| find_dish(&b.dish_id));
    let d2 = kitchen
        .active_slot_2
        .as_ref()
        .filter(|b| b.remaining_secs > 0.0)
        .and_then(|b| find_dish(&b.dish_id));

    if let Some(a) = &d1 {
        speed_mult += a.speed_bonus;
        silver_mult += a.silver_bonus;
    }
    if let Some(b) = &d2 {
        speed_mult += b.speed_bonus;
        silver_mult += b.silver_bonus;
    }

    let mut combo_name: Option<String> = None;
    let mut combo_mult = 1.0;
    if let (Some(a), Some(b)) = (&d1, &d2) {
        for combo in cached_combo_sets() {
            let matches_pair = (a.id == combo.dish_a && b.id == combo.dish_b)
                || (a.id == combo.dish_b && b.id == combo.dish_a);
            if matches_pair && (!combo.needs_tea || has_era1_tea) {
                combo_name = Some(combo.name.clone());
                combo_mult = combo.bonus_mult;
                break;
            }
        }
    }

    (speed_mult * combo_mult, silver_mult * combo_mult, combo_name, combo_mult)
}

pub fn eat_dish(kitchen: &mut KitchenState, slot: u8, dish_id: &str) -> Result<String, String> {
    eat_dish_with_duration_mult(kitchen, slot, dish_id, 1.0)
}

pub fn eat_dish_with_duration_mult(
    kitchen: &mut KitchenState,
    slot: u8,
    dish_id: &str,
    duration_mult: f64,
) -> Result<String, String> {
    let Some(dish) = find_dish(dish_id) else {
        return Err("未知料理".to_string());
    };
    let qty = kitchen.cooked_stock.get(dish_id).copied().unwrap_or(0);
    if qty == 0 {
        return Err(format!("【{}】库存不足，请先烹饪", dish.name));
    }
    *kitchen.cooked_stock.entry(dish_id.to_string()).or_insert(0) -= 1;
    let dur = dish.buff_duration_secs * duration_mult.max(1.0);
    let buff = ActiveDishBuff {
        dish_id: dish.id,
        remaining_secs: dur,
    };
    if slot <= 1 {
        kitchen.active_slot_1 = Some(buff);
    } else {
        kitchen.active_slot_2 = Some(buff);
    }
    Ok(format!("已享用【{}】（料理槽 #{slot} 持续 {:.1}h）", dish.name, dur / 3600.0))
}

pub fn advance_kitchen(
    kitchen: &mut KitchenState,
    raw_craft_pool: &mut f64,
    silver_coins: &mut f64,
    kitchen_workers: u32,
    focus_speed_mult: f64,
    dt_secs: f64,
) -> Vec<String> {
    if dt_secs <= 0.0 {
        return Vec::new();
    }
    let mut events = Vec::new();

    // 1. Tick active dish buff timers
    if let Some(b1) = &mut kitchen.active_slot_1 {
        b1.remaining_secs = (b1.remaining_secs - dt_secs).max(0.0);
        if b1.remaining_secs <= 0.0 {
            let old_id = b1.dish_id.clone();
            if kitchen.master_chef_enabled {
                if let Some(cnt) = kitchen.cooked_stock.get_mut(&old_id) {
                    if *cnt > 0 {
                        *cnt -= 1;
                        if let Some(d) = find_dish(&old_id) {
                            b1.remaining_secs = d.buff_duration_secs;
                        }
                    }
                }
            }
            if b1.remaining_secs <= 0.0 {
                kitchen.active_slot_1 = None;
            }
        }
    }
    if let Some(b2) = &mut kitchen.active_slot_2 {
        b2.remaining_secs = (b2.remaining_secs - dt_secs).max(0.0);
        if b2.remaining_secs <= 0.0 {
            let old_id = b2.dish_id.clone();
            if kitchen.master_chef_enabled {
                if let Some(cnt) = kitchen.cooked_stock.get_mut(&old_id) {
                    if *cnt > 0 {
                        *cnt -= 1;
                        if let Some(d) = find_dish(&old_id) {
                            b2.remaining_secs = d.buff_duration_secs;
                        }
                    }
                }
            }
            if b2.remaining_secs <= 0.0 {
                kitchen.active_slot_2 = None;
            }
        }
    }

    // 2. Cooking requires kitchen worker or Master Chef
    if kitchen_workers == 0 && !kitchen.master_chef_enabled {
        return events;
    }
    if !kitchen.loop_cook && kitchen.cook_progress_secs == 0.0 {
        return events;
    }
    let Some(dish) = find_dish(&kitchen.selected_recipe_id) else {
        return events;
    };

    let coop = if kitchen_workers > 0 {
        1.0 + (kitchen_workers.saturating_sub(1) as f64) * 0.25
    } else {
        1.0
    };
    let need = dish.raw_craft_cost * (dt_secs / 60.0);
    let supply_mult = if *raw_craft_pool >= need {
        *raw_craft_pool -= need;
        1.0
    } else if *silver_coins >= need * 2.0 {
        *silver_coins -= need * 2.0;
        1.0
    } else {
        0.85
    };

    kitchen.cook_progress_secs += dt_secs * coop * focus_speed_mult * supply_mult;
    if kitchen.cook_progress_secs >= dish.cook_secs {
        let batches = (kitchen.cook_progress_secs / dish.cook_secs).floor() as u64;
        if kitchen.loop_cook {
            kitchen.cook_progress_secs %= dish.cook_secs;
        } else {
            kitchen.cook_progress_secs = 0.0;
        }
        *kitchen.cooked_stock.entry(dish.id.clone()).or_insert(0) += batches;
        kitchen.total_cooked += batches;
        if !kitchen.discovered_dishes.contains(&dish.id) {
            kitchen.discovered_dishes.push(dish.id.clone());
            events.push(format!("灶台研发新菜谱【{}】点亮料理图鉴！", dish.name));
        }
    }

    events
}
