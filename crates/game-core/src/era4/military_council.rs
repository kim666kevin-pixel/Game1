use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{grid_buildings_civic_catalog, guilds_specialists_combat_catalog};

pub const FORMATION_SLOTS: usize = 9;
pub const MAX_EXPEDITION_STAGE: u32 = 60;
pub const BASE_COUNCIL_SLOTS: usize = 3;
pub const MAX_COUNCIL_SLOTS: usize = 6;
pub const EXPEDITION_STAGE_SECS: f64 = 20.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MilitaryCouncilState {
    pub recruited_units: HashMap<String, u32>,
    pub formation: Vec<Option<String>>,
    pub escort_enabled: bool,
    pub auto_expedition: bool,
    pub target_stage: u32,
    pub max_stage_cleared: u32,
    pub battle_progress_secs: f64,
    pub pending_loot_gold: f64,
    pub has_jade_seal_fragment: bool,
    pub hospital_recoveries: u64,
    pub built_civic_facilities: Vec<String>,
    pub active_law_slots: Vec<Option<String>>,
    pub faction_satisfaction: HashMap<String, i32>,
}

impl Default for MilitaryCouncilState {
    fn default() -> Self {
        let mut faction_satisfaction = HashMap::new();
        for f in ["mercantile", "industrial", "scholar", "civic"] {
            faction_satisfaction.insert(f.to_string(), 50);
        }
        Self {
            recruited_units: HashMap::new(),
            formation: vec![None; FORMATION_SLOTS],
            escort_enabled: false,
            auto_expedition: false,
            target_stage: 1,
            max_stage_cleared: 0,
            battle_progress_secs: 0.0,
            pending_loot_gold: 0.0,
            has_jade_seal_fragment: false,
            hospital_recoveries: 0,
            built_civic_facilities: Vec::new(),
            active_law_slots: vec![None; MAX_COUNCIL_SLOTS],
            faction_satisfaction,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4ArmyUnitDto {
    pub id: String,
    pub name: String,
    pub row_pref: String,
    pub base_hp: f64,
    pub base_atk: f64,
    pub crew_needed: u32,
    pub cost_guild_gold: f64,
    pub recruited_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CivicFacilityDto {
    pub id: String,
    pub name: String,
    pub cost_guild_gold: f64,
    pub pollution_reduce: i32,
    pub hygiene_gain: i32,
    pub order_gain: i32,
    pub night_offline_bonus: f64,
    pub built: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CouncilFactionDto {
    pub id: String,
    pub name: String,
    pub bonus_desc: String,
    pub satisfaction: i32,
    pub bonus_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CouncilLawDto {
    pub id: String,
    pub name: String,
    pub culture_cost: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4MilitaryCouncilPanelDto {
    pub escort_enabled: bool,
    pub auto_expedition: bool,
    pub target_stage: u32,
    pub max_stage_cleared: u32,
    pub army_power: f64,
    pub target_enemy_power: f64,
    pub pending_loot_gold: f64,
    pub has_jade_seal_fragment: bool,
    pub hospital_recoveries: u64,
    pub formation: Vec<Option<String>>,
    pub net_pollution: i32,
    pub hygiene_pct: i32,
    pub order_pct: i32,
    pub model_eco_port_active: bool,
    pub unlocked_council_slots: usize,
    pub active_law_slots: Vec<Option<String>>,
    pub army_units: Vec<Era4ArmyUnitDto>,
    pub civic_facilities: Vec<Era4CivicFacilityDto>,
    pub factions: Vec<Era4CouncilFactionDto>,
    pub laws: Vec<Era4CouncilLawDto>,
}

impl MilitaryCouncilState {
    pub fn ensure_initialized(&mut self) {
        if self.formation.len() != FORMATION_SLOTS {
            self.formation.resize(FORMATION_SLOTS, None);
        }
        if self.active_law_slots.len() != MAX_COUNCIL_SLOTS {
            self.active_law_slots.resize(MAX_COUNCIL_SLOTS, None);
        }
        for f in ["mercantile", "industrial", "scholar", "civic"] {
            self.faction_satisfaction.entry(f.to_string()).or_insert(50);
        }
        if self.target_stage == 0 {
            self.target_stage = 1;
        }
    }

    pub fn validate_recruit_unit(&self, unit_id: &str) -> Result<(String, f64), String> {
        let def = guilds_specialists_combat_catalog()
            .army_units
            .iter()
            .find(|u| u.id == unit_id)
            .ok_or_else(|| format!("未知城镇兵种：{unit_id}"))?;
        let cur = self.recruited_units.get(unit_id).copied().unwrap_or(0);
        let cost = def.cost_guild_gold * (1.0 + (cur as f64) * 0.2);
        Ok((def.name.clone(), cost))
    }

    pub fn commit_recruit_unit(&mut self, unit_id: &str) {
        self.ensure_initialized();
        *self.recruited_units.entry(unit_id.to_string()).or_insert(0) += 1;
        // Auto-place into first empty slot matching row_pref if not yet in formation.
        if !self.formation.iter().any(|s| s.as_deref() == Some(unit_id)) {
            let row_pref = guilds_specialists_combat_catalog()
                .army_units
                .iter()
                .find(|u| u.id == unit_id)
                .map(|u| u.row_pref.as_str())
                .unwrap_or("mid");
            let range = match row_pref {
                "front" => 0..3,
                "mid" => 3..6,
                _ => 6..9,
            };
            if let Some(slot) = range.chain(0..9).find(|&i| self.formation[i].is_none()) {
                self.formation[slot] = Some(unit_id.to_string());
            }
        }
    }

    pub fn set_formation_slot(&mut self, slot: usize, unit_id: Option<String>) -> Result<(), String> {
        self.ensure_initialized();
        if slot >= FORMATION_SLOTS {
            return Err("九宫格阵型仅支持 0–8 号格位".to_string());
        }
        if let Some(ref uid) = unit_id {
            if !guilds_specialists_combat_catalog()
                .army_units
                .iter()
                .any(|u| u.id == *uid)
            {
                return Err(format!("未知兵种：{uid}"));
            }
            if self.recruited_units.get(uid).copied().unwrap_or(0) == 0 {
                return Err("请先招募该兵种后再编入阵型".to_string());
            }
        }
        self.formation[slot] = unit_id;
        Ok(())
    }

    pub fn army_power(&self, soldiers_allocated: u32, volley_active: bool) -> f64 {
        let cat = guilds_specialists_combat_catalog();
        let mut total = 0.0;
        let mut has_front = false;
        let mut has_mid = false;
        let mut has_back = false;

        for (slot, maybe_uid) in self.formation.iter().enumerate() {
            let Some(uid) = maybe_uid else {
                continue;
            };
            let Some(def) = cat.army_units.iter().find(|u| u.id == *uid) else {
                continue;
            };
            let count = self.recruited_units.get(uid).copied().unwrap_or(0);
            if count == 0 {
                continue;
            }
            let row = slot / 3;
            match row {
                0 => has_front = true,
                1 => has_mid = true,
                _ => has_back = true,
            }
            let row_match = match (row, def.row_pref.as_str()) {
                (0, "front") | (1, "mid") | (2, "back") => 1.25,
                _ => 1.0,
            };
            let unit_score = (def.base_hp * 0.25 + def.base_atk * 2.5) * (count as f64) * row_match;
            total += unit_score;
        }
        let soldier_mult = 1.0 + (soldiers_allocated as f64) * 0.02;
        let three_row_synergy = if has_front && has_mid && has_back {
            1.3
        } else {
            1.0
        };
        let volley_mult = if volley_active { 1.5 } else { 1.0 };
        total * soldier_mult * three_row_synergy * volley_mult
    }

    pub fn validate_build_civic(&self, facility_id: &str) -> Result<(String, f64), String> {
        let def = grid_buildings_civic_catalog()
            .civic_facilities
            .iter()
            .find(|c| c.id == facility_id)
            .ok_or_else(|| format!("未知市政设施：{facility_id}"))?;
        if self.built_civic_facilities.iter().any(|id| id == facility_id) {
            return Err(format!("市政设施「{}」已建成", def.name));
        }
        Ok((def.name.clone(), def.cost_guild_gold))
    }

    pub fn commit_build_civic(&mut self, facility_id: &str) {
        if !self.built_civic_facilities.iter().any(|id| id == facility_id) {
            self.built_civic_facilities.push(facility_id.to_string());
        }
    }

    pub fn civic_metrics(&self, grid_pollution: i32) -> (i32, i32, i32, bool) {
        let cat = grid_buildings_civic_catalog();
        let mut pol_red = 0i32;
        let mut hyg = 20i32;
        let mut ord = 20i32;
        for fid in &self.built_civic_facilities {
            if let Some(def) = cat.civic_facilities.iter().find(|c| c.id == *fid) {
                pol_red += def.pollution_reduce;
                hyg += def.hygiene_gain;
                ord += def.order_gain;
            }
        }
        let net_pol = (grid_pollution - pol_red).max(0);
        let hygiene = hyg.clamp(0, 100);
        let order = ord.clamp(0, 100);
        let model_eco_port = net_pol == 0 && hygiene >= 100 && order >= 100;
        (net_pol, hygiene, order, model_eco_port)
    }

    pub fn model_eco_port_multiplier(&self, grid_pollution: i32) -> f64 {
        let (_, _, _, active) = self.civic_metrics(grid_pollution);
        if active { 1.6 } else { 1.0 }
    }

    pub fn set_law_slot(
        &mut self,
        slot: usize,
        law_id: Option<String>,
        unlocked_slots: usize,
        culture_points: &mut f64,
    ) -> Result<String, String> {
        self.ensure_initialized();
        if slot >= unlocked_slots {
            return Err(format!(
                "议会第 {} 法案槽尚未解锁（当前开放 {unlocked_slots} 槽）",
                slot + 1
            ));
        }
        if let Some(ref lid) = law_id {
            let def = grid_buildings_civic_catalog()
                .council_laws
                .iter()
                .find(|l| l.id == *lid)
                .ok_or_else(|| format!("未知议会法案：{lid}"))?;
            if *culture_points + 1e-6 < def.culture_cost {
                return Err(format!(
                    "文化点数不足，颁布《{}》需要 {:.0} 文化点",
                    def.name, def.culture_cost
                ));
            }
            *culture_points = (*culture_points - def.culture_cost).max(0.0);
            for (fac, delta) in &def.faction_deltas {
                let entry = self.faction_satisfaction.entry(fac.clone()).or_insert(50);
                *entry = (*entry + *delta).clamp(0, 100);
            }
            self.active_law_slots[slot] = Some(def.id.clone());
            Ok(def.name.clone())
        } else {
            self.active_law_slots[slot] = None;
            Ok("已撤下法案".to_string())
        }
    }

    pub fn faction_bonus_multiplier(&self) -> f64 {
        let bonus_factions = self
            .faction_satisfaction
            .values()
            .filter(|&&sat| sat > 80)
            .count();
        1.0 + (bonus_factions as f64) * 0.15
    }

    pub fn step(&mut self, dt_secs: f64, soldiers_allocated: u32, volley_active: bool) {
        if !self.auto_expedition || dt_secs <= 0.0 {
            return;
        }
        self.ensure_initialized();
        self.battle_progress_secs += dt_secs;
        let cat = guilds_specialists_combat_catalog();
        while self.battle_progress_secs >= EXPEDITION_STAGE_SECS {
            self.battle_progress_secs -= EXPEDITION_STAGE_SECS;
            let stage_num = self.target_stage.clamp(1, MAX_EXPEDITION_STAGE);
            let Some(stage_def) = cat.expedition_stages.iter().find(|s| s.stage == stage_num)
            else {
                break;
            };
            let power = self.army_power(soldiers_allocated, volley_active);
            if power >= stage_def.enemy_power {
                self.pending_loot_gold += stage_def.reward_guild_gold;
                if stage_num > self.max_stage_cleared {
                    self.max_stage_cleared = stage_num;
                }
                if stage_num == MAX_EXPEDITION_STAGE {
                    self.has_jade_seal_fragment = true;
                }
                if self.target_stage < MAX_EXPEDITION_STAGE {
                    self.target_stage += 1;
                }
            } else {
                // Zero-loss instant hospital recovery on defeat.
                self.hospital_recoveries += 1;
                break;
            }
        }
    }

    pub fn claim_battle_loot(&mut self) -> f64 {
        let gold = self.pending_loot_gold;
        self.pending_loot_gold = 0.0;
        gold
    }

    pub fn panel_dto(
        &self,
        grid_pollution: i32,
        soldiers_allocated: u32,
        volley_active: bool,
        council_6_unlocked: bool,
    ) -> Era4MilitaryCouncilPanelDto {
        let gcat = grid_buildings_civic_catalog();
        let ccat = guilds_specialists_combat_catalog();
        let (net_pollution, hygiene_pct, order_pct, model_eco_port_active) =
            self.civic_metrics(grid_pollution);
        let unlocked_slots = if council_6_unlocked {
            MAX_COUNCIL_SLOTS
        } else {
            BASE_COUNCIL_SLOTS
        };
        let target_enemy_power = ccat
            .expedition_stages
            .iter()
            .find(|s| s.stage == self.target_stage.clamp(1, MAX_EXPEDITION_STAGE))
            .map(|s| s.enemy_power)
            .unwrap_or(0.0);

        let army_units = ccat
            .army_units
            .iter()
            .map(|u| {
                let cnt = self.recruited_units.get(&u.id).copied().unwrap_or(0);
                Era4ArmyUnitDto {
                    id: u.id.clone(),
                    name: u.name.clone(),
                    row_pref: u.row_pref.clone(),
                    base_hp: u.base_hp,
                    base_atk: u.base_atk,
                    crew_needed: u.crew_needed,
                    cost_guild_gold: u.cost_guild_gold * (1.0 + (cnt as f64) * 0.2),
                    recruited_count: cnt,
                }
            })
            .collect();

        let civic_facilities = gcat
            .civic_facilities
            .iter()
            .map(|c| Era4CivicFacilityDto {
                id: c.id.clone(),
                name: c.name.clone(),
                cost_guild_gold: c.cost_guild_gold,
                pollution_reduce: c.pollution_reduce,
                hygiene_gain: c.hygiene_gain,
                order_gain: c.order_gain,
                night_offline_bonus: c.night_offline_bonus,
                built: self.built_civic_facilities.iter().any(|id| id == &c.id),
            })
            .collect();

        let factions = gcat
            .council_factions
            .iter()
            .map(|f| {
                let sat = self.faction_satisfaction.get(&f.id).copied().unwrap_or(50);
                Era4CouncilFactionDto {
                    id: f.id.clone(),
                    name: f.name.clone(),
                    bonus_desc: f.bonus_desc.clone(),
                    satisfaction: sat,
                    bonus_active: sat > 80,
                }
            })
            .collect();

        let laws = gcat
            .council_laws
            .iter()
            .map(|l| Era4CouncilLawDto {
                id: l.id.clone(),
                name: l.name.clone(),
                culture_cost: l.culture_cost,
                bonus_key: l.bonus_key.clone(),
                bonus_val: l.bonus_val,
                active: self
                    .active_law_slots
                    .iter()
                    .any(|s| s.as_deref() == Some(l.id.as_str())),
            })
            .collect();

        Era4MilitaryCouncilPanelDto {
            escort_enabled: self.escort_enabled,
            auto_expedition: self.auto_expedition,
            target_stage: self.target_stage,
            max_stage_cleared: self.max_stage_cleared,
            army_power: self.army_power(soldiers_allocated, volley_active),
            target_enemy_power,
            pending_loot_gold: self.pending_loot_gold,
            has_jade_seal_fragment: self.has_jade_seal_fragment,
            hospital_recoveries: self.hospital_recoveries,
            formation: self.formation.clone(),
            net_pollution,
            hygiene_pct,
            order_pct,
            model_eco_port_active,
            unlocked_council_slots: unlocked_slots,
            active_law_slots: self.active_law_slots.clone(),
            army_units,
            civic_facilities,
            factions,
            laws,
        }
    }
}
