use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::guilds_specialists_combat_catalog;

pub const GUILD_LEVEL_REP_THRESHOLDS: [u64; 10] =
    [0, 100, 300, 700, 1_500, 3_000, 6_000, 12_000, 22_000, 40_000];
pub const ORDER_REFRESH_SECS: f64 = 3_600.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildRuntime {
    pub rep: u64,
    pub level: u8,
    pub completed_orders: u64,
}

impl Default for GuildRuntime {
    fn default() -> Self {
        Self {
            rep: 0,
            level: 1,
            completed_orders: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GuildOrderInstance {
    pub order_id: String,
    pub guild_id: String,
    pub title: String,
    pub item_id: String,
    pub required_qty: u64,
    pub reward_guild_gold: f64,
    pub reward_rep: u64,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildsState {
    pub guilds: HashMap<String, GuildRuntime>,
    pub unlocked_master_recipes: Vec<String>,
    pub active_orders: Vec<GuildOrderInstance>,
    pub order_epoch: u64,
    pub refresh_timer_secs: f64,
    pub total_orders_completed: u64,
    pub total_master_crafts: u64,
}

impl Default for GuildsState {
    fn default() -> Self {
        Self {
            guilds: HashMap::new(),
            unlocked_master_recipes: Vec::new(),
            active_orders: Vec::new(),
            order_epoch: 1,
            refresh_timer_secs: 0.0,
            total_orders_completed: 0,
            total_master_crafts: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4GuildDto {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub level: u8,
    pub rep: u64,
    pub next_level_rep: Option<u64>,
    pub completed_orders: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4MasterRecipeDto {
    pub id: String,
    pub guild_id: String,
    pub name: String,
    pub required_guild_level: u8,
    pub base_value: f64,
    pub cross_era_tag: Option<String>,
    pub unlocked: bool,
    pub unlock_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4GuildsPanelDto {
    pub total_orders_completed: u64,
    pub total_master_crafts: u64,
    pub refresh_remaining_secs: u32,
    pub average_guild_level: f64,
    pub guilds: Vec<Era4GuildDto>,
    pub active_orders: Vec<GuildOrderInstance>,
    pub master_recipes: Vec<Era4MasterRecipeDto>,
}

const ORDER_ITEMS: [(&str, &str); 6] = [
    ("steam_fertilizer", "化肥增产配额"),
    ("steam_foundry", "精钢铸件配额"),
    ("steam_cannery", "军需罐头配额"),
    ("steam_weaving", "高支织布配额"),
    ("steam_glassworks", "光学玻璃配额"),
    ("steam_paper_mill", "活字用纸配额"),
];

impl GuildsState {
    pub fn level_for_rep(rep: u64) -> u8 {
        let mut lv = 1u8;
        for (idx, th) in GUILD_LEVEL_REP_THRESHOLDS.iter().enumerate() {
            if rep >= *th {
                lv = (idx + 1) as u8;
            }
        }
        lv.min(10)
    }

    pub fn ensure_initialized(&mut self) {
        let cat = guilds_specialists_combat_catalog();
        for g in &cat.guilds {
            self.guilds.entry(g.id.clone()).or_default();
        }
        if self.active_orders.is_empty() {
            self.generate_orders_for_epoch();
        }
    }

    fn generate_orders_for_epoch(&mut self) {
        let cat = guilds_specialists_combat_catalog();
        self.active_orders.clear();
        for (idx, g) in cat.guilds.iter().enumerate() {
            let variant = (self.order_epoch + idx as u64) % 20 + 1;
            let (item_id, label) = ORDER_ITEMS[(idx + (self.order_epoch as usize)) % ORDER_ITEMS.len()];
            let lv = self.guilds.get(&g.id).map(|r| r.level).unwrap_or(1) as u64;
            let qty = 3 + ((variant + lv) % 6);
            let reward_gold = 12_000.0 * (qty as f64) * (1.0 + (lv as f64) * 0.25);
            let reward_rep = 80 + variant * 10 + lv * 25;
            self.active_orders.push(GuildOrderInstance {
                order_id: format!("ord_{}_e{}_{}", g.id, self.order_epoch, variant),
                guild_id: g.id.clone(),
                title: format!("{} · {}（第{}批）", g.name, label, variant),
                item_id: item_id.to_string(),
                required_qty: qty,
                reward_guild_gold: reward_gold,
                reward_rep,
                completed: false,
            });
        }
    }

    pub fn refresh_orders(&mut self) {
        self.ensure_initialized();
        self.order_epoch += 1;
        self.refresh_timer_secs = 0.0;
        self.generate_orders_for_epoch();
    }

    pub fn guilds_at_least_level(&self, min_lv: u8) -> usize {
        self.guilds.values().filter(|g| g.level >= min_lv).count()
    }

    pub fn average_guild_level(&self) -> f64 {
        let count = guilds_specialists_combat_catalog().guilds.len().max(1);
        let sum: u64 = guilds_specialists_combat_catalog()
            .guilds
            .iter()
            .map(|g| self.guilds.get(&g.id).map(|r| r.level as u64).unwrap_or(1))
            .sum();
        (sum as f64) / (count as f64)
    }

    pub fn fulfill_order(
        &mut self,
        order_id: &str,
        goods: &mut HashMap<String, u64>,
    ) -> Result<(f64, u64, u8), String> {
        self.ensure_initialized();
        let ord = self
            .active_orders
            .iter_mut()
            .find(|o| o.order_id == order_id)
            .ok_or_else(|| format!("未找到行会委托：{order_id}"))?;
        if ord.completed {
            return Err("该行会委托已交付".to_string());
        }
        let avail = goods.get(&ord.item_id).copied().unwrap_or(0);
        if avail < ord.required_qty {
            return Err(format!(
                "交付「{}」需要 {} {}（当前库存 {}）",
                ord.title, ord.required_qty, ord.item_id, avail
            ));
        }
        if let Some(entry) = goods.get_mut(&ord.item_id) {
            *entry -= ord.required_qty;
            if *entry == 0 {
                goods.remove(&ord.item_id);
            }
        }
        ord.completed = true;
        let reward_gold = ord.reward_guild_gold;
        let reward_rep = ord.reward_rep;
        let guild_id = ord.guild_id.clone();

        let g_rt = self.guilds.entry(guild_id).or_default();
        g_rt.rep += reward_rep;
        g_rt.level = Self::level_for_rep(g_rt.rep);
        g_rt.completed_orders += 1;
        self.total_orders_completed += 1;

        Ok((reward_gold, reward_rep, g_rt.level))
    }

    pub fn master_recipe_unlock_cost(required_lv: u8) -> f64 {
        25_000.0 * (required_lv as f64)
    }

    pub fn validate_unlock_master_recipe(&mut self, recipe_id: &str) -> Result<(String, f64), String> {
        self.ensure_initialized();
        let def = guilds_specialists_combat_catalog()
            .master_recipes
            .iter()
            .find(|r| r.id == recipe_id)
            .ok_or_else(|| format!("未知大师秘方：{recipe_id}"))?;
        if self.unlocked_master_recipes.iter().any(|id| id == recipe_id) {
            return Err(format!("大师秘方「{}」已兑换", def.name));
        }
        let guild_lv = self
            .guilds
            .get(&def.guild_id)
            .map(|g| g.level)
            .unwrap_or(1);
        if guild_lv < def.required_guild_level {
            return Err(format!(
                "兑换「{}」需对应行会声望达 {} 级（当前 {} 级）",
                def.name, def.required_guild_level, guild_lv
            ));
        }
        Ok((
            def.name.clone(),
            Self::master_recipe_unlock_cost(def.required_guild_level),
        ))
    }

    pub fn commit_unlock_master_recipe(&mut self, recipe_id: &str) {
        if !self.unlocked_master_recipes.iter().any(|id| id == recipe_id) {
            self.unlocked_master_recipes.push(recipe_id.to_string());
        }
    }

    pub fn craft_master_recipe(
        &mut self,
        recipe_id: &str,
        goods: &mut HashMap<String, u64>,
        era2_vintage_available: bool,
    ) -> Result<(String, f64), String> {
        let def = guilds_specialists_combat_catalog()
            .master_recipes
            .iter()
            .find(|r| r.id == recipe_id)
            .ok_or_else(|| format!("未知大师秘方：{recipe_id}"))?;
        if !self.unlocked_master_recipes.iter().any(|id| id == recipe_id) {
            return Err(format!("请先在行会兑换秘方「{}」", def.name));
        }
        *goods.entry(def.id.clone()).or_insert(0) += 1;
        self.total_master_crafts += 1;
        let mult = if def.cross_era_tag.is_some() && era2_vintage_available {
            1.5
        } else {
            1.0
        };
        Ok((def.name.clone(), def.base_value * mult))
    }

    pub fn step(&mut self, dt_secs: f64) {
        if dt_secs <= 0.0 {
            return;
        }
        self.ensure_initialized();
        self.refresh_timer_secs += dt_secs;
        while self.refresh_timer_secs >= ORDER_REFRESH_SECS {
            self.refresh_timer_secs -= ORDER_REFRESH_SECS;
            self.refresh_orders();
            for g in self.guilds.values_mut() {
                g.rep = g.rep.saturating_add(15);
                g.level = Self::level_for_rep(g.rep);
            }
        }
    }

    pub fn panel_dto(&self) -> Era4GuildsPanelDto {
        let cat = guilds_specialists_combat_catalog();
        let guilds = cat
            .guilds
            .iter()
            .map(|g| {
                let rt = self.guilds.get(&g.id);
                let lv = rt.map(|r| r.level).unwrap_or(1);
                let next_rep = GUILD_LEVEL_REP_THRESHOLDS.get(lv as usize).copied();
                Era4GuildDto {
                    id: g.id.clone(),
                    name: g.name.clone(),
                    domain: g.domain.clone(),
                    level: lv,
                    rep: rt.map(|r| r.rep).unwrap_or(0),
                    next_level_rep: next_rep,
                    completed_orders: rt.map(|r| r.completed_orders).unwrap_or(0),
                }
            })
            .collect();

        let master_recipes = cat
            .master_recipes
            .iter()
            .map(|r| Era4MasterRecipeDto {
                id: r.id.clone(),
                guild_id: r.guild_id.clone(),
                name: r.name.clone(),
                required_guild_level: r.required_guild_level,
                base_value: r.base_value,
                cross_era_tag: r.cross_era_tag.clone(),
                unlocked: self.unlocked_master_recipes.iter().any(|id| id == &r.id),
                unlock_cost: Self::master_recipe_unlock_cost(r.required_guild_level),
            })
            .collect();

        Era4GuildsPanelDto {
            total_orders_completed: self.total_orders_completed,
            total_master_crafts: self.total_master_crafts,
            refresh_remaining_secs: (ORDER_REFRESH_SECS - self.refresh_timer_secs)
                .max(0.0)
                .ceil() as u32,
            average_guild_level: self.average_guild_level(),
            guilds,
            active_orders: self.active_orders.clone(),
            master_recipes,
        }
    }
}
