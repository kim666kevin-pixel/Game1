use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::wilderness_shipping_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ShippingState {
    pub owned_ships: Vec<String>,
    pub active_routes: Vec<String>,
    pub fishing_progress_secs: f64,
    pub total_catches: u64,
    pub antiques_salvaged: u64,
    pub pending_fish: HashMap<String, u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3ShipViewDto {
    pub id: String,
    pub name: String,
    pub cost_town_coins: f64,
    pub crew_needed: u32,
    pub morale_bonus: f64,
    pub owned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3RouteViewDto {
    pub id: String,
    pub name: String,
    pub map_id: String,
    pub required_ship_id: String,
    pub crew_needed: u32,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3ShippingPanelDto {
    pub owned_ships: Vec<String>,
    pub active_routes: Vec<String>,
    pub active_route_map_ids: Vec<String>,
    pub pleasure_boat_morale_bonus: f64,
    pub total_catches: u64,
    pub antiques_salvaged: u64,
    pub pending_fish_count: u64,
    pub ships: Vec<Era3ShipViewDto>,
    pub routes: Vec<Era3RouteViewDto>,
}

impl ShippingState {
    pub fn build_ship_cost(&self, ship_id: &str) -> Result<f64, String> {
        let def = wilderness_shipping_catalog()
            .ships
            .iter()
            .find(|s| s.id == ship_id)
            .ok_or_else(|| format!("未知船只：{ship_id}"))?;
        if self.owned_ships.iter().any(|s| s == ship_id) {
            return Err(format!("已拥有船只「{}」", def.name));
        }
        Ok(def.cost_town_coins)
    }

    pub fn add_ship(&mut self, ship_id: &str) {
        if !self.owned_ships.iter().any(|s| s == ship_id) {
            self.owned_ships.push(ship_id.to_string());
        }
    }

    pub fn toggle_route(&mut self, route_id: &str, available_crew: u32) -> Result<bool, String> {
        let def = wilderness_shipping_catalog()
            .routes
            .iter()
            .find(|r| r.id == route_id)
            .ok_or_else(|| format!("未知内河航线：{route_id}"))?;
        if let Some(pos) = self.active_routes.iter().position(|r| r == route_id) {
            self.active_routes.remove(pos);
            return Ok(false);
        }
        if !self.owned_ships.iter().any(|s| s == &def.required_ship_id) {
            return Err(format!(
                "开通「{}」需先建造船只「{}」",
                def.name, def.required_ship_id
            ));
        }
        if available_crew < def.crew_needed {
            return Err(format!(
                "开通「{}」需至少 {} 名内河船员/渔夫",
                def.name, def.crew_needed
            ));
        }
        self.active_routes.push(route_id.to_string());
        Ok(true)
    }

    pub fn active_route_map_ids(&self) -> Vec<String> {
        let cat = wilderness_shipping_catalog();
        self.active_routes
            .iter()
            .filter_map(|rid| cat.routes.iter().find(|r| &r.id == rid))
            .map(|r| r.map_id.clone())
            .collect()
    }

    pub fn pleasure_boat_morale_bonus(&self) -> f64 {
        let cat = wilderness_shipping_catalog();
        cat.ships
            .iter()
            .filter(|s| self.owned_ships.iter().any(|o| o == &s.id))
            .map(|s| s.morale_bonus)
            .sum()
    }

    /// Deep-river fishing & sunken antique salvage every 180s; returns clue_river drops.
    pub fn step(&mut self, dt_secs: f64, river_fishers: u32, speed_mult: f64) -> u64 {
        if dt_secs <= 0.0 || river_fishers == 0 || self.owned_ships.is_empty() {
            return 0;
        }
        let ship_mult = 1.0 + (self.owned_ships.len() as f64) * 0.15;
        let worker_mult = 1.0 + (river_fishers as f64) * 0.25;
        self.fishing_progress_secs += dt_secs * ship_mult * worker_mult * speed_mult.max(0.1);
        let catches = (self.fishing_progress_secs / 180.0).floor() as u64;
        if catches == 0 {
            return 0;
        }
        self.fishing_progress_secs -= (catches as f64) * 180.0;
        let prev = self.total_catches;
        self.total_catches += catches;

        let fish_cat = &wilderness_shipping_catalog().river_fish;
        if !fish_cat.is_empty() {
            let start_idx = (prev as usize) % fish_cat.len();
            let fish = &fish_cat[start_idx];
            *self.pending_fish.entry(fish.id.clone()).or_insert(0) += catches;
            if fish.is_antique {
                self.antiques_salvaged += catches;
            }
        }
        (self.total_catches / 6).saturating_sub(prev / 6)
    }

    pub fn collect_all_pending(&mut self) -> HashMap<String, u64> {
        self.pending_fish.drain().collect()
    }

    pub fn panel_dto(&self) -> Era3ShippingPanelDto {
        let cat = wilderness_shipping_catalog();
        let ships = cat
            .ships
            .iter()
            .map(|s| Era3ShipViewDto {
                id: s.id.clone(),
                name: s.name.clone(),
                cost_town_coins: s.cost_town_coins,
                crew_needed: s.crew_needed,
                morale_bonus: s.morale_bonus,
                owned: self.owned_ships.iter().any(|o| o == &s.id),
            })
            .collect();
        let routes = cat
            .routes
            .iter()
            .map(|r| Era3RouteViewDto {
                id: r.id.clone(),
                name: r.name.clone(),
                map_id: r.map_id.clone(),
                required_ship_id: r.required_ship_id.clone(),
                crew_needed: r.crew_needed,
                active: self.active_routes.iter().any(|a| a == &r.id),
            })
            .collect();
        Era3ShippingPanelDto {
            owned_ships: self.owned_ships.clone(),
            active_routes: self.active_routes.clone(),
            active_route_map_ids: self.active_route_map_ids(),
            pleasure_boat_morale_bonus: self.pleasure_boat_morale_bonus(),
            total_catches: self.total_catches,
            antiques_salvaged: self.antiques_salvaged,
            pending_fish_count: self.pending_fish.values().copied().sum(),
            ships,
            routes,
        }
    }
}
