use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const DEFAULT_WAREHOUSE_CAPACITY: u64 = 200;
pub const WAREHOUSE_UPGRADE_STEP: u64 = 200;
pub const MARKET_DEMAND_BASE: f64 = 100.0;
pub const SAPLING_RESTOCK_SECS: f64 = 1800.0;
pub const MAX_SAPLING_STOCK: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
    Crop,
    Fish,
    Forage,
    Curio,
}

impl ItemCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Crop => "农作物",
            Self::Fish => "渔获",
            Self::Forage => "山货草药",
            Self::Curio => "奇物",
        }
    }

    pub fn matches_filter(self, filter: &str) -> bool {
        match filter {
            "crop" => self == Self::Crop,
            "fish" => self == Self::Fish,
            "forage" => self == Self::Forage,
            "curio" => self == Self::Curio,
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InventoryEntry {
    pub quantity: u64,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InventoryState {
    pub items: HashMap<String, InventoryEntry>,
    pub capacity: u64,
    pub upgrade_level: u32,
    pub auto_sell: bool,
    pub total_sold_count: u64,
    pub sold_volume: HashMap<String, f64>,
    pub distinct_sold_this_term: Vec<String>,
    pub seeds: HashMap<String, u64>,
    pub sapling_restock_secs: f64,
    pub sapling_stock: u32,
}

impl Default for InventoryState {
    fn default() -> Self {
        let mut seeds = HashMap::new();
        seeds.insert("radish".to_string(), 10);
        seeds.insert("wheat".to_string(), 5);
        Self {
            items: HashMap::new(),
            capacity: DEFAULT_WAREHOUSE_CAPACITY,
            upgrade_level: 0,
            auto_sell: false,
            total_sold_count: 0,
            sold_volume: HashMap::new(),
            distinct_sold_this_term: Vec::new(),
            seeds,
            sapling_restock_secs: SAPLING_RESTOCK_SECS,
            sapling_stock: MAX_SAPLING_STOCK,
        }
    }
}

impl InventoryState {
    pub fn ensure_starter_seeds(&mut self) {
        let radish = self.seeds.entry("radish".to_string()).or_insert(0);
        if *radish == 0 {
            *radish = 5;
        }
    }

    pub fn seed_count(&self, crop_id: &str) -> u64 {
        self.seeds.get(crop_id).copied().unwrap_or(0)
    }

    pub fn add_seed(&mut self, crop_id: &str, qty: u64) {
        if qty == 0 {
            return;
        }
        let e = self.seeds.entry(crop_id.to_string()).or_insert(0);
        *e = e.saturating_add(qty);
    }

    pub fn consume_seed(&mut self, crop_id: &str) -> bool {
        self.ensure_starter_seeds();
        if let Some(cnt) = self.seeds.get_mut(crop_id) {
            if *cnt > 0 {
                *cnt -= 1;
                if crop_id == "radish" && *cnt == 0 {
                    *cnt = 5;
                }
                return true;
            }
        }
        false
    }

    pub fn advance_sapling_restock(&mut self, dt_secs: f64) {
        if self.sapling_stock >= MAX_SAPLING_STOCK {
            self.sapling_restock_secs = SAPLING_RESTOCK_SECS;
            return;
        }
        self.sapling_restock_secs -= dt_secs;
        while self.sapling_restock_secs <= 0.0 && self.sapling_stock < MAX_SAPLING_STOCK {
            self.sapling_stock = MAX_SAPLING_STOCK;
            self.sapling_restock_secs += SAPLING_RESTOCK_SECS;
        }
        if self.sapling_stock >= MAX_SAPLING_STOCK {
            self.sapling_restock_secs = SAPLING_RESTOCK_SECS;
        }
    }

    /// Returns stepped market price multiplier (1.0 -> 0.85 -> 0.70 -> 0.50 -> 0.30).
    pub fn saturation_multiplier(&self, item_id: &str, active: bool) -> f64 {
        if !active {
            return 1.0;
        }
        let ratio = self.sold_volume.get(item_id).copied().unwrap_or(0.0) / MARKET_DEMAND_BASE;
        if ratio <= 1.0 {
            1.0
        } else if ratio <= 2.0 {
            0.85
        } else if ratio <= 4.0 {
            0.70
        } else if ratio <= 8.0 {
            0.50
        } else {
            0.30
        }
    }

    pub fn record_sale(&mut self, item_id: &str, qty: u64, active: bool) {
        if qty == 0 || !active {
            return;
        }
        let entry = self.sold_volume.entry(item_id.to_string()).or_insert(0.0);
        *entry += qty as f64;
        if !self.distinct_sold_this_term.iter().any(|x| x == item_id) {
            self.distinct_sold_this_term.push(item_id.to_string());
            if self.distinct_sold_this_term.len() >= 3 {
                for (k, v) in &mut self.sold_volume {
                    if k != item_id {
                        *v *= 0.90;
                    }
                }
            }
        }
    }

    pub fn on_solar_term_change(&mut self, season_changed: bool) {
        let keep_factor = if season_changed { 0.60 } else { 0.80 };
        for v in self.sold_volume.values_mut() {
            *v *= keep_factor;
        }
        self.sold_volume.retain(|_, v| *v >= 1.0);
        self.distinct_sold_this_term.clear();
    }

    pub fn used_count(&self) -> u64 {
        self.items.values().map(|e| e.quantity).sum()
    }

    pub fn upgrade_cost(&self) -> u64 {
        500u64.saturating_mul(1u64 << self.upgrade_level.min(12))
    }

    pub fn effective_capacity(&self, cap_mult: f64) -> u64 {
        if !cap_mult.is_finite() || cap_mult <= 0.0 {
            return self.capacity;
        }
        ((self.capacity as f64) * cap_mult).round().max(1.0) as u64
    }

    /// Stores up to remaining capacity unless `auto_sell` is enabled; returns `(stored, overflow)`.
    pub fn add_item(&mut self, item_id: &str, amount: u64) -> (u64, u64) {
        self.add_item_with_cap_mult(item_id, amount, 1.0)
    }

    /// Stores up to remaining capacity scaled by `cap_mult`; returns `(stored, overflow)`.
    pub fn add_item_with_cap_mult(
        &mut self,
        item_id: &str,
        amount: u64,
        cap_mult: f64,
    ) -> (u64, u64) {
        if amount == 0 {
            return (0, 0);
        }
        if self.auto_sell {
            return (0, amount);
        }
        let used = self.used_count();
        let cap = self.effective_capacity(cap_mult);
        let free = cap.saturating_sub(used);
        let stored = amount.min(free);
        let overflow = amount - stored;
        if stored > 0 {
            let entry = self.items.entry(item_id.to_string()).or_default();
            entry.quantity = entry.quantity.saturating_add(stored);
        }
        (stored, overflow)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedStockViewDto {
    pub crop_id: String,
    pub name: String,
    pub count: u64,
    pub buy_cost_per_seed: u64,
    pub is_perennial: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItemViewDto {
    pub item_id: String,
    pub name: String,
    pub category: ItemCategory,
    pub category_label: String,
    pub quantity: u64,
    pub unit_price: f64,
    pub total_value: u64,
    pub locked: bool,
    pub price_mult_pct: u32,
    pub sluggish: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryPanelDto {
    pub used_count: u64,
    pub capacity: u64,
    pub upgrade_level: u32,
    pub upgrade_cost: u64,
    pub auto_sell: bool,
    pub total_value_display: String,
    pub saturation_active: bool,
    pub sapling_stock: u32,
    pub sapling_restock_secs: u32,
    pub seeds: Vec<SeedStockViewDto>,
    pub items: Vec<InventoryItemViewDto>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_overflow_and_auto_sell_work() {
        let mut inv = InventoryState::default();
        assert_eq!(inv.capacity, 200);
        assert_eq!(inv.upgrade_cost(), 500);

        let (stored, overflow) = inv.add_item("wheat", 150);
        assert_eq!((stored, overflow), (150, 0));

        let (stored2, overflow2) = inv.add_item("crucian", 80);
        assert_eq!((stored2, overflow2), (50, 30));
        assert_eq!(inv.used_count(), 200);

        inv.auto_sell = true;
        let (stored3, overflow3) = inv.add_item("radish", 20);
        assert_eq!((stored3, overflow3), (0, 20));
    }

    #[test]
    fn upgrade_cost_scales_exponentially() {
        let mut inv = InventoryState::default();
        assert_eq!(inv.upgrade_cost(), 500);
        inv.upgrade_level = 1;
        assert_eq!(inv.upgrade_cost(), 1000);
        inv.upgrade_level = 3;
        assert_eq!(inv.upgrade_cost(), 4000);
    }

    #[test]
    fn market_saturation_steps_down_and_recovers_on_variety_or_solar_change() {
        let mut inv = InventoryState::default();
        assert_eq!(inv.saturation_multiplier("wheat", false), 1.0);
        inv.record_sale("wheat", 250, true);
        assert!((inv.saturation_multiplier("wheat", true) - 0.70).abs() < 1e-6);

        inv.record_sale("wheat", 650, true);
        assert!((inv.saturation_multiplier("wheat", true) - 0.30).abs() < 1e-6);

        // Selling 3+ distinct categories accelerates recovery by 10%
        inv.record_sale("radish", 10, true);
        inv.record_sale("crucian", 10, true);
        let before = inv.sold_volume["wheat"];
        inv.record_sale("soybean", 10, true);
        assert!(inv.sold_volume["wheat"] < before);

        inv.on_solar_term_change(true);
        assert!(inv.sold_volume["wheat"] < before * 0.65);

        // Free radish seed fallback prevents soft-lock
        inv.seeds.insert("radish".into(), 0);
        inv.ensure_starter_seeds();
        assert_eq!(inv.seed_count("radish"), 5);
    }
}
