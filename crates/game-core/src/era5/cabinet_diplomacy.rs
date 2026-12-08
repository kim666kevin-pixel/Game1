use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{
    cabinet_diplomacy_catalog, E5CabinetSynergyDef, E5MuseumWingDef, E5NeighborDef,
    E5NotableDef, E5PolicyDef, E5RegimeDef, E5SpyMissionDef,
};

pub const BASE_POLICY_SLOTS: usize = 8;
pub const MAX_REGIME_PRESETS: usize = 3;
pub const SPY_LIGHTNING_COST: f64 = 30.0;
pub const MINISTRIES: [&str; 6] = [
    "agriculture",
    "industry",
    "finance",
    "academy",
    "defense",
    "foreign",
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RegimePreset {
    pub slot: usize,
    pub name: String,
    pub regime_id: String,
    pub policy_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NeighborRuntime {
    pub neighbor_id: String,
    pub affinity: u32,
    pub tariff_pact: bool,
    pub student_exchange: bool,
    pub assimilated: bool,
    pub cultural_pressure: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveSpyMission {
    pub mission_id: String,
    pub target_neighbor_id: String,
    pub remaining_secs: f64,
    pub total_secs: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CrossEraMuseumCounts {
    pub era1_fish_count: usize,
    pub era1_insect_count: usize,
    pub era2_vintage_count: usize,
    pub era3_relics_count: usize,
    pub era4_luxury_count: usize,
    pub era5_voyage_count: usize,
    pub era5_frontier_count: usize,
    pub era5_wonder_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CabinetDiplomacyState {
    pub active_regime_id: String,
    pub unlocked_policies: Vec<String>,
    pub active_policy_ids: Vec<String>,
    pub extra_policy_slot_unlocked: bool,
    pub regime_presets: Vec<RegimePreset>,
    pub hired_notables: Vec<String>,
    pub cabinet_seats: HashMap<String, String>,
    pub neighbors: HashMap<String, NeighborRuntime>,
    pub active_spy_missions: Vec<ActiveSpyMission>,
    pub spy_cooldown_secs: f64,
    pub completed_spy_missions: u64,
    pub futures_insider_steals: u64,
    pub boss_hp_debuff_active: bool,
    pub stolen_research_bonus: f64,
    pub displayed_museum_wings: Vec<String>,
}

impl Default for CabinetDiplomacyState {
    fn default() -> Self {
        Self {
            active_regime_id: "mercantile_federation".to_string(),
            unlocked_policies: Vec::new(),
            active_policy_ids: Vec::new(),
            extra_policy_slot_unlocked: false,
            regime_presets: Vec::new(),
            hired_notables: Vec::new(),
            cabinet_seats: HashMap::new(),
            neighbors: HashMap::new(),
            active_spy_missions: Vec::new(),
            spy_cooldown_secs: 0.0,
            completed_spy_missions: 0,
            futures_insider_steals: 0,
            boss_hp_debuff_active: false,
            stolen_research_bonus: 0.0,
            displayed_museum_wings: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CabinetDiplomacyTickResult {
    pub tribute_pounds_generated: f64,
    pub soft_power_generated: f64,
    pub completed_missions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5RegimeViewDto {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5PolicyViewDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub soft_power_cost: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub unlocked: bool,
    pub equipped: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5NotableViewDto {
    pub id: String,
    pub name: String,
    pub ministry: String,
    pub hire_cost_pounds: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub hired: bool,
    pub appointed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5SynergyViewDto {
    pub id: String,
    pub name: String,
    pub required_notables: Vec<String>,
    pub bonus_val: f64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5CabinetPolicyPanelDto {
    pub active_regime_id: String,
    pub max_policy_slots: usize,
    pub active_policy_count: usize,
    pub hired_notables_count: usize,
    pub active_synergies_count: usize,
    pub global_output_mult: f64,
    pub regimes: Vec<Era5RegimeViewDto>,
    pub policies: Vec<Era5PolicyViewDto>,
    pub presets: Vec<RegimePreset>,
    pub notables: Vec<Era5NotableViewDto>,
    pub cabinet_seats: HashMap<String, String>,
    pub synergies: Vec<Era5SynergyViewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5NeighborViewDto {
    pub id: String,
    pub name: String,
    pub specialty_future_id: String,
    pub assimilation_soft_power: f64,
    pub tribute_pounds_per_sec: f64,
    pub affinity: u32,
    pub tariff_pact: bool,
    pub student_exchange: bool,
    pub assimilated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5SpyMissionViewDto {
    pub id: String,
    pub name: String,
    pub duration_secs: u64,
    pub cost_pounds: f64,
    pub effect_key: String,
    pub risk_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5MuseumWingViewDto {
    pub id: String,
    pub name: String,
    pub source_era: String,
    pub soft_power_per_item: f64,
    pub item_count: usize,
    pub displayed: bool,
    pub soft_power_per_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5DiplomacyMuseumPanelDto {
    pub spy_workforce: u32,
    pub spy_cooldown_secs: u32,
    pub completed_spy_missions: u64,
    pub futures_insider_steals: u64,
    pub boss_hp_debuff_active: bool,
    pub displayed_wings_count: usize,
    pub total_wings_count: usize,
    pub assimilated_neighbors_count: usize,
    pub neighbors: Vec<Era5NeighborViewDto>,
    pub spy_missions: Vec<Era5SpyMissionViewDto>,
    pub active_spy_missions: Vec<ActiveSpyMission>,
    pub museum_wings: Vec<Era5MuseumWingViewDto>,
}

pub fn find_regime(id: &str) -> Option<&'static E5RegimeDef> {
    cabinet_diplomacy_catalog()
        .regimes
        .iter()
        .find(|r| r.id == id)
}

pub fn find_policy(id: &str) -> Option<&'static E5PolicyDef> {
    cabinet_diplomacy_catalog()
        .policies
        .iter()
        .find(|p| p.id == id)
}

pub fn find_notable(id: &str) -> Option<&'static E5NotableDef> {
    cabinet_diplomacy_catalog()
        .notables
        .iter()
        .find(|n| n.id == id)
}

pub fn find_neighbor(id: &str) -> Option<&'static E5NeighborDef> {
    cabinet_diplomacy_catalog()
        .neighbors
        .iter()
        .find(|n| n.id == id)
}

pub fn find_spy_mission(id: &str) -> Option<&'static E5SpyMissionDef> {
    cabinet_diplomacy_catalog()
        .spy_missions
        .iter()
        .find(|m| m.id == id)
}

pub fn find_museum_wing(id: &str) -> Option<&'static E5MuseumWingDef> {
    cabinet_diplomacy_catalog()
        .museum_wings
        .iter()
        .find(|w| w.id == id)
}

fn wing_item_count(wing_id: &str, counts: CrossEraMuseumCounts) -> usize {
    match wing_id {
        "wing_aquatic" => counts.era1_fish_count,
        "wing_insect" => counts.era1_insect_count,
        "wing_vintage" => counts.era2_vintage_count,
        "wing_relics" => counts.era3_relics_count,
        "wing_luxury" => counts.era4_luxury_count,
        "wing_voyage" => counts.era5_voyage_count,
        "wing_frontier" => counts.era5_frontier_count,
        "wing_wonder" => counts.era5_wonder_count,
        _ => 0,
    }
}

impl CabinetDiplomacyState {
    pub fn ensure_initialized(&mut self) {
        let cat = cabinet_diplomacy_catalog();
        for nei in &cat.neighbors {
            self.neighbors
                .entry(nei.id.clone())
                .or_insert_with(|| NeighborRuntime {
                    neighbor_id: nei.id.clone(),
                    affinity: 10,
                    tariff_pact: false,
                    student_exchange: false,
                    assimilated: false,
                    cultural_pressure: 0.0,
                });
        }
    }

    pub fn max_policy_slots(&self) -> usize {
        if self.extra_policy_slot_unlocked {
            BASE_POLICY_SLOTS + 1
        } else {
            BASE_POLICY_SLOTS
        }
    }

    pub fn switch_regime(&mut self, regime_id: &str) -> Result<String, String> {
        let def = find_regime(regime_id)
            .ok_or_else(|| format!("未知国家政体：{regime_id}"))?;
        self.active_regime_id = def.id.clone();
        Ok(def.name.clone())
    }

    pub fn unlock_policy_cost(&self, policy_id: &str) -> Result<(String, f64), String> {
        let def = find_policy(policy_id)
            .ok_or_else(|| format!("未知国家国策：{policy_id}"))?;
        if self.unlocked_policies.iter().any(|id| id == policy_id) {
            return Err(format!("国策「{}」已解锁", def.name));
        }
        Ok((def.name.clone(), def.soft_power_cost))
    }

    pub fn commit_unlock_policy(&mut self, policy_id: &str) -> Result<String, String> {
        let def = find_policy(policy_id)
            .ok_or_else(|| format!("未知国家国策：{policy_id}"))?;
        if !self.unlocked_policies.iter().any(|id| id == policy_id) {
            self.unlocked_policies.push(policy_id.to_string());
        }
        Ok(def.name.clone())
    }

    pub fn equip_policy(&mut self, policy_id: &str, equip: bool) -> Result<String, String> {
        let def = find_policy(policy_id)
            .ok_or_else(|| format!("未知国家国策：{policy_id}"))?;
        if equip {
            if !self.unlocked_policies.iter().any(|id| id == policy_id) {
                return Err(format!("请先解锁国策「{}」", def.name));
            }
            if self.active_policy_ids.iter().any(|id| id == policy_id) {
                return Err(format!("国策「{}」已装配", def.name));
            }
            let max_slots = self.max_policy_slots();
            if self.active_policy_ids.len() >= max_slots {
                return Err(format!("国策槽位已满（{max_slots} 槽）"));
            }
            self.active_policy_ids.push(policy_id.to_string());
            Ok(format!("已装配国策「{}」", def.name))
        } else {
            self.active_policy_ids.retain(|id| id != policy_id);
            Ok(format!("已卸下国策「{}」", def.name))
        }
    }

    pub fn save_regime_preset(&mut self, slot: usize, name: String) -> Result<String, String> {
        if slot >= MAX_REGIME_PRESETS {
            return Err(format!("政体预设槽位仅限 0..{}", MAX_REGIME_PRESETS - 1));
        }
        let clean_name = if name.trim().is_empty() {
            format!("方案 #{}", slot + 1)
        } else {
            name.trim().to_string()
        };
        let preset = RegimePreset {
            slot,
            name: clean_name.clone(),
            regime_id: self.active_regime_id.clone(),
            policy_ids: self.active_policy_ids.clone(),
        };
        if let Some(existing) = self.regime_presets.iter_mut().find(|p| p.slot == slot) {
            *existing = preset;
        } else {
            self.regime_presets.push(preset);
            self.regime_presets.sort_by_key(|p| p.slot);
        }
        Ok(clean_name)
    }

    pub fn apply_regime_preset(&mut self, slot: usize) -> Result<String, String> {
        let preset = self
            .regime_presets
            .iter()
            .find(|p| p.slot == slot)
            .cloned()
            .ok_or_else(|| format!("预设槽位 #{} 尚未保存", slot + 1))?;
        self.switch_regime(&preset.regime_id)?;
        let max_slots = self.max_policy_slots();
        self.active_policy_ids = preset
            .policy_ids
            .into_iter()
            .filter(|id| self.unlocked_policies.contains(id))
            .take(max_slots)
            .collect();
        Ok(preset.name)
    }

    pub fn hire_notable_cost(&self, notable_id: &str) -> Result<(String, f64), String> {
        let def = find_notable(notable_id)
            .ok_or_else(|| format!("未知国家栋梁名士：{notable_id}"))?;
        if self.hired_notables.iter().any(|id| id == notable_id) {
            return Err(format!("名士「{}」已入驻国家人才库", def.name));
        }
        Ok((def.name.clone(), def.hire_cost_pounds))
    }

    pub fn commit_hire_notable(&mut self, notable_id: &str) -> Result<String, String> {
        let def = find_notable(notable_id)
            .ok_or_else(|| format!("未知国家栋梁名士：{notable_id}"))?;
        if !self.hired_notables.iter().any(|id| id == notable_id) {
            self.hired_notables.push(notable_id.to_string());
        }
        Ok(def.name.clone())
    }

    pub fn appoint_minister(
        &mut self,
        ministry: &str,
        notable_id: &str,
    ) -> Result<String, String> {
        if !MINISTRIES.contains(&ministry) {
            return Err(format!("未知内阁部委：{ministry}"));
        }
        let def = find_notable(notable_id)
            .ok_or_else(|| format!("未知国家栋梁名士：{notable_id}"))?;
        if !self.hired_notables.iter().any(|id| id == notable_id) {
            return Err(format!("请先招募名士「{}」", def.name));
        }
        if def.ministry != ministry {
            return Err(format!(
                "名士「{}」专精为 {}，不可委任至 {ministry}",
                def.name, def.ministry
            ));
        }
        self.cabinet_seats
            .insert(ministry.to_string(), def.id.clone());
        Ok(def.name.clone())
    }

    pub fn active_synergies(&self) -> Vec<&'static E5CabinetSynergyDef> {
        let cat = cabinet_diplomacy_catalog();
        cat.cabinet_synergies
            .iter()
            .filter(|syn| {
                let all_hired = syn
                    .required_notables
                    .iter()
                    .all(|nid| self.hired_notables.contains(nid));
                let any_in_cabinet = syn
                    .required_notables
                    .iter()
                    .any(|nid| self.cabinet_seats.values().any(|seated| seated == nid));
                all_hired && any_in_cabinet
            })
            .collect()
    }

    pub fn global_output_multiplier(&self) -> f64 {
        self.global_output_multiplier_with_immunity(false)
    }

    pub fn global_output_multiplier_with_immunity(&self, immune_negative_laws: bool) -> f64 {
        let mut add = 0.0_f64;
        add += match self.active_regime_id.as_str() {
            "mercantile_federation" => 0.25,
            "industrial_empire" => 0.45,
            "enlightened_republic" => 0.30,
            "iron_autocracy" => 0.35,
            _ => 0.0,
        };
        for pid in &self.active_policy_ids {
            if let Some(def) = find_policy(pid) {
                if immune_negative_laws && def.bonus_val < 0.0 {
                    continue;
                }
                add += def.bonus_val;
            }
        }
        for nid in self.cabinet_seats.values() {
            if let Some(def) = find_notable(nid) {
                add += def.bonus_val;
            }
        }
        for syn in self.active_synergies() {
            add += syn.bonus_val;
        }
        (1.0 + add).max(if immune_negative_laws { 1.0 } else { 0.0 })
    }

    pub fn military_power_multiplier(&self) -> f64 {
        self.military_power_multiplier_with_immunity(false)
    }

    pub fn military_power_multiplier_with_immunity(&self, immune_negative_laws: bool) -> f64 {
        let mut mult = 1.0;
        if self.active_regime_id == "iron_autocracy" {
            mult += 0.75;
        }
        for pid in &self.active_policy_ids {
            if let Some(def) = find_policy(pid) {
                if def.bonus_key == "army_power_mult" {
                    if immune_negative_laws && def.bonus_val < 0.0 {
                        continue;
                    }
                    mult += def.bonus_val;
                }
            }
        }
        mult.max(if immune_negative_laws { 1.0 } else { 0.0 })
    }

    pub fn diplomacy_action_cost_and_check(
        &self,
        neighbor_id: &str,
        action: &str,
        current_soft_power: f64,
    ) -> Result<f64, String> {
        let def = find_neighbor(neighbor_id)
            .ok_or_else(|| format!("未知 AI 邻国：{neighbor_id}"))?;
        let rt = self
            .neighbors
            .get(neighbor_id)
            .ok_or_else(|| format!("邻国尚未初始化：{neighbor_id}"))?;
        match action {
            "envoy" => Ok(1_500.0),
            "tariff" => {
                if rt.tariff_pact {
                    return Err(format!("已与「{}」签订关税同盟", def.name));
                }
                if rt.affinity < 40 {
                    return Err(format!("与「{}」好感需达 40 才可签关税同盟", def.name));
                }
                Ok(4_000.0)
            }
            "students" => {
                if rt.student_exchange {
                    return Err(format!("已与「{}」开展留学互换", def.name));
                }
                if rt.affinity < 60 {
                    return Err(format!("与「{}」好感需达 60 才可互换留学生", def.name));
                }
                Ok(6_000.0)
            }
            "assimilate" => {
                if rt.assimilated {
                    return Err(format!("「{}」已完成和平同化并朝贡", def.name));
                }
                if rt.affinity < 80 {
                    return Err(format!("和平同化「{}」需好感 ≥ 80", def.name));
                }
                if current_soft_power + 1e-6 < def.assimilation_soft_power {
                    return Err(format!(
                        "文化软实力不足，同化「{}」需 {:.0} 点（当前 {:.0}）",
                        def.name, def.assimilation_soft_power, current_soft_power
                    ));
                }
                Ok(0.0)
            }
            _ => Err(format!("未知外交操作：{action}")),
        }
    }

    pub fn commit_diplomacy_action(
        &mut self,
        neighbor_id: &str,
        action: &str,
    ) -> Result<String, String> {
        self.ensure_initialized();
        let def = find_neighbor(neighbor_id)
            .ok_or_else(|| format!("未知 AI 邻国：{neighbor_id}"))?;
        let rt = self
            .neighbors
            .get_mut(neighbor_id)
            .ok_or_else(|| format!("邻国尚未初始化：{neighbor_id}"))?;
        match action {
            "envoy" => {
                rt.affinity = (rt.affinity + 25).min(100);
                Ok(format!("向「{}」派遣使节，好感升至 {}", def.name, rt.affinity))
            }
            "tariff" => {
                rt.tariff_pact = true;
                rt.affinity = (rt.affinity + 20).min(100);
                Ok(format!("与「{}」签订关税同盟，双边贸易顺畅", def.name))
            }
            "students" => {
                rt.student_exchange = true;
                rt.affinity = (rt.affinity + 20).min(100);
                Ok(format!("与「{}」开启留学生科研互换", def.name))
            }
            "assimilate" => {
                rt.assimilated = true;
                Ok(format!(
                    "文化软实力感召！「{}」和平同化并永久朝贡（+{:.0} 金镑/秒）",
                    def.name, def.tribute_pounds_per_sec
                ))
            }
            _ => Err(format!("未知外交操作：{action}")),
        }
    }

    pub fn start_spy_mission_cost(
        &self,
        mission_id: &str,
        neighbor_id: &str,
        spy_workforce: u32,
    ) -> Result<(String, u64, f64), String> {
        if spy_workforce == 0 {
            return Err("需在「外务谍报与博物院」分配至少 1 单位编制才可派遣特工".to_string());
        }
        if self.spy_cooldown_secs > 0.0 {
            return Err(format!(
                "情报网处于警戒冷却期，请等待 {:.0} 秒",
                self.spy_cooldown_secs
            ));
        }
        let def = find_spy_mission(mission_id)
            .ok_or_else(|| format!("未知谍战任务：{mission_id}"))?;
        let _nei = find_neighbor(neighbor_id)
            .ok_or_else(|| format!("未知目标邻国：{neighbor_id}"))?;
        Ok((def.name.clone(), def.duration_secs, def.cost_pounds))
    }

    pub fn commit_start_spy_mission(
        &mut self,
        mission_id: &str,
        neighbor_id: &str,
        duration_secs: u64,
    ) {
        self.active_spy_missions.push(ActiveSpyMission {
            mission_id: mission_id.to_string(),
            target_neighbor_id: neighbor_id.to_string(),
            remaining_secs: duration_secs as f64,
            total_secs: duration_secs.max(1) as f64,
        });
    }

    fn apply_mission_outcome(&mut self, mission_id: &str) -> (String, f64) {
        let Some(def) = find_spy_mission(mission_id) else {
            return (mission_id.to_string(), 0.0);
        };
        self.completed_spy_missions += 1;
        let mut soft_gain = 0.0;
        match def.effect_key.as_str() {
            "futures_insider" => self.futures_insider_steals += 1,
            "boss_hp_30" => self.boss_hp_debuff_active = true,
            "steal_research" => self.stolen_research_bonus += 250.0,
            "soft_power_burst" => soft_gain += 180.0,
            _ => soft_gain += 60.0,
        }
        (def.name.clone(), soft_gain)
    }

    pub fn lightning_spy_complete(&mut self) -> Result<(Vec<String>, f64), String> {
        if self.active_spy_missions.is_empty() {
            return Err("当前无潜伏中的特工任务".to_string());
        }
        let pending: Vec<ActiveSpyMission> = self.active_spy_missions.drain(..).collect();
        let mut names = Vec::with_capacity(pending.len());
        let mut soft_total = 0.0;
        for m in pending {
            let (name, soft) = self.apply_mission_outcome(&m.mission_id);
            names.push(name);
            soft_total += soft;
        }
        Ok((names, soft_total))
    }

    pub fn display_museum_wing(
        &mut self,
        wing_id: &str,
        counts: CrossEraMuseumCounts,
    ) -> Result<(String, f64), String> {
        let def = find_museum_wing(wing_id)
            .ok_or_else(|| format!("未知博物院展馆：{wing_id}"))?;
        if self.displayed_museum_wings.iter().any(|id| id == wing_id) {
            return Err(format!("展馆「{}」已策展开放", def.name));
        }
        let items = wing_item_count(wing_id, counts);
        if items == 0 && def.source_era != "era5" {
            return Err(format!("展馆「{}」对应时代尚无藏品可陈列", def.name));
        }
        self.displayed_museum_wings.push(def.id.clone());
        let burst = (items.max(1) as f64) * def.soft_power_per_item;
        Ok((def.name.clone(), burst))
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        spy_workforce: u32,
        counts: CrossEraMuseumCounts,
    ) -> CabinetDiplomacyTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return CabinetDiplomacyTickResult::default();
        }
        self.ensure_initialized();
        if self.spy_cooldown_secs > 0.0 {
            self.spy_cooldown_secs = (self.spy_cooldown_secs - dt_secs).max(0.0);
        }

        let mut res = CabinetDiplomacyTickResult::default();
        let spy_speed = (1.0 + (spy_workforce as f64) * 0.05)
            * if focus_energy >= 70.0 { 2.0 } else { 1.0 };

        let mut remaining = Vec::with_capacity(self.active_spy_missions.len());
        let mut finished = Vec::new();
        for mut m in self.active_spy_missions.drain(..) {
            m.remaining_secs -= dt_secs * spy_speed;
            if m.remaining_secs <= 0.0 {
                finished.push(m.mission_id);
            } else {
                remaining.push(m);
            }
        }
        self.active_spy_missions = remaining;
        for mid in finished {
            let (name, soft) = self.apply_mission_outcome(&mid);
            res.soft_power_generated += soft;
            res.completed_missions.push(name);
        }

        // Tribute from peacefully assimilated neighbors.
        let cat = cabinet_diplomacy_catalog();
        for nei in &cat.neighbors {
            if self
                .neighbors
                .get(&nei.id)
                .is_some_and(|rt| rt.assimilated)
            {
                res.tribute_pounds_generated += nei.tribute_pounds_per_sec * dt_secs;
            }
        }

        // Museum passive soft power generation.
        for wing_id in &self.displayed_museum_wings {
            if let Some(def) = find_museum_wing(wing_id) {
                let items = wing_item_count(wing_id, counts).max(1) as f64;
                res.soft_power_generated += (items * def.soft_power_per_item / 120.0) * dt_secs;
            }
        }

        res
    }

    pub fn cabinet_policy_panel(&self) -> Era5CabinetPolicyPanelDto {
        let cat = cabinet_diplomacy_catalog();
        let active_syns = self.active_synergies();
        let active_syn_ids: Vec<&str> = active_syns.iter().map(|s| s.id.as_str()).collect();

        Era5CabinetPolicyPanelDto {
            active_regime_id: self.active_regime_id.clone(),
            max_policy_slots: self.max_policy_slots(),
            active_policy_count: self.active_policy_ids.len(),
            hired_notables_count: self.hired_notables.len(),
            active_synergies_count: active_syns.len(),
            global_output_mult: self.global_output_multiplier(),
            regimes: cat
                .regimes
                .iter()
                .map(|r| Era5RegimeViewDto {
                    id: r.id.clone(),
                    name: r.name.clone(),
                    desc: r.desc.clone(),
                    active: r.id == self.active_regime_id,
                })
                .collect(),
            policies: cat
                .policies
                .iter()
                .map(|p| Era5PolicyViewDto {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    category: p.category.clone(),
                    soft_power_cost: p.soft_power_cost,
                    bonus_key: p.bonus_key.clone(),
                    bonus_val: p.bonus_val,
                    unlocked: self.unlocked_policies.contains(&p.id),
                    equipped: self.active_policy_ids.contains(&p.id),
                })
                .collect(),
            presets: self.regime_presets.clone(),
            notables: cat
                .notables
                .iter()
                .map(|n| Era5NotableViewDto {
                    id: n.id.clone(),
                    name: n.name.clone(),
                    ministry: n.ministry.clone(),
                    hire_cost_pounds: n.hire_cost_pounds,
                    bonus_key: n.bonus_key.clone(),
                    bonus_val: n.bonus_val,
                    hired: self.hired_notables.contains(&n.id),
                    appointed: self.cabinet_seats.values().any(|v| v == &n.id),
                })
                .collect(),
            cabinet_seats: self.cabinet_seats.clone(),
            synergies: cat
                .cabinet_synergies
                .iter()
                .map(|s| Era5SynergyViewDto {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    required_notables: s.required_notables.clone(),
                    bonus_val: s.bonus_val,
                    active: active_syn_ids.contains(&s.id.as_str()),
                })
                .collect(),
        }
    }

    pub fn diplomacy_museum_panel(
        &self,
        spy_workforce: u32,
        counts: CrossEraMuseumCounts,
    ) -> Era5DiplomacyMuseumPanelDto {
        let cat = cabinet_diplomacy_catalog();
        let mut assimilated_count = 0_usize;
        let neighbors = cat
            .neighbors
            .iter()
            .map(|n| {
                let rt = self.neighbors.get(&n.id);
                let assimilated = rt.map(|r| r.assimilated).unwrap_or(false);
                if assimilated {
                    assimilated_count += 1;
                }
                Era5NeighborViewDto {
                    id: n.id.clone(),
                    name: n.name.clone(),
                    specialty_future_id: n.specialty_future_id.clone(),
                    assimilation_soft_power: n.assimilation_soft_power,
                    tribute_pounds_per_sec: n.tribute_pounds_per_sec,
                    affinity: rt.map(|r| r.affinity).unwrap_or(10),
                    tariff_pact: rt.map(|r| r.tariff_pact).unwrap_or(false),
                    student_exchange: rt.map(|r| r.student_exchange).unwrap_or(false),
                    assimilated,
                }
            })
            .collect();

        let museum_wings = cat
            .museum_wings
            .iter()
            .map(|w| {
                let items = wing_item_count(&w.id, counts);
                let displayed = self.displayed_museum_wings.contains(&w.id);
                let soft_rate = if displayed {
                    (items.max(1) as f64) * w.soft_power_per_item / 120.0
                } else {
                    0.0
                };
                Era5MuseumWingViewDto {
                    id: w.id.clone(),
                    name: w.name.clone(),
                    source_era: w.source_era.clone(),
                    soft_power_per_item: w.soft_power_per_item,
                    item_count: items,
                    displayed,
                    soft_power_per_sec: soft_rate,
                }
            })
            .collect();

        Era5DiplomacyMuseumPanelDto {
            spy_workforce,
            spy_cooldown_secs: self.spy_cooldown_secs.ceil() as u32,
            completed_spy_missions: self.completed_spy_missions,
            futures_insider_steals: self.futures_insider_steals,
            boss_hp_debuff_active: self.boss_hp_debuff_active,
            displayed_wings_count: self.displayed_museum_wings.len(),
            total_wings_count: cat.museum_wings.len(),
            assimilated_neighbors_count: assimilated_count,
            neighbors,
            spy_missions: cat
                .spy_missions
                .iter()
                .map(|m| Era5SpyMissionViewDto {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    duration_secs: m.duration_secs,
                    cost_pounds: m.cost_pounds,
                    effect_key: m.effect_key.clone(),
                    risk_pct: m.risk_pct,
                })
                .collect(),
            active_spy_missions: self.active_spy_missions.clone(),
            museum_wings,
        }
    }
}
