use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::era3::catalog::automation_tech_compendium_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era3ProgressionState {
    pub unlocked_techs: Vec<String>,
    pub unlocked_inspirations: Vec<String>,
    pub claimed_milestones: Vec<String>,
    pub hinted_compendium: Vec<String>,
    pub discovered_compendium: Vec<String>,
    pub completed_trials: Vec<String>,
    pub town_charter_completed: bool,
    pub armillary_relic_owned: bool,
    pub era4_gate_lit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3TechViewDto {
    pub id: String,
    pub branch: String,
    pub name: String,
    pub science_cost: f64,
    pub town_coins_cost: f64,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3ClueViewDto {
    pub id: String,
    pub name: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3CompendiumCatDto {
    pub category: String,
    pub label: String,
    pub discovered: usize,
    pub hinted: usize,
    pub total: usize,
    pub multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3TrialViewDto {
    pub id: String,
    pub name: String,
    pub reward_title: String,
    pub requirement_text: String,
    pub ready: bool,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3CharterCheckDto {
    pub label: String,
    pub current_text: String,
    pub target_text: String,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3ProgressionPanelDto {
    pub unlocked_techs_count: usize,
    pub total_techs_count: usize,
    pub unlocked_inspirations_count: usize,
    pub total_inspirations_count: usize,
    pub claimed_milestones_count: usize,
    pub total_milestones_count: usize,
    pub hinted_compendium_count: usize,
    pub discovered_compendium_count: usize,
    pub total_compendium_count: usize,
    pub completed_trials: Vec<String>,
    pub town_charter_completed: bool,
    pub armillary_relic_owned: bool,
    pub era4_gate_lit: bool,
    pub tech_output_multiplier: f64,
    pub techs: Vec<Era3TechViewDto>,
    pub clues: Vec<Era3ClueViewDto>,
    pub compendium_categories: Vec<Era3CompendiumCatDto>,
    pub trials: Vec<Era3TrialViewDto>,
    pub town_charter_checks: Vec<Era3CharterCheckDto>,
}

impl Era3ProgressionState {
    pub fn validate_unlock_tech(&self, tech_id: &str) -> Result<(String, f64, f64), String> {
        let cat = automation_tech_compendium_catalog();
        let idx = cat
            .techs
            .iter()
            .position(|t| t.id == tech_id)
            .ok_or_else(|| format!("未知村落科技：{tech_id}"))?;
        let def = &cat.techs[idx];
        if self.unlocked_techs.iter().any(|t| t == tech_id) {
            return Err(format!("科技「{}」已研发", def.name));
        }
        if let Some(prev) = cat.techs[..idx]
            .iter()
            .rfind(|t| t.branch == def.branch)
        {
            if !self.unlocked_techs.iter().any(|t| t == &prev.id) {
                return Err(format!("需先研发前置科技「{}」", prev.name));
            }
        }
        Ok((def.name.clone(), def.science_cost, def.town_coins_cost))
    }

    pub fn record_tech(&mut self, tech_id: &str) {
        if !self.unlocked_techs.iter().any(|t| t == tech_id) {
            self.unlocked_techs.push(tech_id.to_string());
        }
    }

    pub fn tech_output_multiplier(&self) -> f64 {
        1.0 + (self.unlocked_techs.len() as f64) * 0.06
    }

    /// Unified compendium multiplier for a category.
    pub fn compendium_category_multiplier(&self, category: &str) -> f64 {
        let cat = automation_tech_compendium_catalog();
        let cnt = cat
            .compendium
            .iter()
            .filter(|e| e.category == category)
            .filter(|e| self.discovered_compendium.iter().any(|d| d == &e.id))
            .count();
        crate::bignum::unified_compendium_multiplier(cnt)
    }

    pub fn discover_entry(&mut self, entry_id: &str) -> bool {
        if !automation_tech_compendium_catalog()
            .compendium
            .iter()
            .any(|e| e.id == entry_id)
        {
            return false;
        }
        self.hinted_compendium.retain(|h| h != entry_id);
        if !self.discovered_compendium.iter().any(|d| d == entry_id) {
            self.discovered_compendium.push(entry_id.to_string());
            true
        } else {
            false
        }
    }

    pub fn discover_by_category_index(&mut self, category: &str, index: usize) -> bool {
        let cat = automation_tech_compendium_catalog();
        let matching: Vec<&str> = cat
            .compendium
            .iter()
            .filter(|e| e.category == category)
            .map(|e| e.id.as_str())
            .collect();
        if matching.is_empty() {
            return false;
        }
        let target_id = matching[index % matching.len()].to_string();
        self.discover_entry(&target_id)
    }

    pub fn discover_up_to_in_category(&mut self, category: &str, count: usize) {
        if count == 0 {
            return;
        }
        let cat = automation_tech_compendium_catalog();
        let matching: Vec<String> = cat
            .compendium
            .iter()
            .filter(|e| e.category == category)
            .take(count)
            .map(|e| e.id.clone())
            .collect();
        for eid in matching {
            self.discover_entry(&eid);
        }
    }

    pub fn average_compendium_multiplier(&self) -> f64 {
        static CAT_INDEX: OnceLock<HashMap<String, usize>> = OnceLock::new();
        const CATS: [&str; 7] = [
            "villager_elder",
            "wilderness_fish",
            "metallurgy",
            "hydro_ship",
            "market_tonic",
            "relic_frag",
            "militia_foe",
        ];
        let index = CAT_INDEX.get_or_init(|| {
            let cat = automation_tech_compendium_catalog();
            let mut map = HashMap::with_capacity(cat.compendium.len());
            for entry in &cat.compendium {
                if let Some(pos) = CATS.iter().position(|c| *c == entry.category) {
                    map.insert(entry.id.clone(), pos);
                }
            }
            map
        });
        let mut counts = [0_usize; 7];
        for id in &self.discovered_compendium {
            if let Some(&pos) = index.get(id) {
                counts[pos] += 1;
            }
        }
        let sum: f64 = counts
            .iter()
            .map(|&cnt| crate::bignum::unified_compendium_multiplier(cnt))
            .sum();
        sum / (CATS.len() as f64)
    }

    /// 100% prioritizes revealing an unknown (Fog) entry into Hinted; returns None if all revealed.
    pub fn use_clue(&mut self, clue_id: &str) -> Result<Option<String>, String> {
        let valid = automation_tech_compendium_catalog()
            .clues
            .iter()
            .any(|c| c.id == clue_id);
        if !valid {
            return Err(format!("未知线索道具：{clue_id}"));
        }
        let cat = automation_tech_compendium_catalog();
        let unknown = cat.compendium.iter().find(|e| {
            !self.discovered_compendium.iter().any(|d| d == &e.id)
                && !self.hinted_compendium.iter().any(|h| h == &e.id)
        });
        if let Some(entry) = unknown {
            self.hinted_compendium.push(entry.id.clone());
            Ok(Some(entry.id.clone()))
        } else {
            Ok(None)
        }
    }

    pub fn claim_milestone(&mut self, milestone_id: &str, progress_score: u64) -> Result<f64, String> {
        let cat = automation_tech_compendium_catalog();
        let idx = cat
            .milestones
            .iter()
            .position(|m| m.id == milestone_id)
            .ok_or_else(|| format!("未知里程碑：{milestone_id}"))?;
        if self.claimed_milestones.iter().any(|m| m == milestone_id) {
            return Err("该里程碑奖励已领取".to_string());
        }
        let req_score = ((idx as u64) + 1) * 2;
        if progress_score < req_score {
            return Err(format!(
                "里程碑进度不足（需综合进度 {req_score}，当前 {progress_score}）"
            ));
        }
        self.claimed_milestones.push(milestone_id.to_string());
        Ok(1_000.0 * ((idx + 1) as f64))
    }

    pub fn claim_all_milestones(&mut self, progress_score: u64) -> (usize, f64) {
        let cat = automation_tech_compendium_catalog();
        let mut count = 0_usize;
        let mut coins = 0.0;
        for (idx, m) in cat.milestones.iter().enumerate() {
            let req_score = ((idx as u64) + 1) * 2;
            if progress_score >= req_score && !self.claimed_milestones.iter().any(|c| c == &m.id) {
                self.claimed_milestones.push(m.id.clone());
                count += 1;
                coins += 1_000.0 * ((idx + 1) as f64);
            }
        }
        (count, coins)
    }

    pub fn complete_trial(
        &mut self,
        trial_id: &str,
        hydro_kw: u32,
        combat_stage: u32,
        metallurgy_batches: u64,
    ) -> Result<(String, String), String> {
        let def = automation_tech_compendium_catalog()
            .trials
            .iter()
            .find(|t| t.id == trial_id)
            .ok_or_else(|| format!("未知时代 3 试炼：{trial_id}"))?;
        if self.completed_trials.iter().any(|t| t == trial_id) {
            return Err(format!("试炼「{}」已通关", def.name));
        }
        let ok = match trial_id {
            "trial_flood" => hydro_kw >= 200,
            "trial_bandit" => combat_stage >= 30,
            "trial_infra" => metallurgy_batches >= 100,
            _ => false,
        };
        if !ok {
            return Err(format!("试炼「{}」通关条件尚未达成", def.name));
        }
        self.completed_trials.push(trial_id.to_string());
        Ok((def.name.clone(), def.reward_title.clone()))
    }

    pub fn complete_town_charter(
        &mut self,
        pop_cap: u32,
        combat_stage: u32,
        repaired_relics: usize,
        town_coins: f64,
    ) -> Result<f64, String> {
        if self.town_charter_completed {
            return Err("【石砌市政厅与建镇特许】已通过".to_string());
        }
        if pop_cap < 300
            || self.unlocked_techs.len() < 90
            || combat_stage < 40
            || repaired_relics < 18
            || self.completed_trials.len() < 3
            || town_coins < 5_000_000.0
        {
            return Err("建镇毕业大考 6 项硬性条件尚未全部达成（人口≥300、科技≥90、清剿40关、圣物≥18、3试炼全通、通宝≥5M）".to_string());
        }
        self.town_charter_completed = true;
        self.armillary_relic_owned = true;
        self.era4_gate_lit = true;
        Ok(5_000_000.0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn check_inspirations(
        &mut self,
        pop_cap: u32,
        vintages: u64,
        topics_done: usize,
        relics_done: usize,
        rules_cnt: usize,
        stable_secs: f64,
    ) {
        let has_flood = self.completed_trials.iter().any(|t| t == "trial_flood");
        let has_infra = self.completed_trials.iter().any(|t| t == "trial_infra");
        let has_bandit = self.completed_trials.iter().any(|t| t == "trial_bandit");
        let mut unlock = |id: &str| {
            if !self.unlocked_inspirations.iter().any(|x| x == id) {
                self.unlocked_inspirations.push(id.to_string());
            }
        };
        if pop_cap >= 300 {
            unlock("e3_insp_01");
        }
        if vintages >= 100 {
            unlock("e3_insp_02");
        }
        if has_flood {
            unlock("e3_insp_23");
        }
        if has_infra {
            unlock("e3_insp_27");
        }
        if topics_done >= 16 {
            unlock("e3_insp_31");
        }
        if relics_done >= 36 {
            unlock("e3_insp_33");
        }
        if has_bandit {
            unlock("e3_insp_35");
        }
        if rules_cnt > 40 && stable_secs >= 172_800.0 {
            unlock("e3_insp_39");
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn panel_dto(
        &self,
        clues_map: &HashMap<String, u64>,
        pop_cap: u32,
        combat_stage: u32,
        repaired_relics: usize,
        town_coins: f64,
        hydro_kw: u32,
        metallurgy_batches: u64,
    ) -> Era3ProgressionPanelDto {
        let cat = automation_tech_compendium_catalog();
        let mut seen_unclaimed_branches: Vec<&str> = Vec::new();
        let techs = cat
            .techs
            .iter()
            .filter_map(|t| {
                let unlocked = self.unlocked_techs.iter().any(|u| u == &t.id);
                if !unlocked {
                    if seen_unclaimed_branches.iter().any(|b| *b == t.branch) {
                        return None;
                    }
                    seen_unclaimed_branches.push(t.branch.as_str());
                }
                Some(Era3TechViewDto {
                    id: t.id.clone(),
                    branch: t.branch.clone(),
                    name: t.name.clone(),
                    science_cost: t.science_cost,
                    town_coins_cost: t.town_coins_cost,
                    unlocked,
                })
            })
            .collect();
        let clues = cat
            .clues
            .iter()
            .map(|c| Era3ClueViewDto {
                id: c.id.clone(),
                name: c.name.clone(),
                count: clues_map.get(&c.id).copied().unwrap_or(0),
            })
            .collect();
        const CAT_LABELS: [(&str, &str); 7] = [
            ("villager_elder", "村民与乡贤"),
            ("wilderness_fish", "野外矿木与河鱼"),
            ("metallurgy", "冶金铁匠窑炉"),
            ("hydro_ship", "水力设施与船只"),
            ("market_tonic", "奇货游商与汤剂"),
            ("relic_frag", "圣物残片与课题"),
            ("militia_foe", "民兵清剿与村规"),
        ];
        let compendium_categories = CAT_LABELS
            .iter()
            .map(|(cid, label)| {
                let entries: Vec<&str> = cat
                    .compendium
                    .iter()
                    .filter(|e| e.category == *cid)
                    .map(|e| e.id.as_str())
                    .collect();
                let total = entries.len();
                let discovered = entries
                    .iter()
                    .filter(|eid| self.discovered_compendium.iter().any(|d| d == *eid))
                    .count();
                let hinted = entries
                    .iter()
                    .filter(|eid| self.hinted_compendium.iter().any(|h| h == *eid))
                    .count();
                Era3CompendiumCatDto {
                    category: (*cid).to_string(),
                    label: (*label).to_string(),
                    discovered,
                    hinted,
                    total,
                    multiplier: self.compendium_category_multiplier(cid),
                }
            })
            .collect();
        let trials = cat
            .trials
            .iter()
            .map(|t| {
                let (requirement_text, ready) = match t.id.as_str() {
                    "trial_flood" => (
                        format!("水力有效输出 ≥ 200 kW（当前 {hydro_kw} kW）"),
                        hydro_kw >= 200,
                    ),
                    "trial_bandit" => (
                        format!("民兵清剿 ≥ 30 关（当前 {combat_stage} 关）"),
                        combat_stage >= 30,
                    ),
                    "trial_infra" => (
                        format!("重作坊累计生产 ≥ 100 批（当前 {metallurgy_batches} 批）"),
                        metallurgy_batches >= 100,
                    ),
                    _ => ("未知条件".to_string(), false),
                };
                Era3TrialViewDto {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    reward_title: t.reward_title.clone(),
                    requirement_text,
                    ready,
                    completed: self.completed_trials.iter().any(|c| c == &t.id),
                }
            })
            .collect();
        let town_charter_checks = vec![
            Era3CharterCheckDto {
                label: "村落人口上限".to_string(),
                current_text: format!("{pop_cap}"),
                target_text: "300".to_string(),
                met: pop_cap >= 300,
            },
            Era3CharterCheckDto {
                label: "村落科技研发".to_string(),
                current_text: format!("{}", self.unlocked_techs.len()),
                target_text: "90".to_string(),
                met: self.unlocked_techs.len() >= 90,
            },
            Era3CharterCheckDto {
                label: "民兵野外清剿".to_string(),
                current_text: format!("第{combat_stage}关"),
                target_text: "第40关".to_string(),
                met: combat_stage >= 40,
            },
            Era3CharterCheckDto {
                label: "修复远古圣物".to_string(),
                current_text: format!("{repaired_relics}"),
                target_text: "18".to_string(),
                met: repaired_relics >= 18,
            },
            Era3CharterCheckDto {
                label: "时代 3 专属试炼".to_string(),
                current_text: format!("{}/3", self.completed_trials.len()),
                target_text: "3/3".to_string(),
                met: self.completed_trials.len() >= 3,
            },
            Era3CharterCheckDto {
                label: "缴纳建镇通宝".to_string(),
                current_text: BigNumber::from_f64(town_coins).format_short(),
                target_text: "5.00M".to_string(),
                met: town_coins >= 5_000_000.0,
            },
        ];
        Era3ProgressionPanelDto {
            unlocked_techs_count: self.unlocked_techs.len(),
            total_techs_count: cat.techs.len(),
            unlocked_inspirations_count: self.unlocked_inspirations.len(),
            total_inspirations_count: cat.inspirations.len(),
            claimed_milestones_count: self.claimed_milestones.len(),
            total_milestones_count: cat.milestones.len(),
            hinted_compendium_count: self.hinted_compendium.len(),
            discovered_compendium_count: self.discovered_compendium.len(),
            total_compendium_count: cat.compendium.len(),
            completed_trials: self.completed_trials.clone(),
            town_charter_completed: self.town_charter_completed,
            armillary_relic_owned: self.armillary_relic_owned,
            era4_gate_lit: self.era4_gate_lit,
            tech_output_multiplier: self.tech_output_multiplier(),
            techs,
            clues,
            compendium_categories,
            trials,
            town_charter_checks,
        }
    }
}
