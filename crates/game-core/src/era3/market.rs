use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::{
    market_tavern_clinic_catalog, metallurgy_hydro_catalog, wilderness_shipping_catalog,
};

const MARKET_INTERVAL_SECS: f64 = 1_800.0;
const AUTO_LOCK_RESERVE_QTY: u64 = 10;

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MarketState {
    #[serde(default = "default_true")]
    pub warehouse_auto_lock: bool,
    pub sales_count: HashMap<String, u32>,
    pub market_cycle_secs: f64,
    pub market_rotation_idx: u32,
    pub active_merchant_ids: Vec<String>,
    pub merchant_affinity: HashMap<String, u32>,
    pub boxes_opened: u64,
    pub auto_buy_threshold_pct: u8,
}

impl Default for MarketState {
    fn default() -> Self {
        Self {
            warehouse_auto_lock: true,
            sales_count: HashMap::new(),
            market_cycle_secs: 0.0,
            market_rotation_idx: 0,
            active_merchant_ids: Vec::new(),
            merchant_affinity: HashMap::new(),
            boxes_opened: 0,
            auto_buy_threshold_pct: 70,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3WarehouseItemDto {
    pub item_id: String,
    pub name: String,
    pub category: String,
    pub quantity: u64,
    pub unit_price: f64,
    pub saturation_pct: u32,
    pub locked_reserve: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3MerchantViewDto {
    pub id: String,
    pub name: String,
    pub unlock_tier: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3MysteryBoxViewDto {
    pub id: String,
    pub name: String,
    pub cost_town_coins: f64,
    pub unlock_tier: u8,
    pub clue_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3MarketPanelDto {
    pub warehouse_auto_lock: bool,
    pub total_items: u64,
    pub overflow_sell_town_coins: f64,
    pub items: Vec<Era3WarehouseItemDto>,
    pub active_merchant_ids: Vec<String>,
    pub active_merchants: Vec<Era3MerchantViewDto>,
    pub mystery_boxes: Vec<Era3MysteryBoxViewDto>,
    pub market_remaining_secs: u32,
    pub boxes_opened: u64,
    pub auto_buy_threshold_pct: u8,
}

pub fn era3_saturation_multiplier(sold_count: u32) -> f64 {
    match sold_count {
        0..=20 => 1.0,
        21..=60 => 0.85,
        61..=120 => 0.70,
        121..=250 => 0.50,
        _ => 0.30,
    }
}

impl MarketState {
    pub fn step(&mut self, dt_secs: f64, max_merchants_unlocked: u8) {
        if dt_secs <= 0.0 {
            return;
        }
        // Gradual saturation recovery
        let decay = (dt_secs / 60.0).floor() as u32;
        if decay > 0 {
            for v in self.sales_count.values_mut() {
                *v = v.saturating_sub(decay);
            }
        }
        self.market_cycle_secs += dt_secs;
        let rotations = (self.market_cycle_secs / MARKET_INTERVAL_SECS).floor() as u32;
        if rotations > 0 || (max_merchants_unlocked > 0 && self.active_merchant_ids.is_empty()) {
            self.market_cycle_secs %= MARKET_INTERVAL_SECS;
            self.market_rotation_idx = self.market_rotation_idx.wrapping_add(rotations.max(1));
            self.refresh_active_merchants(max_merchants_unlocked);
        }
    }

    pub fn refresh_active_merchants(&mut self, max_merchants_unlocked: u8) {
        let mkt = market_tavern_clinic_catalog();
        let eligible: Vec<String> = mkt
            .merchants
            .iter()
            .filter(|m| m.unlock_tier * 4 <= max_merchants_unlocked)
            .map(|m| m.id.clone())
            .collect();
        if eligible.is_empty() {
            self.active_merchant_ids.clear();
            return;
        }
        let take_cnt = eligible.len().min(3);
        let start = (self.market_rotation_idx as usize) % eligible.len();
        let mut chosen = Vec::with_capacity(take_cnt);
        for i in 0..take_cnt {
            chosen.push(eligible[(start + i) % eligible.len()].clone());
        }
        self.active_merchant_ids = chosen;
    }

    fn resolve_item_meta(item_id: &str) -> (String, String, f64) {
        let wild = wilderness_shipping_catalog();
        for map in &wild.maps {
            if let Some(r) = map.resources.iter().find(|r| r.id == item_id) {
                return (r.name.clone(), "野外矿木".to_string(), r.base_price);
            }
        }
        if let Some(fish) = wild.river_fish.iter().find(|f| f.id == item_id) {
            let cat = if fish.is_antique { "沉船古董" } else { "大河渔获" };
            return (fish.name.clone(), cat.to_string(), fish.base_price);
        }
        let met = metallurgy_hydro_catalog();
        if let Some(rec) = met.recipes.iter().find(|r| r.id == item_id) {
            return (rec.name.clone(), "冶金建材".to_string(), rec.base_value);
        }
        (item_id.to_string(), "其他物资".to_string(), 20.0)
    }

    pub fn build_warehouse_items(
        &self,
        goods: &HashMap<String, u64>,
    ) -> (Vec<Era3WarehouseItemDto>, f64) {
        let mut items: Vec<Era3WarehouseItemDto> = Vec::new();
        let mut overflow_coins = 0.0;
        for (id, &qty) in goods {
            if qty == 0 {
                continue;
            }
            let (name, category, base_price) = Self::resolve_item_meta(id);
            let sold = self.sales_count.get(id).copied().unwrap_or(0);
            let sat_mult = era3_saturation_multiplier(sold);
            let saturation_pct = (sat_mult * 100.0).round() as u32;
            let unit_price = (base_price * sat_mult).max(1.0);
            let locked_reserve = self.warehouse_auto_lock && qty <= AUTO_LOCK_RESERVE_QTY;
            let sellable = if saturation_pct <= 50 {
                0
            } else if self.warehouse_auto_lock {
                qty.saturating_sub(AUTO_LOCK_RESERVE_QTY)
            } else {
                qty
            };
            overflow_coins += (sellable as f64) * unit_price;
            items.push(Era3WarehouseItemDto {
                item_id: id.clone(),
                name,
                category,
                quantity: qty,
                unit_price,
                saturation_pct,
                locked_reserve,
            });
        }
        items.sort_by(|a, b| a.item_id.cmp(&b.item_id));
        (items, overflow_coins)
    }

    pub fn sell_all_overflow(&mut self, goods: &mut HashMap<String, u64>) -> (u64, f64) {
        let (items, _) = self.build_warehouse_items(goods);
        let mut total_qty = 0_u64;
        let mut total_coins = 0.0;
        for item in items {
            if item.saturation_pct <= 50 {
                continue;
            }
            let sellable = if self.warehouse_auto_lock {
                item.quantity.saturating_sub(AUTO_LOCK_RESERVE_QTY)
            } else {
                item.quantity
            };
            if sellable == 0 {
                continue;
            }
            if let Some(q) = goods.get_mut(&item.item_id) {
                *q = q.saturating_sub(sellable);
            }
            total_qty += sellable;
            total_coins += (sellable as f64) * item.unit_price;
            let sold = self.sales_count.entry(item.item_id).or_insert(0);
            *sold = sold.saturating_add(sellable.min(u32::MAX as u64) as u32);
        }
        goods.retain(|_, v| *v > 0);
        (total_qty, total_coins)
    }

    pub fn open_mystery_box(
        &mut self,
        box_id: &str,
        merchant_tier: u8,
    ) -> Result<(f64, String, u64, String), String> {
        let def = market_tavern_clinic_catalog()
            .mystery_boxes
            .iter()
            .find(|b| b.id == box_id)
            .ok_or_else(|| format!("未知奇货盲盒：{box_id}"))?;
        if def.unlock_tier > merchant_tier {
            return Err(format!(
                "开启「{}」需要游商阶位 {}（当前 {}）",
                def.name, def.unlock_tier, merchant_tier
            ));
        }
        self.boxes_opened += 1;
        // Deterministic reward item & clue
        let fish_idx = (self.boxes_opened as usize) % 8;
        let reward_item = format!("rfish_{:02}", 33 + fish_idx);
        Ok((def.cost_town_coins, reward_item, 1, def.clue_id.clone()))
    }

    pub fn panel_dto(&self, goods: &HashMap<String, u64>) -> Era3MarketPanelDto {
        let (items, overflow_sell_town_coins) = self.build_warehouse_items(goods);
        let total_items = items.iter().map(|i| i.quantity).sum();
        let market_remaining_secs = (MARKET_INTERVAL_SECS - self.market_cycle_secs)
            .max(0.0)
            .ceil() as u32;
        let mkt = market_tavern_clinic_catalog();
        let active_merchants = self
            .active_merchant_ids
            .iter()
            .filter_map(|id| mkt.merchants.iter().find(|m| &m.id == id))
            .map(|m| Era3MerchantViewDto {
                id: m.id.clone(),
                name: m.name.clone(),
                unlock_tier: m.unlock_tier,
            })
            .collect();
        let mystery_boxes = mkt
            .mystery_boxes
            .iter()
            .map(|b| Era3MysteryBoxViewDto {
                id: b.id.clone(),
                name: b.name.clone(),
                cost_town_coins: b.cost_town_coins,
                unlock_tier: b.unlock_tier,
                clue_id: b.clue_id.clone(),
            })
            .collect();
        Era3MarketPanelDto {
            warehouse_auto_lock: self.warehouse_auto_lock,
            total_items,
            overflow_sell_town_coins,
            items,
            active_merchant_ids: self.active_merchant_ids.clone(),
            active_merchants,
            mystery_boxes,
            market_remaining_secs,
            boxes_opened: self.boxes_opened,
            auto_buy_threshold_pct: self.auto_buy_threshold_pct,
        }
    }
}
