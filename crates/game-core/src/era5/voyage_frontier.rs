use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{
    voyage_frontier_catalog, E5ArmyUnitDef, E5FrontierTheaterDef, E5SeaDef, E5ShipDef,
};

pub const MAX_FLEETS: usize = 8;
pub const MAX_FRONTIER_STAGE: u32 = 100;
pub const STAGE_PUSH_BASE_SECS: f64 = 45.0;
pub const BARRAGE_OR_SURGE_ENERGY_COST: f64 = 35.0;
pub const ARMY_BARRAGE_DURATION_SECS: f64 = 1200.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveVoyageFleet {
    pub fleet_idx: usize,
    pub ship_id: String,
    pub sea_id: String,
    pub remaining_secs: f64,
    pub total_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VoyageFrontierState {
    pub owned_ships: HashMap<String, u32>,
    pub active_fleets: Vec<ActiveVoyageFleet>,
    pub discovered_islands: Vec<String>,
    pub completed_voyages: u64,
    pub pending_voyage_pounds: f64,
    pub ocean_relics_count: u64,

    pub army_units: HashMap<String, u32>,
    pub frontier_auto_push: bool,
    pub current_stage: u32,
    pub max_stage_cleared: u32,
    pub stage_progress_secs: f64,
    pub has_unification_emblem: bool,
    pub barrage_buff_secs: f64,
    pub pending_frontier_pounds: f64,
    pub retreats_healed_count: u64,
}

impl Default for VoyageFrontierState {
    fn default() -> Self {
        Self {
            owned_ships: HashMap::new(),
            active_fleets: Vec::new(),
            discovered_islands: Vec::new(),
            completed_voyages: 0,
            pending_voyage_pounds: 0.0,
            ocean_relics_count: 0,
            army_units: HashMap::new(),
            frontier_auto_push: true,
            current_stage: 1,
            max_stage_cleared: 0,
            stage_progress_secs: 0.0,
            has_unification_emblem: false,
            barrage_buff_secs: 0.0,
            pending_frontier_pounds: 0.0,
            retreats_healed_count: 0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct VoyageFrontierTickResult {
    pub completed_voyages: u64,
    pub discovered_islands: Vec<String>,
    pub stages_cleared: u32,
    pub consumed_boss_debuff: bool,
    pub unification_emblem_just_earned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5ShipViewDto {
    pub id: String,
    pub name: String,
    pub cost_pounds: f64,
    pub speed: f64,
    pub cargo: u32,
    pub power: u32,
    pub workforce_req: u32,
    pub owned_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5SeaViewDto {
    pub id: String,
    pub name: String,
    pub duration_secs: u64,
    pub min_power: u32,
    pub discovered_islands_in_sea: usize,
    pub total_islands_in_sea: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5OceanVoyagePanelDto {
    pub fleet_workforce: u32,
    pub active_fleets_count: usize,
    pub max_fleets: usize,
    pub discovered_islands_count: usize,
    pub total_islands_count: usize,
    pub completed_voyages: u64,
    pub ocean_relics_count: u64,
    pub pending_voyage_pounds: f64,
    pub ships: Vec<Era5ShipViewDto>,
    pub seas: Vec<Era5SeaViewDto>,
    pub active_fleets: Vec<ActiveVoyageFleet>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5ArmyUnitViewDto {
    pub id: String,
    pub name: String,
    pub cost_pounds: f64,
    pub attack: u32,
    pub defense: u32,
    pub workforce_req: u32,
    pub owned_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5FrontierPanelDto {
    pub army_workforce: u32,
    pub frontier_auto_push: bool,
    pub current_stage: u32,
    pub max_stage_cleared: u32,
    pub max_stage: u32,
    pub stage_progress_pct: f64,
    pub current_army_power: f64,
    pub required_stage_power: f64,
    pub boss_hp_debuff_active: bool,
    pub barrage_buff_secs: u32,
    pub has_unification_emblem: bool,
    pub pending_frontier_pounds: f64,
    pub retreats_healed_count: u64,
    pub active_theater_name: String,
    pub active_boss_name: String,
    pub units: Vec<Era5ArmyUnitViewDto>,
}

pub fn find_ship(id: &str) -> Option<&'static E5ShipDef> {
    voyage_frontier_catalog()
        .ships
        .iter()
        .find(|s| s.id == id)
}

pub fn find_sea(id: &str) -> Option<&'static E5SeaDef> {
    voyage_frontier_catalog()
        .seas
        .iter()
        .find(|s| s.id == id)
}

pub fn find_army_unit(id: &str) -> Option<&'static E5ArmyUnitDef> {
    voyage_frontier_catalog()
        .army_units
        .iter()
        .find(|u| u.id == id)
}

pub fn theater_for_stage(stage: u32) -> &'static E5FrontierTheaterDef {
    let cat = voyage_frontier_catalog();
    cat.frontier_theaters
        .iter()
        .find(|t| stage >= t.start_stage && stage <= t.end_stage)
        .unwrap_or_else(|| cat.frontier_theaters.last().expect("non-empty theaters"))
}

impl VoyageFrontierState {
    pub fn build_ship_cost(&self, ship_id: &str) -> Result<(String, f64), String> {
        let def = find_ship(ship_id)
            .ok_or_else(|| format!("未知远洋舰船：{ship_id}"))?;
        let owned = self.owned_ships.get(ship_id).copied().unwrap_or(0);
        let cost = (def.cost_pounds * 1.15_f64.powi(owned as i32)).round();
        Ok((def.name.clone(), cost))
    }

    pub fn commit_build_ship(&mut self, ship_id: &str) -> Result<String, String> {
        let def = find_ship(ship_id)
            .ok_or_else(|| format!("未知远洋舰船：{ship_id}"))?;
        *self.owned_ships.entry(ship_id.to_string()).or_insert(0) += 1;
        Ok(def.name.clone())
    }

    pub fn dispatch_fleet(
        &mut self,
        ship_id: &str,
        sea_id: &str,
        fleet_workforce: u32,
    ) -> Result<String, String> {
        let ship = find_ship(ship_id)
            .ok_or_else(|| format!("未知远洋舰船：{ship_id}"))?;
        let sea = find_sea(sea_id)
            .ok_or_else(|| format!("未知远洋海域：{sea_id}"))?;
        let owned = self.owned_ships.get(ship_id).copied().unwrap_or(0);
        let busy_same = self
            .active_fleets
            .iter()
            .filter(|f| f.ship_id == ship_id)
            .count() as u32;
        if owned <= busy_same {
            return Err(format!("无空闲的「{}」可派遣", ship.name));
        }
        if self.active_fleets.len() >= MAX_FLEETS {
            return Err(format!("最多同时派遣 {MAX_FLEETS} 支远洋舰队"));
        }
        if fleet_workforce < ship.workforce_req {
            return Err(format!(
                "派遣「{}」需至少 {} 单位舰队编制（当前 {}）",
                ship.name, ship.workforce_req, fleet_workforce
            ));
        }
        let total_fleet_power: u32 = self
            .owned_ships
            .iter()
            .filter_map(|(sid, cnt)| find_ship(sid).map(|d| d.power * cnt))
            .sum();
        if total_fleet_power < sea.min_power && ship.power < sea.min_power {
            return Err(format!(
                "舰队总战力不足以进入「{}」（需 {} 战力，当前 {}）",
                sea.name, sea.min_power, total_fleet_power
            ));
        }
        let dur = ((sea.duration_secs as f64) / ship.speed.max(0.5)).max(60.0);
        let fleet_idx = (1..=MAX_FLEETS)
            .find(|i| !self.active_fleets.iter().any(|f| f.fleet_idx == *i))
            .unwrap_or(self.active_fleets.len() + 1);
        self.active_fleets.push(ActiveVoyageFleet {
            fleet_idx,
            ship_id: ship.id.clone(),
            sea_id: sea.id.clone(),
            remaining_secs: dur,
            total_secs: dur,
        });
        Ok(format!("{}号舰队（{}）启航前往【{}】", fleet_idx, ship.name, sea.name))
    }

    pub fn surge_all_fleets(&mut self) -> Result<usize, String> {
        if self.active_fleets.is_empty() {
            return Err("当前无在航远洋舰队".to_string());
        }
        let count = self.active_fleets.len();
        for f in &mut self.active_fleets {
            f.remaining_secs *= 0.5;
        }
        Ok(count)
    }

    pub fn collect_voyage_rewards(&mut self) -> f64 {
        let pounds = self.pending_voyage_pounds;
        self.pending_voyage_pounds = 0.0;
        pounds
    }

    pub fn recruit_army_unit_cost(&self, unit_id: &str) -> Result<(String, f64), String> {
        let def = find_army_unit(unit_id)
            .ok_or_else(|| format!("未知现代化军团兵种：{unit_id}"))?;
        let owned = self.army_units.get(unit_id).copied().unwrap_or(0);
        let cost = (def.cost_pounds * 1.12_f64.powi(owned as i32)).round();
        Ok((def.name.clone(), cost))
    }

    pub fn commit_recruit_army_unit(&mut self, unit_id: &str) -> Result<String, String> {
        let def = find_army_unit(unit_id)
            .ok_or_else(|| format!("未知现代化军团兵种：{unit_id}"))?;
        *self.army_units.entry(unit_id.to_string()).or_insert(0) += 1;
        Ok(def.name.clone())
    }

    pub fn total_army_power(
        &self,
        army_workforce: u32,
        regime_mult: f64,
        focus_energy: f64,
    ) -> f64 {
        let mut base = 0.0_f64;
        for (uid, &cnt) in &self.army_units {
            if let Some(def) = find_army_unit(uid) {
                base += ((def.attack + def.defense) as f64) * (cnt as f64);
            }
        }
        let wf_mult = 1.0 + (army_workforce as f64) * 0.04;
        let barrage_mult = if self.barrage_buff_secs > 0.0 {
            1.60
        } else {
            1.0
        };
        let focus_crit = if focus_energy >= 70.0 { 1.50 } else { 1.0 };
        base * wf_mult * regime_mult * barrage_mult * focus_crit
    }

    pub fn stage_required_power(stage: u32, boss_hp_debuff: bool) -> f64 {
        let st = stage.clamp(1, MAX_FRONTIER_STAGE);
        let theater = theater_for_stage(st);
        let offset = (st - theater.start_stage) as f64;
        let scale = 0.65 + offset * 0.04;
        let mut req = (theater.recommended_power as f64) * scale;
        if st % 10 == 0 && boss_hp_debuff {
            req *= 0.70;
        }
        req
    }

    pub fn activate_army_barrage(&mut self) {
        self.barrage_buff_secs = ARMY_BARRAGE_DURATION_SECS;
    }

    pub fn collect_frontier_rewards(&mut self) -> f64 {
        let pounds = self.pending_frontier_pounds;
        self.pending_frontier_pounds = 0.0;
        pounds
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        fleet_workforce: u32,
        army_workforce: u32,
        regime_mult: f64,
        boss_hp_debuff_active: bool,
    ) -> VoyageFrontierTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return VoyageFrontierTickResult::default();
        }
        let mut res = VoyageFrontierTickResult::default();
        if self.barrage_buff_secs > 0.0 {
            self.barrage_buff_secs = (self.barrage_buff_secs - dt_secs).max(0.0);
        }

        // Advance ocean fleets.
        let fleet_speed = 1.0 + (fleet_workforce as f64) * 0.03;
        let cat = voyage_frontier_catalog();
        let mut still_sailing = Vec::with_capacity(self.active_fleets.len());
        for mut f in self.active_fleets.drain(..) {
            f.remaining_secs -= dt_secs * fleet_speed;
            if f.remaining_secs <= 0.0 {
                self.completed_voyages += 1;
                res.completed_voyages += 1;
                let cargo = find_ship(&f.ship_id).map(|s| s.cargo as f64).unwrap_or(100.0);
                // Discover next undiscovered island in this sea if any.
                if let Some(island) = cat
                    .islands
                    .iter()
                    .find(|isl| isl.sea_id == f.sea_id && !self.discovered_islands.contains(&isl.id))
                {
                    self.discovered_islands.push(island.id.clone());
                    self.ocean_relics_count += 1;
                    self.pending_voyage_pounds += island.reward_pounds + cargo * 25.0;
                    res.discovered_islands.push(island.name.clone());
                } else {
                    self.pending_voyage_pounds += cargo * 45.0;
                }
            } else {
                still_sailing.push(f);
            }
        }
        self.active_fleets = still_sailing;

        // Advance frontier stages.
        if self.frontier_auto_push && self.max_stage_cleared < MAX_FRONTIER_STAGE {
            let push_speed = if focus_energy >= 70.0 { 2.0 } else { 1.0 };
            self.stage_progress_secs += dt_secs * push_speed;
            let mut boss_debuff = boss_hp_debuff_active;

            while self.stage_progress_secs >= STAGE_PUSH_BASE_SECS
                && self.max_stage_cleared < MAX_FRONTIER_STAGE
            {
                self.stage_progress_secs -= STAGE_PUSH_BASE_SECS;
                let st = self.current_stage.clamp(1, MAX_FRONTIER_STAGE);
                let power = self.total_army_power(army_workforce, regime_mult, focus_energy);
                let req = Self::stage_required_power(st, boss_debuff);
                if power >= req {
                    self.max_stage_cleared = self.max_stage_cleared.max(st);
                    res.stages_cleared += 1;
                    let theater = theater_for_stage(st);
                    self.pending_frontier_pounds += theater.reward_pounds * 0.25;
                    if st % 10 == 0 && boss_debuff {
                        boss_debuff = false;
                        res.consumed_boss_debuff = true;
                    }
                    if st == MAX_FRONTIER_STAGE && !self.has_unification_emblem {
                        self.has_unification_emblem = true;
                        res.unification_emblem_just_earned = true;
                    }
                    if st < MAX_FRONTIER_STAGE {
                        self.current_stage = st + 1;
                    }
                } else {
                    // Field medical corps zero-loss instant retreat.
                    self.retreats_healed_count += 1;
                    self.stage_progress_secs = 0.0;
                    break;
                }
            }
        }

        res
    }

    pub fn ocean_voyage_panel(&self, fleet_workforce: u32) -> Era5OceanVoyagePanelDto {
        let cat = voyage_frontier_catalog();
        Era5OceanVoyagePanelDto {
            fleet_workforce,
            active_fleets_count: self.active_fleets.len(),
            max_fleets: MAX_FLEETS,
            discovered_islands_count: self.discovered_islands.len(),
            total_islands_count: cat.islands.len(),
            completed_voyages: self.completed_voyages,
            ocean_relics_count: self.ocean_relics_count,
            pending_voyage_pounds: self.pending_voyage_pounds,
            ships: cat
                .ships
                .iter()
                .map(|s| Era5ShipViewDto {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    cost_pounds: s.cost_pounds,
                    speed: s.speed,
                    cargo: s.cargo,
                    power: s.power,
                    workforce_req: s.workforce_req,
                    owned_count: self.owned_ships.get(&s.id).copied().unwrap_or(0),
                })
                .collect(),
            seas: cat
                .seas
                .iter()
                .map(|sea| {
                    let total_in_sea = cat.islands.iter().filter(|i| i.sea_id == sea.id).count();
                    let disc_in_sea = cat
                        .islands
                        .iter()
                        .filter(|i| i.sea_id == sea.id && self.discovered_islands.contains(&i.id))
                        .count();
                    Era5SeaViewDto {
                        id: sea.id.clone(),
                        name: sea.name.clone(),
                        duration_secs: sea.duration_secs,
                        min_power: sea.min_power,
                        discovered_islands_in_sea: disc_in_sea,
                        total_islands_in_sea: total_in_sea,
                    }
                })
                .collect(),
            active_fleets: self.active_fleets.clone(),
        }
    }

    pub fn frontier_panel(
        &self,
        army_workforce: u32,
        regime_mult: f64,
        focus_energy: f64,
        boss_hp_debuff_active: bool,
    ) -> Era5FrontierPanelDto {
        let cat = voyage_frontier_catalog();
        let st = self.current_stage.clamp(1, MAX_FRONTIER_STAGE);
        let theater = theater_for_stage(st);
        Era5FrontierPanelDto {
            army_workforce,
            frontier_auto_push: self.frontier_auto_push,
            current_stage: st,
            max_stage_cleared: self.max_stage_cleared,
            max_stage: MAX_FRONTIER_STAGE,
            stage_progress_pct: ((self.stage_progress_secs / STAGE_PUSH_BASE_SECS) * 100.0)
                .clamp(0.0, 100.0),
            current_army_power: self.total_army_power(army_workforce, regime_mult, focus_energy),
            required_stage_power: Self::stage_required_power(st, boss_hp_debuff_active),
            boss_hp_debuff_active,
            barrage_buff_secs: self.barrage_buff_secs.ceil() as u32,
            has_unification_emblem: self.has_unification_emblem,
            pending_frontier_pounds: self.pending_frontier_pounds,
            retreats_healed_count: self.retreats_healed_count,
            active_theater_name: theater.name.clone(),
            active_boss_name: theater.boss_name.clone(),
            units: cat
                .army_units
                .iter()
                .map(|u| Era5ArmyUnitViewDto {
                    id: u.id.clone(),
                    name: u.name.clone(),
                    cost_pounds: u.cost_pounds,
                    attack: u.attack,
                    defense: u.defense,
                    workforce_req: u.workforce_req,
                    owned_count: self.army_units.get(&u.id).copied().unwrap_or(0),
                })
                .collect(),
        }
    }
}
