use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{steam_luxury_chains_catalog, trade_bank_print_catalog};

pub const QUOTE_REFRESH_SECS: f64 = 900.0;
pub const SLUGGISH_THRESHOLD_PCT: u32 = 60;
pub const AUTO_LOCK_RESERVE_QTY: u64 = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CityStateRuntime {
    pub unlocked: bool,
    pub affinity: u32,
    pub price_index_pct: u32,
    pub unlocked_tech_ids: Vec<String>,
}

impl Default for CityStateRuntime {
    fn default() -> Self {
        Self {
            unlocked: false,
            affinity: 0,
            price_index_pct: 100,
            unlocked_tech_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CaravanRuntime {
    pub owned: bool,
    pub origin_city_id: String,
    pub target_city_id: String,
    pub active: bool,
    pub insured: bool,
    pub progress_secs: f64,
    pub completed_trips: u64,
    pub pending_gold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TradeState {
    pub auto_lock_orders: bool,
    pub saturation_by_good: HashMap<String, u32>,
    pub market_quote_timer_secs: f64,
    pub quote_epoch: u64,
    pub cities: HashMap<String, CityStateRuntime>,
    pub caravans: HashMap<String, CaravanRuntime>,
    pub total_arbitrage_trips: u64,
    pub insurance_claims_count: u64,
}

impl Default for TradeState {
    fn default() -> Self {
        Self {
            auto_lock_orders: true,
            saturation_by_good: HashMap::new(),
            market_quote_timer_secs: 0.0,
            quote_epoch: 1,
            cities: HashMap::new(),
            caravans: HashMap::new(),
            total_arbitrage_trips: 0,
            insurance_claims_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4WarehouseItemDto {
    pub item_id: String,
    pub name: String,
    pub category: String,
    pub quantity: u64,
    pub unit_value: f64,
    pub saturation_pct: u32,
    pub sluggish: bool,
    pub locked_qty: u64,
    pub sellable_qty: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CityStateDto {
    pub id: String,
    pub name: String,
    pub exports: Vec<String>,
    pub imports: Vec<String>,
    pub base_travel_secs: u32,
    pub unlock_order: u8,
    pub unlock_cost: f64,
    pub unlocked: bool,
    pub affinity: u32,
    pub price_index_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CaravanDto {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub capacity: u32,
    pub speed_mult: f64,
    pub cost_guild_gold: f64,
    pub crew_needed: u32,
    pub owned: bool,
    pub active: bool,
    pub insured: bool,
    pub origin_city_id: String,
    pub target_city_id: String,
    pub progress_pct: f64,
    pub completed_trips: u64,
    pub pending_gold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CityTechDto {
    pub id: String,
    pub city_id: String,
    pub name: String,
    pub required_affinity: u32,
    pub effect_key: String,
    pub effect_value: f64,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4TradePanelDto {
    pub auto_lock_orders: bool,
    pub quote_refresh_remaining_secs: u32,
    pub quote_epoch: u64,
    pub active_city_routes: usize,
    pub total_arbitrage_trips: u64,
    pub pending_caravan_gold: f64,
    pub overflow_sell_preview_gold: f64,
    pub warehouse_items: Vec<Era4WarehouseItemDto>,
    pub cities: Vec<Era4CityStateDto>,
    pub caravans: Vec<Era4CaravanDto>,
    pub city_techs: Vec<Era4CityTechDto>,
}

fn deterministic_quote_pct(epoch: u64, idx: usize) -> u32 {
    let mixed = epoch
        .wrapping_mul(6364136223846793005)
        .wrapping_add((idx as u64).wrapping_mul(1442695040888963407));
    70 + ((mixed >> 32) % 81) as u32
}

fn item_meta(item_id: &str) -> (String, String, f64) {
    if let Some(f) = steam_luxury_chains_catalog()
        .steam_factories
        .iter()
        .find(|f| f.id == item_id)
    {
        return (f.name.clone(), "蒸汽重工".to_string(), f.base_value);
    }
    if let Some(r) = steam_luxury_chains_catalog()
        .luxury_recipes
        .iter()
        .find(|r| r.id == item_id)
    {
        return (r.name.clone(), "精密奢品".to_string(), r.base_value);
    }
    (item_id.to_string(), "商埠特产".to_string(), 1_000.0)
}

impl TradeState {
    pub fn ensure_starter_cities(&mut self) {
        let cat = trade_bank_print_catalog();
        for (idx, city) in cat.city_states.iter().enumerate() {
            let entry = self.cities.entry(city.id.clone()).or_insert_with(|| {
                CityStateRuntime {
                    unlocked: city.unlock_order <= 2,
                    affinity: 0,
                    price_index_pct: deterministic_quote_pct(self.quote_epoch, idx),
                    unlocked_tech_ids: Vec::new(),
                }
            });
            if city.unlock_order <= 2 {
                entry.unlocked = true;
            }
        }
    }

    pub fn active_city_routes_count(&self) -> usize {
        self.cities.values().filter(|c| c.unlocked).count()
    }

    pub fn city_unlock_cost(unlock_order: u8) -> f64 {
        if unlock_order <= 2 {
            0.0
        } else {
            15_000.0 * (unlock_order as f64) * (unlock_order as f64)
        }
    }

    pub fn validate_unlock_city(&self, city_id: &str) -> Result<(String, f64), String> {
        let def = trade_bank_print_catalog()
            .city_states
            .iter()
            .find(|c| c.id == city_id)
            .ok_or_else(|| format!("未知城邦：{city_id}"))?;
        if self.cities.get(city_id).is_some_and(|c| c.unlocked) {
            return Err(format!("城邦「{}」商路已开通", def.name));
        }
        if def.unlock_order >= 5 && self.total_arbitrage_trips < 30 {
            return Err(format!(
                "开通远途城邦「{}」需先累计跨城套利 ≥ 30 趟（当前 {}/30）",
                def.name, self.total_arbitrage_trips
            ));
        }
        Ok((def.name.clone(), Self::city_unlock_cost(def.unlock_order)))
    }

    pub fn commit_unlock_city(&mut self, city_id: &str) {
        self.ensure_starter_cities();
        if let Some(c) = self.cities.get_mut(city_id) {
            c.unlocked = true;
        }
    }

    pub fn validate_buy_caravan(&self, caravan_id: &str) -> Result<(String, f64), String> {
        let def = trade_bank_print_catalog()
            .caravans
            .iter()
            .find(|c| c.id == caravan_id)
            .ok_or_else(|| format!("未知商队编制：{caravan_id}"))?;
        if self.caravans.get(caravan_id).is_some_and(|c| c.owned) {
            return Err(format!("商队「{}」已购置", def.name));
        }
        Ok((def.name.clone(), def.cost_guild_gold))
    }

    pub fn commit_buy_caravan(&mut self, caravan_id: &str) {
        self.caravans.insert(
            caravan_id.to_string(),
            CaravanRuntime {
                owned: true,
                origin_city_id: "salt_lake".to_string(),
                target_city_id: "anvil_fort".to_string(),
                active: false,
                insured: false,
                progress_secs: 0.0,
                completed_trips: 0,
                pending_gold: 0.0,
            },
        );
    }

    pub fn assign_caravan_route(
        &mut self,
        caravan_id: &str,
        origin_city_id: &str,
        target_city_id: &str,
        insured: bool,
    ) -> Result<String, String> {
        self.ensure_starter_cities();
        let def = trade_bank_print_catalog()
            .caravans
            .iter()
            .find(|c| c.id == caravan_id)
            .ok_or_else(|| format!("未知商队编制：{caravan_id}"))?;
        if origin_city_id == target_city_id {
            return Err("始发城邦与目标城邦不能相同".to_string());
        }
        if !self.cities.get(origin_city_id).is_some_and(|c| c.unlocked) {
            return Err(format!("始发城邦「{origin_city_id}」尚未开通"));
        }
        if !self.cities.get(target_city_id).is_some_and(|c| c.unlocked) {
            return Err(format!("目标城邦「{target_city_id}」尚未开通"));
        }
        let st = self
            .caravans
            .get_mut(caravan_id)
            .filter(|c| c.owned)
            .ok_or_else(|| format!("请先购置商队「{}」", def.name))?;
        st.origin_city_id = origin_city_id.to_string();
        st.target_city_id = target_city_id.to_string();
        st.insured = insured;
        st.active = true;
        Ok(def.name.clone())
    }

    pub fn unlock_city_tech(&mut self, tech_id: &str) -> Result<String, String> {
        self.ensure_starter_cities();
        let def = trade_bank_print_catalog()
            .city_techs
            .iter()
            .find(|t| t.id == tech_id)
            .ok_or_else(|| format!("未知城邦独门科技：{tech_id}"))?;
        let city = self
            .cities
            .get_mut(&def.city_id)
            .ok_or_else(|| format!("未知城邦：{}", def.city_id))?;
        if !city.unlocked {
            return Err("请先开通该城邦商路".to_string());
        }
        if city.unlocked_tech_ids.iter().any(|id| id == tech_id) {
            return Err(format!("城邦独门科技「{}」已解锁", def.name));
        }
        if city.affinity < def.required_affinity {
            return Err(format!(
                "解锁「{}」需该城邦好感度 ≥ {}（当前 {}）",
                def.name, def.required_affinity, city.affinity
            ));
        }
        city.unlocked_tech_ids.push(tech_id.to_string());
        Ok(def.name.clone())
    }

    pub fn city_trade_profit_multiplier(&self) -> f64 {
        let cat = trade_bank_print_catalog();
        let mut bonus = 0.0;
        for city in self.cities.values() {
            for tid in &city.unlocked_tech_ids {
                if let Some(def) = cat.city_techs.iter().find(|t| t.id == *tid) {
                    bonus += def.effect_value;
                }
            }
        }
        1.0 + bonus
    }

    pub fn sell_all_overflow(&mut self, goods: &mut HashMap<String, u64>) -> (u64, f64) {
        let mut total_qty = 0u64;
        let mut total_gold = 0.0;
        let mut keys: Vec<String> = goods.keys().cloned().collect();
        keys.sort();
        for item_id in keys {
            let qty = goods.get(&item_id).copied().unwrap_or(0);
            if qty == 0 {
                continue;
            }
            let sat = self
                .saturation_by_good
                .get(&item_id)
                .copied()
                .unwrap_or(100);
            if sat <= SLUGGISH_THRESHOLD_PCT {
                continue;
            }
            let locked = if self.auto_lock_orders {
                AUTO_LOCK_RESERVE_QTY
            } else {
                0
            };
            let sellable = qty.saturating_sub(locked);
            if sellable == 0 {
                continue;
            }
            let (_, _, unit_val) = item_meta(&item_id);
            let revenue = (sellable as f64) * unit_val * ((sat as f64) / 100.0);
            if let Some(entry) = goods.get_mut(&item_id) {
                *entry -= sellable;
                if *entry == 0 {
                    goods.remove(&item_id);
                }
            }
            let next_sat = sat.saturating_sub(10).max(30);
            self.saturation_by_good.insert(item_id, next_sat);
            total_qty += sellable;
            total_gold += revenue;
        }
        (total_qty, total_gold)
    }

    pub fn step(&mut self, dt_secs: f64, caravan_crew: u32, focus_energy: f64) {
        if dt_secs <= 0.0 {
            return;
        }
        self.ensure_starter_cities();
        self.market_quote_timer_secs += dt_secs;
        while self.market_quote_timer_secs >= QUOTE_REFRESH_SECS {
            self.market_quote_timer_secs -= QUOTE_REFRESH_SECS;
            self.quote_epoch += 1;
            let cat = trade_bank_print_catalog();
            for (idx, city) in cat.city_states.iter().enumerate() {
                if let Some(rt) = self.cities.get_mut(&city.id) {
                    rt.price_index_pct = deterministic_quote_pct(self.quote_epoch, idx);
                }
            }
        }

        // Recover warehouse saturation smoothly toward 100%.
        let sat_recover = (dt_secs / 60.0).floor() as u32;
        if sat_recover > 0 {
            for sat in self.saturation_by_good.values_mut() {
                *sat = (*sat + sat_recover).min(100);
            }
        }

        let cat = trade_bank_print_catalog();
        let profit_mult = self.city_trade_profit_multiplier();
        let crew_mult = 1.0 + (caravan_crew as f64) * 0.01;
        let focus_mult = if focus_energy >= 70.0 { 1.3 } else { 1.0 };

        for c_def in &cat.caravans {
            let Some(rt) = self.caravans.get_mut(&c_def.id) else {
                continue;
            };
            if !rt.owned || !rt.active {
                continue;
            }
            let target_travel = cat
                .city_states
                .iter()
                .find(|c| c.id == rt.target_city_id)
                .map(|c| c.base_travel_secs as f64)
                .unwrap_or(240.0)
                .max(30.0);
            let origin_pct = self
                .cities
                .get(&rt.origin_city_id)
                .map(|c| c.price_index_pct as f64)
                .unwrap_or(100.0);
            let target_pct = self
                .cities
                .get(&rt.target_city_id)
                .map(|c| c.price_index_pct as f64)
                .unwrap_or(115.0);
            let spread = (target_pct / origin_pct.max(50.0)).clamp(1.0, 2.2);

            rt.progress_secs += dt_secs * c_def.speed_mult * crew_mult * focus_mult;
            if rt.progress_secs >= target_travel {
                let trips = (rt.progress_secs / target_travel).floor() as u64;
                rt.progress_secs -= (trips as f64) * target_travel;
                let ins_mult = if rt.insured { 0.95 } else { 1.0 };
                let per_trip = (c_def.capacity as f64) * 45.0 * spread * profit_mult * ins_mult;
                rt.pending_gold += per_trip * (trips as f64);
                rt.completed_trips += trips;
                self.total_arbitrage_trips += trips;

                let aff_gain = (trips as u32).saturating_mul(5);
                if let Some(oc) = self.cities.get_mut(&rt.origin_city_id) {
                    oc.affinity = oc.affinity.saturating_add(aff_gain);
                }
                if let Some(tc) = self.cities.get_mut(&rt.target_city_id) {
                    tc.affinity = tc.affinity.saturating_add(aff_gain);
                }
            }
        }
    }

    pub fn instant_arbitrage_warp(&mut self) -> (usize, f64) {
        self.ensure_starter_cities();
        let cat = trade_bank_print_catalog();
        let profit_mult = self.city_trade_profit_multiplier();
        let mut count = 0usize;
        let mut gained = 0.0;
        for c_def in &cat.caravans {
            let Some(rt) = self.caravans.get_mut(&c_def.id) else {
                continue;
            };
            if !rt.owned || !rt.active {
                continue;
            }
            let per_trip = (c_def.capacity as f64) * 45.0 * 1.5 * profit_mult;
            rt.pending_gold += per_trip;
            rt.completed_trips += 1;
            self.total_arbitrage_trips += 1;
            count += 1;
            gained += per_trip;
            if let Some(oc) = self.cities.get_mut(&rt.origin_city_id) {
                oc.affinity = oc.affinity.saturating_add(5);
            }
            if let Some(tc) = self.cities.get_mut(&rt.target_city_id) {
                tc.affinity = tc.affinity.saturating_add(5);
            }
        }
        (count, gained)
    }

    pub fn collect_caravan_profits(&mut self) -> f64 {
        let mut total = 0.0;
        for rt in self.caravans.values_mut() {
            if rt.pending_gold > 0.0 {
                total += rt.pending_gold;
                rt.pending_gold = 0.0;
            }
        }
        total
    }

    pub fn panel_dto(&self, goods: &HashMap<String, u64>) -> Era4TradePanelDto {
        let cat = trade_bank_print_catalog();
        let mut keys: Vec<String> = goods.keys().cloned().collect();
        keys.sort();
        let mut overflow_preview = 0.0;
        let warehouse_items = keys
            .into_iter()
            .filter_map(|item_id| {
                let qty = goods.get(&item_id).copied().unwrap_or(0);
                if qty == 0 {
                    return None;
                }
                let (name, category, unit_value) = item_meta(&item_id);
                let sat = self
                    .saturation_by_good
                    .get(&item_id)
                    .copied()
                    .unwrap_or(100);
                let sluggish = sat <= SLUGGISH_THRESHOLD_PCT;
                let locked_qty = if self.auto_lock_orders {
                    AUTO_LOCK_RESERVE_QTY.min(qty)
                } else {
                    0
                };
                let sellable_qty = qty.saturating_sub(locked_qty);
                if !sluggish && sellable_qty > 0 {
                    overflow_preview += (sellable_qty as f64) * unit_value * ((sat as f64) / 100.0);
                }
                Some(Era4WarehouseItemDto {
                    item_id,
                    name,
                    category,
                    quantity: qty,
                    unit_value,
                    saturation_pct: sat,
                    sluggish,
                    locked_qty,
                    sellable_qty,
                })
            })
            .collect();

        let cities = cat
            .city_states
            .iter()
            .map(|c| {
                let rt = self.cities.get(&c.id);
                Era4CityStateDto {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    exports: c.exports.clone(),
                    imports: c.imports.clone(),
                    base_travel_secs: c.base_travel_secs,
                    unlock_order: c.unlock_order,
                    unlock_cost: Self::city_unlock_cost(c.unlock_order),
                    unlocked: rt.is_some_and(|r| r.unlocked) || c.unlock_order <= 2,
                    affinity: rt.map(|r| r.affinity).unwrap_or(0),
                    price_index_pct: rt.map(|r| r.price_index_pct).unwrap_or(100),
                }
            })
            .collect();

        let caravans = cat
            .caravans
            .iter()
            .map(|c| {
                let rt = self.caravans.get(&c.id);
                let target_travel = rt
                    .and_then(|r| {
                        cat.city_states
                            .iter()
                            .find(|cs| cs.id == r.target_city_id)
                            .map(|cs| cs.base_travel_secs as f64)
                    })
                    .unwrap_or(240.0)
                    .max(1.0);
                let progress_pct = rt
                    .filter(|r| r.active)
                    .map(|r| (r.progress_secs / target_travel * 100.0).clamp(0.0, 100.0))
                    .unwrap_or(0.0);
                Era4CaravanDto {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    tier: c.tier,
                    capacity: c.capacity,
                    speed_mult: c.speed_mult,
                    cost_guild_gold: c.cost_guild_gold,
                    crew_needed: c.crew_needed,
                    owned: rt.is_some_and(|r| r.owned),
                    active: rt.is_some_and(|r| r.active),
                    insured: rt.is_some_and(|r| r.insured),
                    origin_city_id: rt.map(|r| r.origin_city_id.clone()).unwrap_or_default(),
                    target_city_id: rt.map(|r| r.target_city_id.clone()).unwrap_or_default(),
                    progress_pct,
                    completed_trips: rt.map(|r| r.completed_trips).unwrap_or(0),
                    pending_gold: rt.map(|r| r.pending_gold).unwrap_or(0.0),
                }
            })
            .collect();

        let city_techs = cat
            .city_techs
            .iter()
            .map(|t| {
                let unlocked = self
                    .cities
                    .get(&t.city_id)
                    .is_some_and(|c| c.unlocked_tech_ids.iter().any(|id| id == &t.id));
                Era4CityTechDto {
                    id: t.id.clone(),
                    city_id: t.city_id.clone(),
                    name: t.name.clone(),
                    required_affinity: t.required_affinity,
                    effect_key: t.effect_key.clone(),
                    effect_value: t.effect_value,
                    unlocked,
                }
            })
            .collect();

        let pending_caravan_gold: f64 = self.caravans.values().map(|c| c.pending_gold).sum();

        Era4TradePanelDto {
            auto_lock_orders: self.auto_lock_orders,
            quote_refresh_remaining_secs: (QUOTE_REFRESH_SECS - self.market_quote_timer_secs)
                .max(0.0)
                .ceil() as u32,
            quote_epoch: self.quote_epoch,
            active_city_routes: self.active_city_routes_count(),
            total_arbitrage_trips: self.total_arbitrage_trips,
            pending_caravan_gold,
            overflow_sell_preview_gold: overflow_preview,
            warehouse_items,
            cities,
            caravans,
            city_techs,
        }
    }
}
