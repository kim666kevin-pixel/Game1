use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const DEFAULT_WAREHOUSE_CAPACITY: u64 = 200;
pub const WAREHOUSE_UPGRADE_STEP: u64 = 200;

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
}

impl Default for InventoryState {
    fn default() -> Self {
        Self {
            items: HashMap::new(),
            capacity: DEFAULT_WAREHOUSE_CAPACITY,
            upgrade_level: 0,
            auto_sell: false,
            total_sold_count: 0,
        }
    }
}

impl InventoryState {
    pub fn used_count(&self) -> u64 {
        self.items.values().map(|e| e.quantity).sum()
    }

    pub fn upgrade_cost(&self) -> u64 {
        500u64.saturating_mul(1u64 << self.upgrade_level.min(12))
    }

    /// Stores up to remaining capacity unless `auto_sell` is enabled; returns `(stored, overflow)`.
    pub fn add_item(&mut self, item_id: &str, amount: u64) -> (u64, u64) {
        if amount == 0 {
            return (0, 0);
        }
        if self.auto_sell {
            return (0, amount);
        }
        let used = self.used_count();
        let free = self.capacity.saturating_sub(used);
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
pub struct InventoryItemViewDto {
    pub item_id: String,
    pub name: String,
    pub category: ItemCategory,
    pub category_label: String,
    pub quantity: u64,
    pub unit_price: f64,
    pub total_value: u64,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryPanelDto {
    pub used_count: u64,
    pub capacity: u64,
    pub upgrade_level: u32,
    pub upgrade_cost: u64,
    pub auto_sell: bool,
    pub total_value_display: String,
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
}
