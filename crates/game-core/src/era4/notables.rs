use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::guilds_specialists_combat_catalog;

pub const MAX_NOTABLE_LEVEL: u8 = 50;
pub const NOTABLE_EQUIP_SLOTS: usize = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NotableRuntime {
    pub hired: bool,
    pub stationed: bool,
    pub level: u8,
    pub exp: f64,
    pub equip_slots: Vec<String>,
}

impl Default for NotableRuntime {
    fn default() -> Self {
        Self {
            hired: false,
            stationed: false,
            level: 1,
            exp: 0.0,
            equip_slots: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NotablesState {
    pub notables: HashMap<String, NotableRuntime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4NotableDto {
    pub id: String,
    pub name: String,
    pub tab_id: String,
    pub workforce_cost: u32,
    pub max_level: u8,
    pub synergy_group: String,
    pub effect_key: String,
    pub base_bonus: f64,
    pub hire_cost_guild_gold: f64,
    pub hired: bool,
    pub stationed: bool,
    pub level: u8,
    pub exp: f64,
    pub next_level_exp: f64,
    pub talents_unlocked: u8,
    pub equip_slots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4NotableSynergyDto {
    pub id: String,
    pub name: String,
    pub required_group: String,
    pub min_stationed: usize,
    pub bonus_key: String,
    pub bonus_value: f64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4NotablesPanelDto {
    pub hired_count: usize,
    pub stationed_count: usize,
    pub active_synergies_count: usize,
    pub output_multiplier: f64,
    pub notables: Vec<Era4NotableDto>,
    pub synergies: Vec<Era4NotableSynergyDto>,
}

impl NotablesState {
    pub fn hired_count(&self) -> usize {
        self.notables.values().filter(|n| n.hired).count()
    }

    pub fn talents_unlocked(level: u8) -> u8 {
        if level >= 30 {
            3
        } else if level >= 15 {
            2
        } else {
            1
        }
    }

    pub fn exp_for_next_level(level: u8) -> f64 {
        100.0 * (level.max(1) as f64) * (level.max(1) as f64)
    }

    pub fn validate_hire(&self, notable_id: &str) -> Result<(String, f64), String> {
        let def = guilds_specialists_combat_catalog()
            .notables
            .iter()
            .find(|n| n.id == notable_id)
            .ok_or_else(|| format!("未知历史名士：{notable_id}"))?;
        if self.notables.get(notable_id).is_some_and(|n| n.hired) {
            return Err(format!("名士「{}」已礼聘在册", def.name));
        }
        Ok((def.name.clone(), def.hire_cost_guild_gold))
    }

    pub fn commit_hire(&mut self, notable_id: &str) {
        self.notables.insert(
            notable_id.to_string(),
            NotableRuntime {
                hired: true,
                stationed: true,
                level: 1,
                exp: 0.0,
                equip_slots: Vec::new(),
            },
        );
    }

    pub fn station_notable(&mut self, notable_id: &str, stationed: bool) -> Result<String, String> {
        let def = guilds_specialists_combat_catalog()
            .notables
            .iter()
            .find(|n| n.id == notable_id)
            .ok_or_else(|| format!("未知历史名士：{notable_id}"))?;
        let rt = self
            .notables
            .get_mut(notable_id)
            .filter(|n| n.hired)
            .ok_or_else(|| format!("请先礼聘名士「{}」", def.name))?;
        rt.stationed = stationed;
        Ok(def.name.clone())
    }

    pub fn grant_exp(&mut self, notable_id: &str, exp_gain: f64) -> Result<(String, u8), String> {
        let def = guilds_specialists_combat_catalog()
            .notables
            .iter()
            .find(|n| n.id == notable_id)
            .ok_or_else(|| format!("未知历史名士：{notable_id}"))?;
        let rt = self
            .notables
            .get_mut(notable_id)
            .filter(|n| n.hired)
            .ok_or_else(|| format!("请先礼聘名士「{}」", def.name))?;
        if exp_gain > 0.0 && exp_gain.is_finite() {
            rt.exp += exp_gain;
            while rt.level < MAX_NOTABLE_LEVEL {
                let req = Self::exp_for_next_level(rt.level);
                if rt.exp >= req {
                    rt.exp -= req;
                    rt.level += 1;
                } else {
                    break;
                }
            }
        }
        Ok((def.name.clone(), rt.level))
    }

    pub fn equip_item(
        &mut self,
        notable_id: &str,
        slot: usize,
        item_name: String,
    ) -> Result<String, String> {
        if slot >= NOTABLE_EQUIP_SLOTS {
            return Err("名士装备槽位仅支持 0–1".to_string());
        }
        let def = guilds_specialists_combat_catalog()
            .notables
            .iter()
            .find(|n| n.id == notable_id)
            .ok_or_else(|| format!("未知历史名士：{notable_id}"))?;
        let rt = self
            .notables
            .get_mut(notable_id)
            .filter(|n| n.hired)
            .ok_or_else(|| format!("请先礼聘名士「{}」", def.name))?;
        while rt.equip_slots.len() <= slot {
            rt.equip_slots.push(String::new());
        }
        rt.equip_slots[slot] = item_name.trim().to_string();
        Ok(def.name.clone())
    }

    pub fn active_synergies(&self) -> Vec<String> {
        let cat = guilds_specialists_combat_catalog();
        cat.notable_synergies
            .iter()
            .filter(|syn| {
                let cnt = cat
                    .notables
                    .iter()
                    .filter(|n| n.synergy_group == syn.required_group)
                    .filter(|n| {
                        self.notables
                            .get(&n.id)
                            .is_some_and(|rt| rt.hired && rt.stationed)
                    })
                    .count();
                cnt >= syn.min_stationed
            })
            .map(|syn| syn.id.clone())
            .collect()
    }

    pub fn output_multiplier(&self) -> f64 {
        let cat = guilds_specialists_combat_catalog();
        let mut bonus = 0.0;
        for def in &cat.notables {
            if let Some(rt) = self.notables.get(&def.id) {
                if rt.hired && rt.stationed {
                    let lv_scale = 1.0 + ((rt.level.saturating_sub(1)) as f64) * 0.05;
                    let talent_scale = 1.0 + (Self::talents_unlocked(rt.level) as f64) * 0.1;
                    let equip_scale = 1.0
                        + (rt.equip_slots.iter().filter(|s| !s.is_empty()).count() as f64) * 0.15;
                    bonus += def.base_bonus * lv_scale * talent_scale * equip_scale;
                }
            }
        }
        let active_syn_ids = self.active_synergies();
        for syn in &cat.notable_synergies {
            if active_syn_ids.iter().any(|id| id == &syn.id) {
                bonus += syn.bonus_value;
            }
        }
        1.0 + bonus
    }

    pub fn panel_dto(&self) -> Era4NotablesPanelDto {
        let cat = guilds_specialists_combat_catalog();
        let active_syns = self.active_synergies();
        let mut stationed_count = 0usize;
        let notables = cat
            .notables
            .iter()
            .map(|n| {
                let rt = self.notables.get(&n.id);
                let hired = rt.is_some_and(|r| r.hired);
                let stationed = rt.is_some_and(|r| r.hired && r.stationed);
                if stationed {
                    stationed_count += 1;
                }
                let level = rt.map(|r| r.level).unwrap_or(1);
                Era4NotableDto {
                    id: n.id.clone(),
                    name: n.name.clone(),
                    tab_id: n.tab_id.clone(),
                    workforce_cost: n.workforce_cost,
                    max_level: n.max_level,
                    synergy_group: n.synergy_group.clone(),
                    effect_key: n.effect_key.clone(),
                    base_bonus: n.base_bonus,
                    hire_cost_guild_gold: n.hire_cost_guild_gold,
                    hired,
                    stationed,
                    level,
                    exp: rt.map(|r| r.exp).unwrap_or(0.0),
                    next_level_exp: Self::exp_for_next_level(level),
                    talents_unlocked: if hired { Self::talents_unlocked(level) } else { 0 },
                    equip_slots: rt.map(|r| r.equip_slots.clone()).unwrap_or_default(),
                }
            })
            .collect();

        let synergies = cat
            .notable_synergies
            .iter()
            .map(|s| Era4NotableSynergyDto {
                id: s.id.clone(),
                name: s.name.clone(),
                required_group: s.required_group.clone(),
                min_stationed: s.min_stationed,
                bonus_key: s.bonus_key.clone(),
                bonus_value: s.bonus_value,
                active: active_syns.iter().any(|id| id == &s.id),
            })
            .collect();

        Era4NotablesPanelDto {
            hired_count: self.hired_count(),
            stationed_count,
            active_synergies_count: active_syns.len(),
            output_multiplier: self.output_multiplier(),
            notables,
            synergies,
        }
    }
}
