use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const MASTER_EMBROIDERER_UNLOCK_COST: u64 = 3_500;
pub const ENGRAVE_SILVER_MULTIPLIER: f64 = 1.80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CraftLine {
    Textile,
    Woodwork,
    Leather,
}

impl CraftLine {
    pub fn id(self) -> &'static str {
        match self {
            CraftLine::Textile => "textile",
            CraftLine::Woodwork => "woodwork",
            CraftLine::Leather => "leather",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CraftLine::Textile => "纺织与刺绣",
            CraftLine::Woodwork => "木工与竹艺",
            CraftLine::Leather => "皮具骨雕与羽饰",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "textile" => Some(CraftLine::Textile),
            "woodwork" => Some(CraftLine::Woodwork),
            "leather" => Some(CraftLine::Leather),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NaturalDyeDef {
    pub id: String,
    pub name: String,
    pub silver_cost: u64,
    pub textile_bonus_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftRecipeDef {
    pub id: String,
    pub name: String,
    pub line: CraftLine,
    pub craft_secs: f64,
    pub base_silver_price: u64,
    pub raw_craft_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CraftQueueState {
    pub line: CraftLine,
    pub recipe_id: String,
    pub progress_secs: f64,
    pub loop_enabled: bool,
}

impl Default for CraftQueueState {
    fn default() -> Self {
        Self {
            line: CraftLine::Textile,
            recipe_id: "craft_textile_01".to_string(),
            progress_secs: 0.0,
            loop_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CraftsState {
    pub queues: Vec<CraftQueueState>,
    pub unlocked_dyes: Vec<String>,
    pub craft_stock: HashMap<String, u64>,
    pub engraved_stock: HashMap<String, u64>,
    pub master_embroiderer_unlocked: bool,
    pub master_embroiderer_enabled: bool,
    pub total_crafted: u64,
    pub total_engraved: u64,
}

impl Default for CraftsState {
    fn default() -> Self {
        Self {
            queues: default_craft_queues(),
            unlocked_dyes: Vec::new(),
            craft_stock: HashMap::new(),
            engraved_stock: HashMap::new(),
            master_embroiderer_unlocked: false,
            master_embroiderer_enabled: false,
            total_crafted: 0,
            total_engraved: 0,
        }
    }
}

impl CraftsState {
    pub fn ensure_queues(&mut self) {
        if self.queues.is_empty() {
            self.queues = default_craft_queues();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftQueueViewDto {
    pub line_id: String,
    pub line_name: String,
    pub recipe_id: String,
    pub recipe_name: String,
    pub progress_pct: u8,
    pub loop_enabled: bool,
    pub powered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftStockViewDto {
    pub item_id: String,
    pub name: String,
    pub normal_qty: u64,
    pub engraved_qty: u64,
    pub unit_silver_price: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftsPanelDto {
    pub queues: Vec<CraftQueueViewDto>,
    pub recipes: Vec<CraftRecipeDef>,
    pub dyes: Vec<NaturalDyeDef>,
    pub unlocked_dyes: Vec<String>,
    pub dye_bonus_pct: u32,
    pub stock: Vec<CraftStockViewDto>,
    pub master_embroiderer_unlocked: bool,
    pub master_embroiderer_enabled: bool,
    pub master_embroiderer_cost: u64,
    pub total_crafted: u64,
    pub total_engraved: u64,
    pub engrave_charges: u32,
}

fn default_craft_queues() -> Vec<CraftQueueState> {
    vec![
        CraftQueueState {
            line: CraftLine::Textile,
            recipe_id: "craft_textile_01".to_string(),
            progress_secs: 0.0,
            loop_enabled: true,
        },
        CraftQueueState {
            line: CraftLine::Woodwork,
            recipe_id: "craft_wood_01".to_string(),
            progress_secs: 0.0,
            loop_enabled: true,
        },
        CraftQueueState {
            line: CraftLine::Leather,
            recipe_id: "craft_leather_01".to_string(),
            progress_secs: 0.0,
            loop_enabled: true,
        },
    ]
}

pub fn default_natural_dyes() -> Vec<NaturalDyeDef> {
    let names = [
        "茜草红", "蓝草靛", "栀子黄", "紫草紫", "核桃褐", "松烟墨", "艾草绿", "桑葚绛",
        "番红花金", "胭脂虫绯", "银杏淡黄", "茶褐", "葡萄紫", "石榴皮赭", "海贝紫", "珍珠白",
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, name)| NaturalDyeDef {
            id: format!("dye_{:02}", i + 1),
            name: (*name).to_string(),
            silver_cost: 200 + (i as u64) * 350,
            textile_bonus_pct: 5.0 + (i as f64) * 2.0,
        })
        .collect()
}

pub fn default_craft_recipes() -> Vec<CraftRecipeDef> {
    let mut list = Vec::with_capacity(48);

    let textile_names = [
        "素白棉布", "亚麻细布", "粗呢绒布", "顶级羊绒布", "安哥拉兔绒毯", "素缎丝绸", "彩染锦缎",
        "双面苏绣屏风", "孔雀羽斗篷", "手工蕾丝桌布", "羊驼绒披肩", "天鹅绒礼服", "金丝绣幔",
        "云锦礼缎", "冬日保暖斗篷", "皇室刺绣挂毯",
    ];
    for (i, name) in textile_names.iter().enumerate() {
        list.push(CraftRecipeDef {
            id: format!("craft_textile_{:02}", i + 1),
            name: (*name).to_string(),
            line: CraftLine::Textile,
            craft_secs: 120.0 + (i as f64) * 140.0,
            base_silver_price: 160 + (i as u64) * 180,
            raw_craft_cost: 4.0 + (i as f64),
        });
    }

    let wood_names = [
        "实用木箱", "竹编提篮", "雕花木椅", "红木书桌", "橡木酒架", "精密木钟壳", "手工小提琴",
        "古典竖琴", "镶嵌首饰盒", "八仙方桌", "中式博古架", "观景凉亭件", "檀木茶盘",
        "胡桃木书柜", "雕花屏风架", "大师传世琴匣",
    ];
    for (i, name) in wood_names.iter().enumerate() {
        list.push(CraftRecipeDef {
            id: format!("craft_wood_{:02}", i + 1),
            name: (*name).to_string(),
            line: CraftLine::Woodwork,
            craft_secs: 150.0 + (i as f64) * 150.0,
            base_silver_price: 190 + (i as u64) * 210,
            raw_craft_cost: 4.5 + (i as f64),
        });
    }

    let leather_names = [
        "鞣制牛皮", "羊皮手套", "真皮马鞍", "旅行皮箱", "驼皮长靴", "鸵鸟皮手袋", "鹿角雕件",
        "孔雀羽笔套装", "孔雀羽扇", "赤狐裘大衣", "珍珠胸针", "琥珀吊坠", "骨雕印章",
        "貂绒披领", "马鬃琴弓", "王室礼仪皮甲",
    ];
    for (i, name) in leather_names.iter().enumerate() {
        list.push(CraftRecipeDef {
            id: format!("craft_leather_{:02}", i + 1),
            name: (*name).to_string(),
            line: CraftLine::Leather,
            craft_secs: 180.0 + (i as f64) * 160.0,
            base_silver_price: 240 + (i as u64) * 260,
            raw_craft_cost: 5.0 + (i as f64),
        });
    }

    list
}

pub fn cached_craft_recipes() -> &'static [CraftRecipeDef] {
    static CACHE: OnceLock<Vec<CraftRecipeDef>> = OnceLock::new();
    CACHE.get_or_init(default_craft_recipes)
}

pub fn find_craft_recipe(id: &str) -> Option<CraftRecipeDef> {
    cached_craft_recipes().iter().find(|r| r.id == id).cloned()
}

pub fn advance_crafts(
    crafts: &mut CraftsState,
    raw_craft_pool: &mut f64,
    silver_coins: &mut f64,
    crafts_workers: u32,
    focus_speed_mult: f64,
    dt_secs: f64,
) {
    if dt_secs <= 0.0 {
        return;
    }
    crafts.ensure_queues();
    let powered_cap = if crafts.master_embroiderer_enabled {
        crafts.queues.len()
    } else {
        crafts_workers as usize
    };
    if powered_cap == 0 {
        return;
    }

    let recipes = cached_craft_recipes();
    let mut rem = powered_cap;
    for q in &mut crafts.queues {
        if rem == 0 {
            break;
        }
        if !q.loop_enabled && q.progress_secs == 0.0 {
            continue;
        }
        rem -= 1;

        let Some(recipe) = recipes.iter().find(|r| r.id == q.recipe_id) else {
            continue;
        };
        let need = recipe.raw_craft_cost * (dt_secs / 60.0);
        let supply_mult = if *raw_craft_pool >= need {
            *raw_craft_pool -= need;
            1.0
        } else if *silver_coins >= need * 2.5 {
            *silver_coins -= need * 2.5;
            1.0
        } else {
            0.85
        };
        q.progress_secs += dt_secs * focus_speed_mult * supply_mult;
        if q.progress_secs >= recipe.craft_secs {
            let batches = (q.progress_secs / recipe.craft_secs).floor() as u64;
            if q.loop_enabled {
                q.progress_secs %= recipe.craft_secs;
            } else {
                q.progress_secs = 0.0;
            }
            *crafts.craft_stock.entry(recipe.id.clone()).or_insert(0) += batches;
            crafts.total_crafted += batches;
        }
    }
}
