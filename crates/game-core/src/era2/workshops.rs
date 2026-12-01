use std::collections::HashMap;
use std::sync::OnceLock;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

pub const MAX_QUEUES_PER_WORKSHOP: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkshopKind {
    Mill,
    OilPress,
    Dairy,
    Smokehouse,
}

impl WorkshopKind {
    pub fn id(self) -> &'static str {
        match self {
            WorkshopKind::Mill => "mill",
            WorkshopKind::OilPress => "oil_press",
            WorkshopKind::Dairy => "dairy",
            WorkshopKind::Smokehouse => "smokehouse",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WorkshopKind::Mill => "石磨与谷物坊",
            WorkshopKind::OilPress => "古法榨油与压榨坊",
            WorkshopKind::Dairy => "恒温乳品坊",
            WorkshopKind::Smokehouse => "腌熏与烘干房",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "mill" => Some(WorkshopKind::Mill),
            "oil_press" => Some(WorkshopKind::OilPress),
            "dairy" => Some(WorkshopKind::Dairy),
            "smokehouse" => Some(WorkshopKind::Smokehouse),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopRecipeDef {
    pub id: String,
    pub name: String,
    pub workshop: WorkshopKind,
    pub cycle_secs: f64,
    pub raw_craft_cost: f64,
    pub base_silver_price: u64,
    pub oil_cake_return: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkshopQueueState {
    pub queue_idx: u8,
    pub recipe_id: String,
    pub progress_secs: f64,
    pub loop_enabled: bool,
}

impl Default for WorkshopQueueState {
    fn default() -> Self {
        Self {
            queue_idx: 1,
            recipe_id: "ws_mill_01".to_string(),
            progress_secs: 0.0,
            loop_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkshopBuildingState {
    pub kind: WorkshopKind,
    pub unlocked_queues: u8,
    pub queues: Vec<WorkshopQueueState>,
    pub mastery_xp: f64,
    pub mastery_level: u32,
}

impl Default for WorkshopBuildingState {
    fn default() -> Self {
        Self {
            kind: WorkshopKind::Mill,
            unlocked_queues: 1,
            queues: vec![WorkshopQueueState::default()],
            mastery_xp: 0.0,
            mastery_level: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkshopsState {
    pub buildings: Vec<WorkshopBuildingState>,
    pub total_batches: u64,
    pub fine_batches: u64,
    pub perfect_batches: u64,
    pub total_oil_cake_returned: f64,
    pub overdrive_crit_ready: bool,
}

impl Default for WorkshopsState {
    fn default() -> Self {
        Self {
            buildings: default_workshop_buildings(),
            total_batches: 0,
            fine_batches: 0,
            perfect_batches: 0,
            total_oil_cake_returned: 0.0,
            overdrive_crit_ready: false,
        }
    }
}

impl WorkshopsState {
    pub fn ensure_buildings(&mut self) {
        if self.buildings.is_empty() {
            self.buildings = default_workshop_buildings();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopQueueViewDto {
    pub queue_idx: u8,
    pub recipe_id: String,
    pub recipe_name: String,
    pub progress_pct: u8,
    pub loop_enabled: bool,
    pub powered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopBuildingViewDto {
    pub workshop_id: String,
    pub name: String,
    pub unlocked_queues: u8,
    pub max_queues: u8,
    pub next_queue_cost: Option<u64>,
    pub mastery_level: u32,
    pub queues: Vec<WorkshopQueueViewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopsPanelDto {
    pub buildings: Vec<WorkshopBuildingViewDto>,
    pub recipes: Vec<WorkshopRecipeDef>,
    pub total_batches: u64,
    pub fine_batches: u64,
    pub perfect_batches: u64,
    pub total_oil_cake_returned: u64,
    pub overdrive_crit_ready: bool,
    pub active_powered_queues: usize,
    pub total_unlocked_queues: usize,
}

fn default_workshop_buildings() -> Vec<WorkshopBuildingState> {
    vec![
        WorkshopBuildingState {
            kind: WorkshopKind::Mill,
            unlocked_queues: 1,
            queues: vec![WorkshopQueueState {
                queue_idx: 1,
                recipe_id: "ws_mill_01".to_string(),
                progress_secs: 0.0,
                loop_enabled: true,
            }],
            mastery_xp: 0.0,
            mastery_level: 0,
        },
        WorkshopBuildingState {
            kind: WorkshopKind::OilPress,
            unlocked_queues: 1,
            queues: vec![WorkshopQueueState {
                queue_idx: 1,
                recipe_id: "ws_oil_01".to_string(),
                progress_secs: 0.0,
                loop_enabled: true,
            }],
            mastery_xp: 0.0,
            mastery_level: 0,
        },
        WorkshopBuildingState {
            kind: WorkshopKind::Dairy,
            unlocked_queues: 1,
            queues: vec![WorkshopQueueState {
                queue_idx: 1,
                recipe_id: "ws_dairy_01".to_string(),
                progress_secs: 0.0,
                loop_enabled: true,
            }],
            mastery_xp: 0.0,
            mastery_level: 0,
        },
        WorkshopBuildingState {
            kind: WorkshopKind::Smokehouse,
            unlocked_queues: 1,
            queues: vec![WorkshopQueueState {
                queue_idx: 1,
                recipe_id: "ws_smoke_01".to_string(),
                progress_secs: 0.0,
                loop_enabled: true,
            }],
            mastery_xp: 0.0,
            mastery_level: 0,
        },
    ]
}

pub fn workshop_queue_upgrade_cost(current_queues: u8) -> Option<u64> {
    match current_queues {
        1 => Some(600),
        2 => Some(4_500),
        _ => None,
    }
}

pub fn default_workshop_recipes() -> Vec<WorkshopRecipeDef> {
    let mut list = Vec::with_capacity(84);

    let mill_names = [
        "精白面粉", "全麦粉", "玉米碴", "玉米粉", "精白米", "糯米粉", "荞麦粉", "黄豆粉",
        "花生碎", "麦芽粉", "嫩豆腐", "豆皮", "腐竹", "龙口粉丝", "年糕坯", "细米粉",
        "燕麦片", "黑芝麻糊", "核桃仁粉", "米糠饲料基", "酿酒麦芽", "精细谷物粉",
    ];
    for (i, name) in mill_names.iter().enumerate() {
        let tier = i as f64;
        list.push(WorkshopRecipeDef {
            id: format!("ws_mill_{:02}", i + 1),
            name: (*name).to_string(),
            workshop: WorkshopKind::Mill,
            cycle_secs: 30.0 + tier * 20.0,
            raw_craft_cost: 2.0 + (tier * 0.4).floor(),
            base_silver_price: 28 + (i as u64) * 14,
            oil_cake_return: 0.0,
        });
    }

    let oil_names = [
        "冷榨花生油", "热榨花生油", "葵花籽油", "大豆油", "菜籽油", "冷榨核桃油", "山茶籽油",
        "亚麻籽油", "小磨芝麻香油", "混合调和油", "精炼猪板油", "香煎鹅油", "鱼肝油雏形",
        "大豆高蛋白油饼", "花生香饼", "菜籽饼肥料", "核桃粕精料", "芝麻粕香饼", "亚麻饼粕",
        "植物甘油基",
    ];
    for (i, name) in oil_names.iter().enumerate() {
        let tier = i as f64;
        list.push(WorkshopRecipeDef {
            id: format!("ws_oil_{:02}", i + 1),
            name: (*name).to_string(),
            workshop: WorkshopKind::OilPress,
            cycle_secs: 45.0 + tier * 24.0,
            raw_craft_cost: 3.0 + (tier * 0.5).floor(),
            base_silver_price: 42 + (i as u64) * 18,
            oil_cake_return: 2.0,
        });
    }

    let dairy_names = [
        "巴氏鲜奶", "脱脂牛奶", "高脂浓奶", "淡奶油", "搅打黄油", "草原酥油", "凝脂奶油",
        "原味酸奶", "果味酸奶", "乳清蛋白粉", "甜炼乳", "全脂奶粉", "鲜马苏里拉", "里科塔奶酪",
        "菲达羊奶酪", "奶油芝士", "黄油曲奇坯", "内蒙奶皮子", "草原奶豆腐", "法式酸奶油",
        "焦糖奶酱", "乳脂精华",
    ];
    for (i, name) in dairy_names.iter().enumerate() {
        let tier = i as f64;
        list.push(WorkshopRecipeDef {
            id: format!("ws_dairy_{:02}", i + 1),
            name: (*name).to_string(),
            workshop: WorkshopKind::Dairy,
            cycle_secs: 40.0 + tier * 22.0,
            raw_craft_cost: 2.5 + (tier * 0.45).floor(),
            base_silver_price: 48 + (i as u64) * 20,
            oil_cake_return: 0.0,
        });
    }

    let smoke_names = [
        "烟熏火腿", "枫糖培根", "风干香肠", "广式腊肉", "风干板鸭", "熏鹅胸", "盐渍熏鱼",
        "黄金鱼松", "五香牛肉干", "蜜汁猪肉脯", "黄金苹果干", "霜降梨脯", "蜜桃干", "金丝蜜枣",
        "阳光葡萄干", "九制陈皮干", "脱水香菇", "干松茸", "干竹荪", "香脆蔬菜片",
    ];
    for (i, name) in smoke_names.iter().enumerate() {
        let tier = i as f64;
        list.push(WorkshopRecipeDef {
            id: format!("ws_smoke_{:02}", i + 1),
            name: (*name).to_string(),
            workshop: WorkshopKind::Smokehouse,
            cycle_secs: 50.0 + tier * 25.0,
            raw_craft_cost: 3.0 + (tier * 0.5).floor(),
            base_silver_price: 55 + (i as u64) * 22,
            oil_cake_return: 0.0,
        });
    }

    list
}

pub fn cached_workshop_recipes() -> &'static [WorkshopRecipeDef] {
    static CACHE: OnceLock<Vec<WorkshopRecipeDef>> = OnceLock::new();
    CACHE.get_or_init(default_workshop_recipes)
}

pub fn find_workshop_recipe(id: &str) -> Option<WorkshopRecipeDef> {
    cached_workshop_recipes().iter().find(|r| r.id == id).cloned()
}

/// Advances powered workshop queues (1 worker per active queue), produces goods with Normal/Fine/Perfect
/// quality rolls, and returns OilPress oil cake directly into `raw_feed_pool`.
pub fn advance_workshops(
    state: &mut WorkshopsState,
    goods: &mut HashMap<String, u64>,
    raw_craft_pool: &mut f64,
    raw_feed_pool: &mut f64,
    silver_coins: &mut f64,
    workshops_workers: u32,
    focus_energy: f64,
    focus_speed_mult: f64,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Vec<String> {
    if dt_secs <= 0.0 || workshops_workers == 0 {
        return Vec::new();
    }
    state.ensure_buildings();
    let recipes = cached_workshop_recipes();
    let mut events = Vec::new();
    let mut remaining_workers = workshops_workers as usize;

    let focus_quality_bonus = if focus_energy >= 70.0 {
        25
    } else if focus_energy >= 30.0 {
        10
    } else {
        0
    };

    for building in &mut state.buildings {
        let mastery_speed = 1.0 + (building.mastery_level as f64) * 0.02;
        for q in &mut building.queues {
            if remaining_workers == 0 {
                break;
            }
            if !q.loop_enabled && q.progress_secs == 0.0 {
                continue;
            }
            remaining_workers -= 1;

            let Some(recipe) = recipes.iter().find(|r| r.id == q.recipe_id) else {
                continue;
            };

            let supply_need = recipe.raw_craft_cost * (dt_secs / 60.0);
            let supply_mult = if *raw_craft_pool >= supply_need {
                *raw_craft_pool -= supply_need;
                1.0
            } else if *silver_coins >= supply_need * 2.0 {
                *silver_coins -= supply_need * 2.0;
                1.0
            } else {
                0.85
            };

            q.progress_secs += dt_secs * focus_speed_mult * mastery_speed * supply_mult;
            if q.progress_secs >= recipe.cycle_secs {
                let cycles = (q.progress_secs / recipe.cycle_secs).floor() as u64;
                if q.loop_enabled {
                    q.progress_secs %= recipe.cycle_secs;
                } else {
                    q.progress_secs = 0.0;
                }

                if cycles > 8 {
                    let mut total_qty = cycles;
                    if state.overdrive_crit_ready {
                        state.overdrive_crit_ready = false;
                        state.perfect_batches += 1;
                        total_qty += 2;
                        events.push(format!("匠心超频触发【{}】完美品质 ×3 暴击！", recipe.name));
                    }
                    let perfect_cnt = (cycles / 10).max(1);
                    let fine_cnt = (cycles / 5).max(1);
                    state.perfect_batches = state.perfect_batches.saturating_add(perfect_cnt);
                    state.fine_batches = state.fine_batches.saturating_add(fine_cnt);
                    total_qty = total_qty
                        .saturating_add(perfect_cnt.saturating_mul(2))
                        .saturating_add(fine_cnt);
                    let entry = goods.entry(recipe.id.clone()).or_insert(0);
                    *entry = entry.saturating_add(total_qty);
                    state.total_batches = state.total_batches.saturating_add(cycles);
                    building.mastery_xp += 10.0 * (cycles as f64);
                    while building.mastery_level < 99
                        && building.mastery_xp >= 100.0 * ((building.mastery_level + 1) as f64)
                    {
                        building.mastery_level += 1;
                    }
                    if recipe.oil_cake_return > 0.0 {
                        let cake = recipe.oil_cake_return * (cycles as f64);
                        *raw_feed_pool = (*raw_feed_pool + cake).min(1_000_000.0);
                        state.total_oil_cake_returned += cake;
                    }
                } else {
                    for _ in 0..cycles {
                        let mut qty = 1_u64;
                        if state.overdrive_crit_ready {
                            state.overdrive_crit_ready = false;
                            state.perfect_batches += 1;
                            qty = 3;
                            events.push(format!("匠心超频触发【{}】完美品质 ×3 暴击！", recipe.name));
                        } else {
                            let roll = rng.next_u32() % 100;
                            let perfect_chance = (5 + focus_quality_bonus / 2 + (building.mastery_level / 2)).min(45);
                            let fine_chance = (15 + focus_quality_bonus + building.mastery_level).min(75);
                            if roll < perfect_chance {
                                state.perfect_batches += 1;
                                qty = 3;
                            } else if roll < fine_chance {
                                state.fine_batches += 1;
                                qty = 2;
                            }
                        }
                        *goods.entry(recipe.id.clone()).or_insert(0) += qty;
                        state.total_batches += 1;
                        building.mastery_xp += 10.0;
                        if building.mastery_xp >= 100.0 * ((building.mastery_level + 1) as f64) {
                            building.mastery_level += 1;
                        }
                        if recipe.oil_cake_return > 0.0 {
                            *raw_feed_pool = (*raw_feed_pool + recipe.oil_cake_return).min(1_000_000.0);
                            state.total_oil_cake_returned += recipe.oil_cake_return;
                        }
                    }
                }
            }
        }
    }

    events
}
