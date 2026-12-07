use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::tech_compendium_catalog;

pub const FOUNDING_EXPO_GOLD_COST: f64 = 5_000_000.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era4ProgressionState {
    pub unlocked_techs: Vec<String>,
    pub unlocked_inspirations: Vec<String>,
    pub claimed_milestones: Vec<String>,
    pub hinted_compendium: Vec<String>,
    pub discovered_compendium: Vec<String>,
    pub completed_trials: Vec<String>,
    pub founding_expo_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4TechDto {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    pub science_cost: f64,
    pub culture_cost: f64,
    pub guild_gold_cost: f64,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4MilestoneDto {
    pub id: String,
    pub category: String,
    pub name: String,
    pub reward_guild_gold: f64,
    pub claimed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CompendiumCatDto {
    pub category: String,
    pub total: usize,
    pub hinted: usize,
    pub discovered: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4TrialDto {
    pub id: String,
    pub name: String,
    pub reward_title: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4FoundingCheckDto {
    pub label: String,
    pub current: String,
    pub target: String,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4ProgressionPanelDto {
    pub unlocked_techs_count: usize,
    pub total_techs_count: usize,
    pub unlocked_inspirations_count: usize,
    pub claimed_milestones_count: usize,
    #[serde(default)]
    pub total_milestones_count: usize,
    pub discovered_compendium_count: usize,
    pub hinted_compendium_count: usize,
    pub total_compendium_count: usize,
    pub compendium_mult: f64,
    pub tech_mult: f64,
    pub trial_mult: f64,
    pub founding_expo_completed: bool,
    pub founding_expo_ready: bool,
    pub founding_checks: Vec<Era4FoundingCheckDto>,
    pub techs: Vec<Era4TechDto>,
    pub milestones: Vec<Era4MilestoneDto>,
    pub compendium_categories: Vec<Era4CompendiumCatDto>,
    pub trials: Vec<Era4TrialDto>,
    pub clue_counts: HashMap<String, u64>,
}

impl Era4ProgressionState {
    pub fn tech_output_multiplier(&self) -> f64 {
        1.0 + (self.unlocked_techs.len() as f64) * 0.04
    }

    pub fn compendium_multiplier(&self) -> f64 {
        let raw = 1.0 + (self.discovered_compendium.len() as f64) * 0.02;
        if raw > 4.0 {
            4.0 + (raw - 4.0).powf(0.75)
        } else {
            raw
        }
    }

    pub fn trial_output_multiplier(&self) -> f64 {
        1.0 + (self.completed_trials.len() as f64) * 0.5
    }

    pub fn discover_entry(&mut self, comp_id: &str) {
        if !self.discovered_compendium.iter().any(|id| id == comp_id) {
            self.hinted_compendium.retain(|id| id != comp_id);
            self.discovered_compendium.push(comp_id.to_string());
        }
    }

    pub fn use_clue(
        &mut self,
        clue_id: &str,
        clues: &mut HashMap<String, u64>,
    ) -> Result<(Option<String>, f64, f64), String> {
        let cat = tech_compendium_catalog();
        if !cat.clues.iter().any(|c| c.id == clue_id) {
            return Err(format!("未知线索道具：{clue_id}"));
        }
        let cnt = clues.get(clue_id).copied().unwrap_or(0);
        if cnt == 0 {
            return Err("该类线索道具库存为 0".to_string());
        }
        if let Some(entry) = clues.get_mut(clue_id) {
            *entry -= 1;
            if *entry == 0 {
                clues.remove(clue_id);
            }
        }
        // 100% prioritize entries that are neither discovered nor hinted.
        if let Some(unknown) = cat.compendium.iter().find(|c| {
            !self.discovered_compendium.iter().any(|d| d == &c.id)
                && !self.hinted_compendium.iter().any(|h| h == &c.id)
        }) {
            self.hinted_compendium.push(unknown.id.clone());
            Ok((Some(unknown.name.clone()), 0.0, 0.0))
        } else {
            Ok((None, 25_000.0, 250.0))
        }
    }

    pub fn unlock_tech(
        &mut self,
        tech_id: &str,
        science_points: &mut f64,
        culture_points: &mut f64,
        guild_gold_avail: f64,
    ) -> Result<(String, f64), String> {
        let cat = tech_compendium_catalog();
        let idx = cat
            .techs
            .iter()
            .position(|t| t.id == tech_id)
            .ok_or_else(|| format!("未知城镇科技：{tech_id}"))?;
        let def = &cat.techs[idx];
        if self.unlocked_techs.iter().any(|id| id == tech_id) {
            return Err(format!("科技「{}」已研发完成", def.name));
        }
        if let Some(prev) = cat.techs[..idx].iter().rfind(|t| t.branch == def.branch) {
            if !self.unlocked_techs.iter().any(|id| id == &prev.id) {
                return Err(format!("需先研发前置科技「{}」", prev.name));
            }
        }
        if *science_points + 1e-6 < def.science_cost {
            return Err(format!(
                "科研点数不足，研发「{}」需 {:.0} 科研",
                def.name, def.science_cost
            ));
        }
        if *culture_points + 1e-6 < def.culture_cost {
            return Err(format!(
                "文化点数不足，研发「{}」需 {:.0} 文化",
                def.name, def.culture_cost
            ));
        }
        if guild_gold_avail + 1e-6 < def.guild_gold_cost {
            return Err(format!(
                "商埠金币不足，研发「{}」需 {:.0} 金币",
                def.name, def.guild_gold_cost
            ));
        }
        *science_points = (*science_points - def.science_cost).max(0.0);
        *culture_points = (*culture_points - def.culture_cost).max(0.0);
        self.unlocked_techs.push(def.id.clone());
        Ok((def.name.clone(), def.guild_gold_cost))
    }

    pub fn claim_milestone(&mut self, milestone_id: &str) -> Result<(String, f64), String> {
        let def = tech_compendium_catalog()
            .milestones
            .iter()
            .find(|m| m.id == milestone_id)
            .ok_or_else(|| format!("未知里程碑：{milestone_id}"))?;
        if self.claimed_milestones.iter().any(|id| id == milestone_id) {
            return Err(format!("里程碑「{}」已领取", def.name));
        }
        self.claimed_milestones.push(def.id.clone());
        Ok((def.name.clone(), def.reward_guild_gold))
    }

    pub fn complete_trial(&mut self, trial_id: &str) -> Result<String, String> {
        let def = tech_compendium_catalog()
            .trials
            .iter()
            .find(|t| t.id == trial_id)
            .ok_or_else(|| format!("未知时代 4 试炼：{trial_id}"))?;
        if self.completed_trials.iter().any(|id| id == trial_id) {
            return Err(format!("试炼「{}」已通关", def.name));
        }
        self.completed_trials.push(def.id.clone());
        Ok(def.reward_title.clone())
    }

    pub fn founding_expo_checks(
        &self,
        pop: u32,
        stage_cleared: u32,
        has_jade_seal: bool,
        prestige_count: u64,
        guilds_avg_level: f64,
        guild_gold: f64,
    ) -> Vec<Era4FoundingCheckDto> {
        let tech_cnt = self.unlocked_techs.len();
        vec![
            Era4FoundingCheckDto {
                label: "城镇市民上限 ≥ 3,500".to_string(),
                current: format!("{pop}"),
                target: "3500".to_string(),
                met: pop >= 3_500,
            },
            Era4FoundingCheckDto {
                label: "时代 4 科技 ≥ 100/200".to_string(),
                current: format!("{tech_cnt}"),
                target: "100".to_string(),
                met: tech_cnt >= 100,
            },
            Era4FoundingCheckDto {
                label: "通关 60 关远征并获【立国玉玺残片】".to_string(),
                current: format!("{stage_cleared}/60({})", if has_jade_seal { "已获" } else { "未获" }),
                target: "60/60(已获)".to_string(),
                met: stage_cleared >= 60 && has_jade_seal,
            },
            Era4FoundingCheckDto {
                label: "完成 ≥ 1 次【薪火传承】转生".to_string(),
                current: format!("{prestige_count}"),
                target: "1".to_string(),
                met: prestige_count >= 1,
            },
            Era4FoundingCheckDto {
                label: "六大行会平均声望 ≥ 6 级".to_string(),
                current: format!("{guilds_avg_level:.1}"),
                target: "6.0".to_string(),
                met: guilds_avg_level >= 6.0,
            },
            Era4FoundingCheckDto {
                label: "缴纳立国筹备商埠金币 5,000,000".to_string(),
                current: format!("{guild_gold:.0}"),
                target: "5000000".to_string(),
                met: guild_gold + 1e-6 >= FOUNDING_EXPO_GOLD_COST,
            },
        ]
    }

    pub fn panel_dto(
        &self,
        pop: u32,
        stage_cleared: u32,
        has_jade_seal: bool,
        prestige_count: u64,
        guilds_avg_level: f64,
        guild_gold: f64,
        clues: &HashMap<String, u64>,
    ) -> Era4ProgressionPanelDto {
        let cat = tech_compendium_catalog();
        let checks = self.founding_expo_checks(
            pop,
            stage_cleared,
            has_jade_seal,
            prestige_count,
            guilds_avg_level,
            guild_gold,
        );
        let founding_expo_ready = !self.founding_expo_completed && checks.iter().all(|c| c.met);

        let mut seen_unclaimed_branches: Vec<&str> = Vec::new();
        let techs = cat
            .techs
            .iter()
            .filter_map(|t| {
                let unlocked = self.unlocked_techs.iter().any(|id| id == &t.id);
                if !unlocked {
                    if seen_unclaimed_branches.iter().any(|b| *b == t.branch) {
                        return None;
                    }
                    seen_unclaimed_branches.push(t.branch.as_str());
                }
                Some(Era4TechDto {
                    id: t.id.clone(),
                    branch: t.branch.clone(),
                    tier: t.tier,
                    name: t.name.clone(),
                    science_cost: t.science_cost,
                    culture_cost: t.culture_cost,
                    guild_gold_cost: t.guild_gold_cost,
                    unlocked,
                })
            })
            .collect();

        let mut seen_unclaimed_cats: Vec<&str> = Vec::new();
        let milestones = cat
            .milestones
            .iter()
            .filter_map(|m| {
                let claimed = self.claimed_milestones.iter().any(|id| id == &m.id);
                if !claimed {
                    if seen_unclaimed_cats.iter().any(|c| *c == m.category) {
                        return None;
                    }
                    seen_unclaimed_cats.push(m.category.as_str());
                }
                Some(Era4MilestoneDto {
                    id: m.id.clone(),
                    category: m.category.clone(),
                    name: m.name.clone(),
                    reward_guild_gold: m.reward_guild_gold,
                    claimed,
                })
            })
            .collect();

        let mut cat_names: Vec<String> = Vec::new();
        for c in &cat.compendium {
            if !cat_names.iter().any(|x| x == &c.category) {
                cat_names.push(c.category.clone());
            }
        }
        let compendium_categories = cat_names
            .into_iter()
            .map(|cname| {
                let items: Vec<&str> = cat
                    .compendium
                    .iter()
                    .filter(|c| c.category == cname)
                    .map(|c| c.id.as_str())
                    .collect();
                let hinted = items
                    .iter()
                    .filter(|id| self.hinted_compendium.iter().any(|h| h == *id))
                    .count();
                let discovered = items
                    .iter()
                    .filter(|id| self.discovered_compendium.iter().any(|d| d == *id))
                    .count();
                Era4CompendiumCatDto {
                    category: cname,
                    total: items.len(),
                    hinted,
                    discovered,
                }
            })
            .collect();

        let trials = cat
            .trials
            .iter()
            .map(|t| Era4TrialDto {
                id: t.id.clone(),
                name: t.name.clone(),
                reward_title: t.reward_title.clone(),
                completed: self.completed_trials.iter().any(|id| id == &t.id),
            })
            .collect();

        Era4ProgressionPanelDto {
            unlocked_techs_count: self.unlocked_techs.len(),
            total_techs_count: cat.techs.len(),
            unlocked_inspirations_count: self.unlocked_inspirations.len(),
            claimed_milestones_count: self.claimed_milestones.len(),
            total_milestones_count: cat.milestones.len(),
            discovered_compendium_count: self.discovered_compendium.len(),
            hinted_compendium_count: self.hinted_compendium.len(),
            total_compendium_count: cat.compendium.len(),
            compendium_mult: self.compendium_multiplier(),
            tech_mult: self.tech_output_multiplier(),
            trial_mult: self.trial_output_multiplier(),
            founding_expo_completed: self.founding_expo_completed,
            founding_expo_ready,
            founding_checks: checks,
            techs,
            milestones,
            compendium_categories,
            trials,
            clue_counts: clues.clone(),
        }
    }
}
