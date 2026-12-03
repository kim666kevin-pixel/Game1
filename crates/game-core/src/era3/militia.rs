use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::science_archaeology_militia_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveFestival {
    pub festival_id: String,
    pub name: String,
    pub remaining_secs: f64,
    pub multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MilitiaState {
    pub auto_battle_enabled: bool,
    pub current_stage: u32,
    pub max_stage_cleared: u32,
    pub battle_progress_secs: f64,
    pub squad_hp_pct: f64,
    pub recovering_in_clinic: bool,
    pub pending_loot_coins: f64,
    pub pending_loot_fragments: u64,
    pub total_kills: u64,
    pub town_medal_owned: bool,
    pub defense_level: u8,
    pub raids_repelled: u64,
    pub raid_accum_secs: f64,
    pub active_policies: Vec<String>,
    pub policy_presets: HashMap<String, Vec<String>>,
    pub ever_used_policies: Vec<String>,
    pub active_festival: Option<ActiveFestival>,
    pub festivals_held: u64,
}

impl Default for MilitiaState {
    fn default() -> Self {
        Self {
            auto_battle_enabled: true,
            current_stage: 1,
            max_stage_cleared: 0,
            battle_progress_secs: 0.0,
            squad_hp_pct: 100.0,
            recovering_in_clinic: false,
            pending_loot_coins: 0.0,
            pending_loot_fragments: 0,
            total_kills: 0,
            town_medal_owned: false,
            defense_level: 0,
            raids_repelled: 0,
            raid_accum_secs: 0.0,
            active_policies: Vec::new(),
            policy_presets: HashMap::new(),
            ever_used_policies: Vec::new(),
            active_festival: None,
            festivals_held: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3PolicyViewDto {
    pub id: String,
    pub name: String,
    pub positive_key: String,
    pub positive_val: f64,
    pub negative_key: String,
    pub negative_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3FestivalViewDto {
    pub id: String,
    pub name: String,
    pub season: String,
    pub duration_secs: u32,
    pub cost_town_coins: f64,
    pub multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3MilitiaPanelDto {
    pub auto_battle_enabled: bool,
    pub current_stage: u32,
    pub current_stage_name: String,
    pub current_stage_enemy_power: f64,
    pub battle_progress_pct: u8,
    pub max_stage_cleared: u32,
    pub squad_hp_pct: f64,
    pub squad_power: f64,
    pub recovering_in_clinic: bool,
    pub pending_loot_coins: f64,
    pub pending_loot_fragments: u64,
    pub total_kills: u64,
    pub town_medal_owned: bool,
    pub defense_level: u8,
    pub defense_name: String,
    pub next_defense_cost: Option<f64>,
    pub raids_repelled: u64,
    pub active_policies: Vec<String>,
    pub policy_presets: Vec<String>,
    pub active_festival: Option<ActiveFestival>,
    pub festivals_held: u64,
    pub policies: Vec<Era3PolicyViewDto>,
    pub festivals: Vec<Era3FestivalViewDto>,
}

impl MilitiaState {
    pub fn squad_power(
        militia_count: u32,
        equip_tier: u8,
        gold_gear_count: u64,
        inspire_active: bool,
        war_spirit_set: bool,
    ) -> f64 {
        if militia_count == 0 {
            return 0.0;
        }
        let base = (militia_count as f64) * 45.0;
        let gear_mult = 1.0 + (equip_tier as f64) * 1.4 + (gold_gear_count.min(20) as f64) * 0.25;
        let inspire_mult = if inspire_active { 1.40 } else { 1.0 };
        let set_mult = if war_spirit_set { 1.80 } else { 1.0 };
        base * gear_mult * inspire_mult * set_mult
    }

    pub fn defense_name(&self) -> &'static str {
        match self.defense_level {
            0 => "无城防",
            1 => "防御木栅",
            2 => "石砌围墙",
            _ => "箭塔哨所",
        }
    }

    pub fn upgrade_defense_cost(&self) -> Result<(u8, &'static str, f64), String> {
        match self.defense_level {
            0 => Ok((1, "防御木栅", 2_500.0)),
            1 => Ok((2, "石砌围墙", 18_000.0)),
            2 => Ok((3, "箭塔哨所", 80_000.0)),
            _ => Err("村落城防已升至最高阶（箭塔哨所）".to_string()),
        }
    }

    pub fn set_policy_slot(&mut self, slot: usize, policy_id: Option<String>) -> Result<(), String> {
        if slot >= 3 {
            return Err("村规法典仅开放 3 个动态槽位".to_string());
        }
        while self.active_policies.len() < 3 {
            self.active_policies.push(String::new());
        }
        if let Some(pid) = policy_id {
            let exists = science_archaeology_militia_catalog()
                .policies
                .iter()
                .any(|p| p.id == pid);
            if !exists {
                return Err(format!("未知村规政策：{pid}"));
            }
            if self
                .active_policies
                .iter()
                .enumerate()
                .any(|(i, p)| i != slot && p == &pid)
            {
                return Err("该村规已在其他槽位生效".to_string());
            }
            if !self.ever_used_policies.iter().any(|p| p == &pid) {
                self.ever_used_policies.push(pid.clone());
            }
            self.active_policies[slot] = pid;
        } else {
            self.active_policies[slot].clear();
        }
        Ok(())
    }

    pub fn save_policy_preset(&mut self, name: String) {
        self.policy_presets
            .insert(name, self.active_policies.clone());
    }

    pub fn apply_policy_preset(&mut self, name: &str) -> Result<(), String> {
        let preset = self
            .policy_presets
            .get(name)
            .cloned()
            .ok_or_else(|| format!("未找到村规预设「{name}」"))?;
        self.active_policies = preset;
        Ok(())
    }

    pub fn active_policy_count(&self) -> u8 {
        self.active_policies
            .iter()
            .filter(|p| !p.is_empty())
            .count() as u8
    }

    pub fn policy_bonus(&self, key: &str) -> f64 {
        let cat = science_archaeology_militia_catalog();
        self.active_policies
            .iter()
            .filter(|id| !id.is_empty())
            .filter_map(|id| cat.policies.iter().find(|p| &p.id == id))
            .filter(|p| p.positive_key == key)
            .map(|p| p.positive_val)
            .sum()
    }

    pub fn validate_festival(
        &self,
        festival_id: &str,
        festivals_unlocked: bool,
    ) -> Result<(String, f64, u32, f64), String> {
        if !festivals_unlocked {
            return Err("四季民俗庆典尚未解锁（需士气 ≥150% 且激活 3 槽村规且新增通宝 ≥300k）".to_string());
        }
        let def = science_archaeology_militia_catalog()
            .festivals
            .iter()
            .find(|f| f.id == festival_id)
            .ok_or_else(|| format!("未知民俗庆典：{festival_id}"))?;
        Ok((
            def.name.clone(),
            def.cost_town_coins,
            def.duration_secs,
            def.multiplier,
        ))
    }

    pub fn activate_festival(
        &mut self,
        festival_id: &str,
        name: String,
        duration_secs: u32,
        multiplier: f64,
    ) {
        self.festivals_held += 1;
        self.active_festival = Some(ActiveFestival {
            festival_id: festival_id.to_string(),
            name,
            remaining_secs: duration_secs as f64,
            multiplier,
        });
    }

    pub fn festival_multiplier(&self) -> f64 {
        self.active_festival
            .as_ref()
            .map(|f| f.multiplier)
            .unwrap_or(1.0)
    }

    pub fn claim_pending_loot(&mut self) -> (f64, u64) {
        let c = self.pending_loot_coins;
        let f = self.pending_loot_fragments;
        self.pending_loot_coins = 0.0;
        self.pending_loot_fragments = 0;
        (c, f)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt_secs: f64,
        militia_count: u32,
        equip_tier: u8,
        gold_gear_count: u64,
        inspire_active: bool,
        war_spirit_set: bool,
        clinic_heal_charges: &mut u64,
        speed_mult: f64,
    ) {
        if dt_secs <= 0.0 {
            return;
        }
        if let Some(fest) = &mut self.active_festival {
            fest.remaining_secs -= dt_secs;
            if fest.remaining_secs <= 0.0 {
                self.active_festival = None;
            }
        }
        if self.defense_level >= 1 {
            self.raid_accum_secs += dt_secs;
            let raids = (self.raid_accum_secs / 3_600.0).floor() as u64;
            if raids > 0 {
                self.raid_accum_secs -= (raids as f64) * 3_600.0;
                self.raids_repelled += raids;
                self.pending_loot_coins += (raids as f64) * 300.0 * (self.defense_level as f64);
            }
        }

        if self.recovering_in_clinic {
            if *clinic_heal_charges > 0 {
                *clinic_heal_charges -= 1;
                self.squad_hp_pct = 100.0;
                self.recovering_in_clinic = false;
            } else {
                self.squad_hp_pct = (self.squad_hp_pct + (dt_secs / 120.0) * 100.0).min(100.0);
                if self.squad_hp_pct >= 100.0 {
                    self.recovering_in_clinic = false;
                }
            }
        }

        if !self.auto_battle_enabled || militia_count == 0 || self.recovering_in_clinic {
            return;
        }

        let power = Self::squad_power(
            militia_count,
            equip_tier,
            gold_gear_count,
            inspire_active,
            war_spirit_set,
        );
        let cat = science_archaeology_militia_catalog();
        self.battle_progress_secs += dt_secs * speed_mult.max(0.5);
        let mut attempts = (self.battle_progress_secs / 60.0).floor() as u32;
        if attempts == 0 {
            return;
        }
        self.battle_progress_secs -= (attempts as f64) * 60.0;
        attempts = attempts.min(200);

        for _ in 0..attempts {
            let target = self.current_stage.clamp(1, 40);
            let Some(st_def) = cat.combat_stages.iter().find(|s| s.stage == target) else {
                break;
            };
            if power >= st_def.enemy_power {
                self.total_kills += 10;
                self.pending_loot_coins += st_def.reward_town_coins;
                if target >= 31 {
                    self.pending_loot_fragments += 1;
                }
                if target > self.max_stage_cleared {
                    self.max_stage_cleared = target;
                }
                if target == 40 {
                    self.town_medal_owned = true;
                }
                if self.current_stage < 40 {
                    self.current_stage += 1;
                }
            } else {
                // Safe retreat to clinic: zero death, zero gear loss
                self.squad_hp_pct = 20.0;
                self.recovering_in_clinic = true;
                if *clinic_heal_charges > 0 {
                    *clinic_heal_charges -= 1;
                    self.squad_hp_pct = 100.0;
                    self.recovering_in_clinic = false;
                }
                break;
            }
        }
    }

    pub fn panel_dto(
        &self,
        militia_count: u32,
        equip_tier: u8,
        gold_gear_count: u64,
        inspire_active: bool,
        war_spirit_set: bool,
    ) -> Era3MilitiaPanelDto {
        let cat = science_archaeology_militia_catalog();
        let target = self.current_stage.clamp(1, 40);
        let stage_def = cat.combat_stages.iter().find(|s| s.stage == target);
        let current_stage_name = stage_def
            .map(|s| format!("第{}关 · {}", s.stage, s.zone))
            .unwrap_or_else(|| format!("第{target}关"));
        let current_stage_enemy_power = stage_def.map(|s| s.enemy_power).unwrap_or(0.0);
        let battle_progress_pct = ((self.battle_progress_secs / 60.0) * 100.0).clamp(0.0, 100.0) as u8;
        let policies = cat
            .policies
            .iter()
            .map(|p| Era3PolicyViewDto {
                id: p.id.clone(),
                name: p.name.clone(),
                positive_key: p.positive_key.clone(),
                positive_val: p.positive_val,
                negative_key: p.negative_key.clone(),
                negative_val: p.negative_val,
            })
            .collect();
        let festivals = cat
            .festivals
            .iter()
            .map(|f| Era3FestivalViewDto {
                id: f.id.clone(),
                name: f.name.clone(),
                season: f.season.clone(),
                duration_secs: f.duration_secs,
                cost_town_coins: f.cost_town_coins,
                multiplier: f.multiplier,
            })
            .collect();
        Era3MilitiaPanelDto {
            auto_battle_enabled: self.auto_battle_enabled,
            current_stage: self.current_stage,
            current_stage_name,
            current_stage_enemy_power,
            battle_progress_pct,
            max_stage_cleared: self.max_stage_cleared,
            squad_hp_pct: self.squad_hp_pct,
            squad_power: Self::squad_power(
                militia_count,
                equip_tier,
                gold_gear_count,
                inspire_active,
                war_spirit_set,
            ),
            recovering_in_clinic: self.recovering_in_clinic,
            pending_loot_coins: self.pending_loot_coins,
            pending_loot_fragments: self.pending_loot_fragments,
            total_kills: self.total_kills,
            town_medal_owned: self.town_medal_owned,
            defense_level: self.defense_level,
            defense_name: self.defense_name().to_string(),
            next_defense_cost: self.upgrade_defense_cost().ok().map(|(_, _, c)| c),
            raids_repelled: self.raids_repelled,
            active_policies: self.active_policies.clone(),
            policy_presets: self.policy_presets.keys().cloned().collect(),
            active_festival: self.active_festival.clone(),
            festivals_held: self.festivals_held,
            policies,
            festivals,
        }
    }
}
