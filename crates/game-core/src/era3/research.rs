use serde::{Deserialize, Serialize};

use crate::era3::catalog::science_archaeology_militia_catalog;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ResearchState {
    pub academy_level: u8,
    pub active_topic_id: Option<String>,
    pub topic_progress_secs: f64,
    pub completed_topics: Vec<String>,
    pub dig_progress_secs: f64,
    pub fragments_total: u64,
    pub repairing_relic_id: Option<String>,
    pub repair_progress_secs: f64,
    pub repaired_relics: Vec<String>,
}

impl Default for ResearchState {
    fn default() -> Self {
        Self {
            academy_level: 0,
            active_topic_id: Some("topic_01".to_string()),
            topic_progress_secs: 0.0,
            completed_topics: Vec::new(),
            dig_progress_secs: 0.0,
            fragments_total: 0,
            repairing_relic_id: None,
            repair_progress_secs: 0.0,
            repaired_relics: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3TopicViewDto {
    pub id: String,
    pub name: String,
    pub duration_secs: u32,
    pub science_reward: f64,
    pub completed: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3RelicViewDto {
    pub id: String,
    pub name: String,
    pub fragments_needed: u32,
    pub repair_secs: u32,
    pub repaired: bool,
    pub repairing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3RelicSetViewDto {
    pub id: String,
    pub name: String,
    pub bonus_key: String,
    pub set_bonus: f64,
    pub completed: bool,
    pub relics: Vec<Era3RelicViewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3ResearchPanelDto {
    pub academy_level: u8,
    pub academy_name: String,
    pub next_academy_name: Option<String>,
    pub next_academy_cost: Option<f64>,
    pub next_academy_min_pop: Option<u32>,
    pub active_topic_id: Option<String>,
    pub topic_progress_pct: u8,
    pub completed_topics: Vec<String>,
    pub fragments_total: u64,
    pub repairing_relic_id: Option<String>,
    pub repair_progress_pct: u8,
    pub repaired_relics: Vec<String>,
    pub completed_sets: Vec<String>,
    pub topics: Vec<Era3TopicViewDto>,
    pub relic_sets: Vec<Era3RelicSetViewDto>,
}

impl ResearchState {
    pub fn upgrade_academy_cost(&self, pop_cap: u32) -> Result<(u8, String, f64), String> {
        let cat = science_archaeology_militia_catalog();
        let next_lvl = self.academy_level + 1;
        let tier = cat
            .academy_tiers
            .iter()
            .find(|t| t.level == next_lvl)
            .ok_or_else(|| "村塾学堂已升至最高阶（格物致知小院）".to_string())?;
        if pop_cap < tier.min_pop {
            return Err(format!(
                "升级「{}」需要村民上限 ≥ {} 人（当前 {} 人）",
                tier.name, tier.min_pop, pop_cap
            ));
        }
        Ok((tier.level, tier.name.clone(), tier.cost_town_coins))
    }

    pub fn select_topic(&mut self, topic_id: &str) -> Result<String, String> {
        let def = science_archaeology_militia_catalog()
            .research_topics
            .iter()
            .find(|t| t.id == topic_id)
            .ok_or_else(|| format!("未知格物课题：{topic_id}"))?;
        self.active_topic_id = Some(def.id.clone());
        self.topic_progress_secs = 0.0;
        Ok(def.name.clone())
    }

    pub fn start_relic_repair(
        &mut self,
        relic_id: &str,
        arch_unlocked: bool,
    ) -> Result<String, String> {
        if !arch_unlocked {
            return Err("文物修复室尚未解锁（需2阶青砖乡学 + 开启古老遗迹 + 完成4项课题）".to_string());
        }
        let def = science_archaeology_militia_catalog()
            .relics
            .iter()
            .find(|r| r.id == relic_id)
            .ok_or_else(|| format!("未知远古圣物：{relic_id}"))?;
        if self.repaired_relics.iter().any(|r| r == relic_id) {
            return Err(format!("圣物「{}」已修复完成", def.name));
        }
        if self.repairing_relic_id.is_some() {
            return Err("文物修复室正在拼合其他圣物".to_string());
        }
        let need = def.fragments_needed as u64;
        if self.fragments_total < need {
            return Err(format!(
                "文明残片不足，修复「{}」需要 {} 块（当前 {} 块）",
                def.name, need, self.fragments_total
            ));
        }
        self.fragments_total -= need;
        self.repairing_relic_id = Some(def.id.clone());
        self.repair_progress_secs = 0.0;
        Ok(def.name.clone())
    }

    pub fn completed_sets(&self) -> Vec<String> {
        let cat = science_archaeology_militia_catalog();
        cat.relic_sets
            .iter()
            .filter(|set| {
                let set_relics: Vec<&str> = cat
                    .relics
                    .iter()
                    .filter(|r| r.set_id == set.id)
                    .map(|r| r.id.as_str())
                    .collect();
                !set_relics.is_empty()
                    && set_relics
                        .iter()
                        .all(|rid| self.repaired_relics.iter().any(|x| x == rid))
            })
            .map(|set| set.id.clone())
            .collect()
    }

    pub fn has_set(&self, set_id: &str) -> bool {
        self.completed_sets().iter().any(|s| s == set_id)
    }

    /// Ticks academy science output & archaeology excavation/repair; returns science earned.
    pub fn step(
        &mut self,
        dt_secs: f64,
        scholars: u32,
        archaeologists: u32,
        speed_mult: f64,
        arch_unlocked: bool,
        relic_accel_charges: &mut u32,
    ) -> f64 {
        if dt_secs <= 0.0 {
            return 0.0;
        }
        let cat = science_archaeology_militia_catalog();
        let mut science_earned = 0.0;

        if self.academy_level >= 1 && scholars > 0 {
            let tier_mult = cat
                .academy_tiers
                .iter()
                .find(|t| t.level == self.academy_level)
                .map(|t| t.rate_mult)
                .unwrap_or(1.0);
            let set06_mult = if self.has_set("set_06") { 2.0 } else { 1.0 };
            let passive_rate = (scholars as f64) * 1.5 * tier_mult * set06_mult * speed_mult;
            science_earned += passive_rate * dt_secs;

            if let Some(tid) = self.active_topic_id.clone() {
                if let Some(def) = cat.research_topics.iter().find(|t| t.id == tid) {
                    let eff_dt = dt_secs * (1.0 + (scholars as f64) * 0.20) * tier_mult * speed_mult;
                    self.topic_progress_secs += eff_dt;
                    let dur = (def.duration_secs as f64).max(1.0);
                    if self.topic_progress_secs >= dur {
                        self.topic_progress_secs -= dur;
                        science_earned += def.science_reward * set06_mult;
                        if !self.completed_topics.iter().any(|c| c == &tid) {
                            self.completed_topics.push(tid);
                        }
                    }
                }
            }
        }

        if arch_unlocked && archaeologists > 0 {
            let dig_dt = dt_secs * (1.0 + (archaeologists as f64) * 0.25) * speed_mult;
            self.dig_progress_secs += dig_dt;
            let digs = (self.dig_progress_secs / 300.0).floor() as u64;
            if digs > 0 {
                self.dig_progress_secs -= (digs as f64) * 300.0;
                self.fragments_total += digs;
            }
        }

        if let Some(rid) = self.repairing_relic_id.clone() {
            if let Some(def) = cat.relics.iter().find(|r| r.id == rid) {
                let mut rep_dt = if archaeologists > 0 {
                    dt_secs * (1.0 + (archaeologists as f64) * 0.15) * speed_mult
                } else {
                    dt_secs * 0.5
                };
                let dur = (def.repair_secs as f64).max(1.0);
                if *relic_accel_charges > 0 {
                    let min_boost = dur * 0.25;
                    rep_dt += 7_200.0_f64.max(min_boost) * (*relic_accel_charges as f64);
                    *relic_accel_charges = 0;
                }
                self.repair_progress_secs += rep_dt;
                if self.repair_progress_secs >= dur {
                    self.repair_progress_secs = 0.0;
                    self.repairing_relic_id = None;
                    if !self.repaired_relics.iter().any(|r| r == &rid) {
                        self.repaired_relics.push(rid);
                    }
                }
            }
        }

        science_earned
    }

    pub fn panel_dto(&self) -> Era3ResearchPanelDto {
        let cat = science_archaeology_militia_catalog();
        let academy_name = cat
            .academy_tiers
            .iter()
            .find(|t| t.level == self.academy_level)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "尚未建学".to_string());
        let next_tier = cat
            .academy_tiers
            .iter()
            .find(|t| t.level == self.academy_level + 1);
        let topic_progress_pct = self
            .active_topic_id
            .as_ref()
            .and_then(|tid| cat.research_topics.iter().find(|t| &t.id == tid))
            .map(|def| {
                ((self.topic_progress_secs / (def.duration_secs as f64).max(1.0)) * 100.0)
                    .clamp(0.0, 100.0) as u8
            })
            .unwrap_or(0);
        let repair_progress_pct = self
            .repairing_relic_id
            .as_ref()
            .and_then(|rid| cat.relics.iter().find(|r| &r.id == rid))
            .map(|def| {
                ((self.repair_progress_secs / (def.repair_secs as f64).max(1.0)) * 100.0)
                    .clamp(0.0, 100.0) as u8
            })
            .unwrap_or(0);

        let completed_sets = self.completed_sets();
        let topics = cat
            .research_topics
            .iter()
            .map(|t| Era3TopicViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                duration_secs: t.duration_secs,
                science_reward: t.science_reward,
                completed: self.completed_topics.iter().any(|c| c == &t.id),
                active: self.active_topic_id.as_deref() == Some(t.id.as_str()),
            })
            .collect();
        let relic_sets = cat
            .relic_sets
            .iter()
            .map(|s| {
                let relics = cat
                    .relics
                    .iter()
                    .filter(|r| r.set_id == s.id)
                    .map(|r| Era3RelicViewDto {
                        id: r.id.clone(),
                        name: r.name.clone(),
                        fragments_needed: r.fragments_needed,
                        repair_secs: r.repair_secs,
                        repaired: self.repaired_relics.iter().any(|x| x == &r.id),
                        repairing: self.repairing_relic_id.as_deref() == Some(r.id.as_str()),
                    })
                    .collect();
                Era3RelicSetViewDto {
                    id: s.id.clone(),
                    name: s.name.clone(),
                    bonus_key: s.bonus_key.clone(),
                    set_bonus: s.set_bonus,
                    completed: completed_sets.iter().any(|cs| cs == &s.id),
                    relics,
                }
            })
            .collect();

        Era3ResearchPanelDto {
            academy_level: self.academy_level,
            academy_name,
            next_academy_name: next_tier.map(|t| t.name.clone()),
            next_academy_cost: next_tier.map(|t| t.cost_town_coins),
            next_academy_min_pop: next_tier.map(|t| t.min_pop),
            active_topic_id: self.active_topic_id.clone(),
            topic_progress_pct,
            completed_topics: self.completed_topics.clone(),
            fragments_total: self.fragments_total,
            repairing_relic_id: self.repairing_relic_id.clone(),
            repair_progress_pct,
            repaired_relics: self.repaired_relics.clone(),
            completed_sets,
            topics,
            relic_sets,
        }
    }
}
