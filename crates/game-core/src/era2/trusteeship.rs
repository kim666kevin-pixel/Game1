use serde::{Deserialize, Serialize};

use crate::inventory::{InventoryState, ItemCategory};

pub const MANURE_INTERVAL_SECS: f64 = 600.0;
pub const MANURE_FERTILITY_LOCK: f64 = 100.0;
pub const MANURE_YIELD_MULTIPLIER: f64 = 1.30;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TrusteeshipState {
    pub feed_ratio_pct: u8,
    pub cellar_kitchen_ratio_pct: u8,
    pub market_sell_ratio_pct: u8,
    pub safety_stock_floor: u64,
    pub manure_accum_secs: f64,
    pub manure_buff_active: bool,
    pub raw_feed_supply_pool: f64,
    pub raw_craft_supply_pool: f64,
    pub silver_from_trusteeship_rate: f64,
    pub total_manure_cycles: u64,
}

impl Default for TrusteeshipState {
    fn default() -> Self {
        Self {
            feed_ratio_pct: 50,
            cellar_kitchen_ratio_pct: 30,
            market_sell_ratio_pct: 20,
            safety_stock_floor: 20,
            manure_accum_secs: 0.0,
            manure_buff_active: false,
            raw_feed_supply_pool: 0.0,
            raw_craft_supply_pool: 0.0,
            silver_from_trusteeship_rate: 0.0,
            total_manure_cycles: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrusteeshipPanelDto {
    pub feed_ratio_pct: u8,
    pub cellar_kitchen_ratio_pct: u8,
    pub market_sell_ratio_pct: u8,
    pub safety_stock_floor: u64,
    pub raw_feed_supply_pool: u64,
    pub raw_craft_supply_pool: u64,
    pub manure_buff_active: bool,
    pub manure_countdown_secs: u32,
    pub total_manure_cycles: u64,
    pub era1_plots_count: usize,
    pub silver_from_trusteeship_rate: f64,
    pub farm_manager_zero_cost: bool,
}

impl TrusteeshipState {
    pub fn set_ratios(&mut self, feed: u8, cellar: u8, market: u8) -> Result<(), String> {
        let sum = feed as u16 + cellar as u16 + market as u16;
        if sum != 100 {
            return Err(format!("三项配比之和必须为 100%（当前为 {sum}%）"));
        }
        self.feed_ratio_pct = feed;
        self.cellar_kitchen_ratio_pct = cellar;
        self.market_sell_ratio_pct = market;
        Ok(())
    }

    pub fn set_safety_floor(&mut self, floor: u64) {
        self.safety_stock_floor = floor.min(10_000);
    }
}

/// Routes Era 1 surplus inventory above safety floor to Era 2 supply pools & damped Silver Coin income,
/// and triggers periodic manure feedback every 600s when at least 1 Era 2 barn is active.
pub fn advance_trusteeship<F>(
    state: &mut TrusteeshipState,
    inventory: &mut InventoryState,
    resolve_meta: F,
    active_barn_count: usize,
    dt_secs: f64,
) -> (f64, bool)
where
    F: Fn(&str) -> Option<(ItemCategory, f64)>,
{
    if dt_secs <= 0.0 {
        return (0.0, false);
    }

    // 1. Route Era 1 surplus raw materials (crops, fish, forage) above safety_stock_floor
    let mut routed_units: f64 = 0.0;
    let mut market_copper_equiv: f64 = 0.0;
    let floor = state.safety_stock_floor;
    let take_fraction = (dt_secs / 60.0).clamp(0.0, 1.0);

    let keys: Vec<String> = inventory.items.keys().cloned().collect();
    for key in keys {
        let Some((cat, unit_price)) = resolve_meta(&key) else {
            continue;
        };
        if !matches!(
            cat,
            ItemCategory::Crop | ItemCategory::Fish | ItemCategory::Forage
        ) {
            continue;
        }
        if let Some(entry) = inventory.items.get_mut(&key) {
            if entry.locked {
                continue;
            }
            if entry.quantity > floor {
                let surplus = entry.quantity - floor;
                let take = ((surplus as f64) * 0.25 * take_fraction).floor() as u64;
                if take > 0 {
                    entry.quantity = entry.quantity.saturating_sub(take);
                    routed_units += take as f64;
                    market_copper_equiv += (take as f64) * unit_price.max(1.0);
                }
            }
        }
    }

    let mut silver_gained = 0.0;
    if routed_units > 0.0 {
        let feed_share = routed_units * (state.feed_ratio_pct as f64 / 100.0);
        let craft_share = routed_units * (state.cellar_kitchen_ratio_pct as f64 / 100.0);
        state.raw_feed_supply_pool = (state.raw_feed_supply_pool + feed_share).min(1_000_000.0);
        state.raw_craft_supply_pool = (state.raw_craft_supply_pool + craft_share).min(1_000_000.0);

        // Damped 1000:1 + 0.35x Era 2 liquidation coefficient so Era 2 workshops remain primary silver source
        let market_ratio = state.market_sell_ratio_pct as f64 / 100.0;
        silver_gained = (market_copper_equiv * market_ratio / 1000.0) * 0.35;
        state.silver_from_trusteeship_rate = silver_gained / dt_secs.max(1.0);
    } else {
        state.silver_from_trusteeship_rate *= 0.8;
    }

    // 2. Manure feedback every 10 minutes (600s) when livestock barns exist
    let mut manure_triggered = false;
    if active_barn_count > 0 {
        state.manure_accum_secs += dt_secs;
        if state.manure_accum_secs >= MANURE_INTERVAL_SECS {
            let cycles = (state.manure_accum_secs / MANURE_INTERVAL_SECS).floor() as u64;
            state.manure_accum_secs %= MANURE_INTERVAL_SECS;
            state.total_manure_cycles = state.total_manure_cycles.saturating_add(cycles);
            state.manure_buff_active = true;
            manure_triggered = true;
        }
    }

    (silver_gained, manure_triggered)
}
