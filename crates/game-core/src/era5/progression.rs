use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::bignum::unified_compendium_multiplier;
use crate::compendium::CompendiumEntryState;

use super::catalog::{tech_compendium_catalog, E5MilestoneDef, E5TechDef, E5TrialDef};

pub const ELECTRIFICATION_REQUIRED_WORKFORCE: u32 = 700;
pub const ELECTRIFICATION_REQUIRED_TECHS: usize = 110;
pub const ELECTRIFICATION_REQUIRED_MEGAPROJECTS: usize = 6;
pub const ELECTRIFICATION_REQUIRED_WONDERS: usize = 1;
pub const ELECTRIFICATION_POUNDS_COST: f64 = 5_000_000.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era5ProgressionState {
    pub research_points: f64,
    pub culture_points: f64,
    pub unlocked_techs: Vec<String>,
    pub unlocked_inspirations: Vec<String>,
    pub claimed_milestones: Vec<String>,
    pub compendium_states: HashMap<String, CompendiumEntryState>,
    pub completed_trials: Vec<String>,
    pub electrification_charter_completed: bool,
    pub era6_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5TechViewDto {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    pub prereq_id: Option<String>,
    pub cost_research: f64,
    pub cost_culture: f64,
    pub cost_pounds: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Era5MilestoneMetrics {
    pub pounds_earned: f64,
    pub provinces_tier: f64,
    pub heavy_batches: f64,
    pub futures_trades: f64,
    pub railways_trains: f64,
    pub techs_unlocked: f64,
    pub frontier_stages: f64,
    pub voyage_islands: f64,
    pub diplomacy_museum: f64,
    pub wonders_projects: f64,
}

impl Era5MilestoneMetrics {
    pub fn value_for(&self, category: &str) -> f64 {
        match category {
            "pounds_earned" => self.pounds_earned,
            "provinces_tier" => self.provinces_tier,
            "heavy_batches" => self.heavy_batches,
            "futures_trades" => self.futures_trades,
            "railways_trains" => self.railways_trains,
            "techs_unlocked" => self.techs_unlocked,
            "frontier_stages" => self.frontier_stages,
            "voyage_islands" => self.voyage_islands,
            "diplomacy_museum" => self.diplomacy_museum,
            "wonders_projects" => self.wonders_projects,
            _ => 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5MilestoneViewDto {
    pub id: String,
    pub category: String,
    pub name: String,
    pub target_value: f64,
    pub current_value: f64,
    pub claimable: bool,
    pub reward_pounds: f64,
    pub claimed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5TechPanelDto {
    pub research_points: f64,
    pub culture_points: f64,
    pub unlocked_techs_count: usize,
    pub total_techs_count: usize,
    pub tech_output_mult: f64,
    pub unlocked_inspirations_count: usize,
    pub total_inspirations_count: usize,
    pub techs: Vec<Era5TechViewDto>,
    pub milestones: Vec<Era5MilestoneViewDto>,
    pub claimed_milestones_count: usize,
    pub total_milestones_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5CompendiumEntryViewDto {
    pub id: String,
    pub category: String,
    pub name: String,
    pub state: CompendiumEntryState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5TrialViewDto {
    pub id: String,
    pub name: String,
    pub reward_title: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5ClueViewDto {
    pub id: String,
    pub name: String,
    pub qty: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5CompendiumPanelDto {
    pub discovered_count: usize,
    pub hinted_count: usize,
    pub total_count: usize,
    pub compendium_mult: f64,
    pub clues: Vec<Era5ClueViewDto>,
    pub trials: Vec<Era5TrialViewDto>,
    pub electrification_charter_completed: bool,
    pub era6_ready: bool,
    pub electrification_requirements: Vec<String>,
    pub entries: Vec<Era5CompendiumEntryViewDto>,
}

pub fn find_tech(id: &str) -> Option<&'static E5TechDef> {
    tech_compendium_catalog().techs.iter().find(|t| t.id == id)
}

pub fn find_milestone(id: &str) -> Option<&'static E5MilestoneDef> {
    tech_compendium_catalog()
        .milestones
        .iter()
        .find(|m| m.id == id)
}

pub fn find_trial(id: &str) -> Option<&'static E5TrialDef> {
    tech_compendium_catalog().trials.iter().find(|t| t.id == id)
}

impl Era5ProgressionState {
    pub fn unlock_tech_check(&self, tech_id: &str) -> Result<&'static E5TechDef, String> {
        let def = find_tech(tech_id).ok_or_else(|| format!("未知邦国科技：{tech_id}"))?;
        if self.unlocked_techs.contains(&def.id) {
            return Err(format!("科技「{}」已研发", def.name));
        }
        if let Some(pid) = &def.prereq_id {
            if !self.unlocked_techs.contains(pid) {
                let pname = find_tech(pid).map(|t| t.name.as_str()).unwrap_or(pid);
                return Err(format!("需先研发前置科技「{pname}」"));
            }
        }
        if self.research_points + 1e-6 < def.cost_research {
            return Err(format!(
                "科研点数不足，研发「{}」需要 {:.0} 点（当前 {:.0}）",
                def.name, def.cost_research, self.research_points
            ));
        }
        if self.culture_points + 1e-6 < def.cost_culture {
            return Err(format!(
                "文化点数不足，研发「{}」需要 {:.0} 点（当前 {:.0}）",
                def.name, def.cost_culture, self.culture_points
            ));
        }
        Ok(def)
    }

    pub fn commit_unlock_tech(&mut self, def: &E5TechDef) {
        self.research_points = (self.research_points - def.cost_research).max(0.0);
        self.culture_points = (self.culture_points - def.cost_culture).max(0.0);
        if !self.unlocked_techs.contains(&def.id) {
            self.unlocked_techs.push(def.id.clone());
        }
        self.discover_entry(&format!("cmp_{}", def.id));
    }

    pub fn has_tech(&self, tech_id: &str) -> bool {
        self.unlocked_techs.iter().any(|id| id == tech_id)
    }

    pub fn tech_output_multiplier(&self) -> f64 {
        let mut add = 0.0_f64;
        for tid in &self.unlocked_techs {
            if let Some(def) = find_tech(tid) {
                add += def.bonus_val;
            }
        }
        1.0 + crate::bignum::softcap(add, 2.5, 0.5)
    }

    pub fn claim_milestone(
        &mut self,
        milestone_id: &str,
        metrics: &Era5MilestoneMetrics,
    ) -> Result<(String, f64), String> {
        let def = find_milestone(milestone_id)
            .ok_or_else(|| format!("未知时代 5 里程碑：{milestone_id}"))?;
        if self.claimed_milestones.contains(&def.id) {
            return Err(format!("里程碑「{}」已领取", def.name));
        }
        let cur = metrics.value_for(&def.category);
        if cur + 1e-6 < def.target_value {
            return Err(format!(
                "尚未达成里程碑「{}」（当前 {:.0} / 目标 {:.0}）",
                def.name, cur, def.target_value
            ));
        }
        self.claimed_milestones.push(def.id.clone());
        Ok((def.name.clone(), def.reward_pounds))
    }

    pub fn unlock_inspiration(&mut self, insp_id: &str) -> bool {
        if !self.unlocked_inspirations.iter().any(|id| id == insp_id) {
            self.unlocked_inspirations.push(insp_id.to_string());
            true
        } else {
            false
        }
    }

    pub fn discover_entry(&mut self, entry_id: &str) {
        self.compendium_states
            .insert(entry_id.to_string(), CompendiumEntryState::Discovered);
    }

    pub fn use_clue(
        &mut self,
        clue_id: &str,
        clues: &mut HashMap<String, u64>,
    ) -> Result<(String, f64), String> {
        let qty = clues.get(clue_id).copied().unwrap_or(0);
        if qty == 0 {
            return Err(format!("线索道具「{clue_id}」库存不足"));
        }
        if let Some(slot) = clues.get_mut(clue_id) {
            *slot -= 1;
        }
        let cat = tech_compendium_catalog();
        for entry in &cat.compendium {
            let st = self
                .compendium_states
                .get(&entry.id)
                .copied()
                .unwrap_or(CompendiumEntryState::Fog);
            if st == CompendiumEntryState::Fog {
                self.compendium_states
                    .insert(entry.id.clone(), CompendiumEntryState::Hinted);
                return Ok((format!("线索揭示未知图鉴：【{}】", entry.name), 0.0));
            }
        }
        // All entries revealed -> overflow converts to 2,500 pounds + 50 research.
        self.research_points += 50.0;
        Ok((
            "全部时代 5 图鉴均已揭示，线索溢出转化为 2,500 金镑与 50 科研点数".to_string(),
            2_500.0,
        ))
    }

    pub fn compendium_multiplier(&self) -> f64 {
        let disc = self
            .compendium_states
            .values()
            .filter(|s| **s == CompendiumEntryState::Discovered)
            .count();
        unified_compendium_multiplier(disc)
    }

    pub fn unlock_next_inspiration(&mut self) -> Option<String> {
        for insp in &tech_compendium_catalog().inspirations {
            if !self.unlocked_inspirations.contains(&insp.id) {
                self.unlocked_inspirations.push(insp.id.clone());
                return Some(insp.name.clone());
            }
        }
        None
    }

    pub fn complete_trial(
        &mut self,
        trial_id: &str,
        futures_profitable_closes: u64,
        era5_total_pounds_earned: f64,
        frontier_stage_cleared: u32,
        railways_built: usize,
        heavy_industry_batches: u64,
        workforce_cap: u32,
    ) -> Result<(String, String), String> {
        let def = find_trial(trial_id)
            .ok_or_else(|| format!("未知时代 5 试炼：{trial_id}"))?;
        if self.completed_trials.contains(&def.id) {
            return Err(format!("试炼「{}」已完成", def.name));
        }
        match def.id.as_str() {
            "global_financial_crisis" => {
                if futures_profitable_closes < 1 && era5_total_pounds_earned < 100_000.0 {
                    return Err("试炼「全球金融风暴」需至少完成 1 次期货盈利平仓或累计赚取 100,000 金镑".to_string());
                }
            }
            "six_nation_blockade" => {
                if frontier_stage_cleared < 50 || railways_built < 4 {
                    return Err(format!(
                        "试炼「六国围堵突围战」需边疆推进 ≥ 50 关（当前 {frontier_stage_cleared}）且铁路 ≥ 4 条（当前 {railways_built}）"
                    ));
                }
            }
            "polar_geothermal_defense" => {
                if heavy_industry_batches < 50 || workforce_cap < 500 {
                    return Err(format!(
                        "试炼「极寒地热能源保卫战」需重工生产 ≥ 50 批次（当前 {heavy_industry_batches}）且帝国编制 ≥ 500（当前 {workforce_cap}）"
                    ));
                }
            }
            _ => {}
        }
        self.completed_trials.push(def.id.clone());
        Ok((def.name.clone(), def.reward_title.clone()))
    }

    pub fn complete_electrification_charter(
        &mut self,
        workforce_cap: u32,
        has_emblem: bool,
        megaprojects_done: usize,
        wonders_done: usize,
        available_pounds: f64,
    ) -> Result<f64, String> {
        if self.electrification_charter_completed {
            return Err("【万国工业博览会与电气化跃迁】已完成".to_string());
        }
        if workforce_cap < ELECTRIFICATION_REQUIRED_WORKFORCE {
            return Err(format!(
                "帝国编制上限需 ≥ {ELECTRIFICATION_REQUIRED_WORKFORCE}（当前 {workforce_cap}）"
            ));
        }
        if self.unlocked_techs.len() < ELECTRIFICATION_REQUIRED_TECHS {
            return Err(format!(
                "需研发时代 5 科技 ≥ {ELECTRIFICATION_REQUIRED_TECHS} 项（当前 {}）",
                self.unlocked_techs.len()
            ));
        }
        if !has_emblem {
            return Err("需通关 100 关铁血边疆获得【帝国统一徽章】".to_string());
        }
        if megaprojects_done < ELECTRIFICATION_REQUIRED_MEGAPROJECTS {
            return Err(format!(
                "需建成全部 {ELECTRIFICATION_REQUIRED_MEGAPROJECTS} 座跨省国家大工程（当前 {megaprojects_done}/6）"
            ));
        }
        if wonders_done < ELECTRIFICATION_REQUIRED_WONDERS {
            return Err(format!(
                "需至少建成 {ELECTRIFICATION_REQUIRED_WONDERS} 座世界奇观（当前 {wonders_done}）"
            ));
        }
        if available_pounds + 1e-6 < ELECTRIFICATION_POUNDS_COST {
            return Err(format!(
                "国库金镑不足，需筹备 {ELECTRIFICATION_POUNDS_COST:.0} 金镑"
            ));
        }
        self.electrification_charter_completed = true;
        self.era6_ready = true;
        Ok(ELECTRIFICATION_POUNDS_COST)
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        polar_research_bonus_pct: u32,
        great_library_done: bool,
    ) {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return;
        }
        let focus_mult = if focus_energy >= 70.0 { 2.0 } else { 1.0 };
        let polar_mult = 1.0 + (polar_research_bonus_pct as f64 / 100.0);
        let lib_mult = if great_library_done { 2.0 } else { 1.0 };
        self.research_points += 6.0 * dt_secs * focus_mult * polar_mult * lib_mult;
        self.culture_points += 3.0 * dt_secs * focus_mult;
    }

    pub fn tech_panel(&self, metrics: &Era5MilestoneMetrics) -> Era5TechPanelDto {
        let cat = tech_compendium_catalog();
        let unlocked_set: HashSet<&str> =
            self.unlocked_techs.iter().map(|s| s.as_str()).collect();
        let claimed_set: HashSet<&str> =
            self.claimed_milestones.iter().map(|s| s.as_str()).collect();

        // Progressive tech reveal: unlocked + next researchable per branch.
        let techs = cat
            .techs
            .iter()
            .filter(|t| {
                if unlocked_set.contains(t.id.as_str()) {
                    return true;
                }
                match &t.prereq_id {
                    None => true,
                    Some(pid) => unlocked_set.contains(pid.as_str()),
                }
            })
            .map(|t| Era5TechViewDto {
                id: t.id.clone(),
                branch: t.branch.clone(),
                tier: t.tier,
                name: t.name.clone(),
                prereq_id: t.prereq_id.clone(),
                cost_research: t.cost_research,
                cost_culture: t.cost_culture,
                cost_pounds: t.cost_pounds,
                bonus_key: t.bonus_key.clone(),
                bonus_val: t.bonus_val,
                unlocked: unlocked_set.contains(t.id.as_str()),
            })
            .collect();

        // Progressive milestone reveal: all claimed + first unclaimed per category.
        let mut seen_unclaimed_cat: HashSet<&str> = HashSet::new();
        let milestones = cat
            .milestones
            .iter()
            .filter(|m| {
                if claimed_set.contains(m.id.as_str()) {
                    return true;
                }
                if seen_unclaimed_cat.contains(m.category.as_str()) {
                    false
                } else {
                    seen_unclaimed_cat.insert(m.category.as_str());
                    true
                }
            })
            .map(|m| {
                let claimed = claimed_set.contains(m.id.as_str());
                let current_value = metrics.value_for(&m.category);
                let claimable = !claimed && current_value + 1e-6 >= m.target_value;
                Era5MilestoneViewDto {
                    id: m.id.clone(),
                    category: m.category.clone(),
                    name: m.name.clone(),
                    target_value: m.target_value,
                    current_value,
                    claimable,
                    reward_pounds: m.reward_pounds,
                    claimed,
                }
            })
            .collect();

        Era5TechPanelDto {
            research_points: self.research_points,
            culture_points: self.culture_points,
            unlocked_techs_count: self.unlocked_techs.len(),
            total_techs_count: cat.techs.len(),
            tech_output_mult: self.tech_output_multiplier(),
            unlocked_inspirations_count: self.unlocked_inspirations.len(),
            total_inspirations_count: cat.inspirations.len(),
            techs,
            milestones,
            claimed_milestones_count: self.claimed_milestones.len(),
            total_milestones_count: cat.milestones.len(),
        }
    }

    pub fn compendium_panel(
        &self,
        clues: &HashMap<String, u64>,
        workforce_cap: u32,
        has_emblem: bool,
        megaprojects_done: usize,
        wonders_done: usize,
    ) -> Era5CompendiumPanelDto {
        let cat = tech_compendium_catalog();
        let mut discovered_count = 0_usize;
        let mut hinted_count = 0_usize;
        let entries = cat
            .compendium
            .iter()
            .map(|e| {
                let st = self
                    .compendium_states
                    .get(&e.id)
                    .copied()
                    .unwrap_or(CompendiumEntryState::Fog);
                match st {
                    CompendiumEntryState::Discovered => discovered_count += 1,
                    CompendiumEntryState::Hinted => hinted_count += 1,
                    CompendiumEntryState::Fog => {}
                }
                Era5CompendiumEntryViewDto {
                    id: e.id.clone(),
                    category: e.category.clone(),
                    name: e.name.clone(),
                    state: st,
                }
            })
            .collect();

        Era5CompendiumPanelDto {
            discovered_count,
            hinted_count,
            total_count: cat.compendium.len(),
            compendium_mult: self.compendium_multiplier(),
            clues: cat
                .clues
                .iter()
                .map(|c| Era5ClueViewDto {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    qty: clues.get(&c.id).copied().unwrap_or(0),
                })
                .collect(),
            trials: cat
                .trials
                .iter()
                .map(|t| Era5TrialViewDto {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    reward_title: t.reward_title.clone(),
                    completed: self.completed_trials.contains(&t.id),
                })
                .collect(),
            electrification_charter_completed: self.electrification_charter_completed,
            era6_ready: self.era6_ready,
            electrification_requirements: vec![
                format!(
                    "帝国编制上限 {workforce_cap}/{ELECTRIFICATION_REQUIRED_WORKFORCE}"
                ),
                format!(
                    "时代 5 科技 {}/{ELECTRIFICATION_REQUIRED_TECHS}",
                    self.unlocked_techs.len()
                ),
                format!(
                    "百关边疆【帝国统一徽章】{}",
                    if has_emblem { "✓" } else { "✗" }
                ),
                format!(
                    "跨省大工程 {megaprojects_done}/{ELECTRIFICATION_REQUIRED_MEGAPROJECTS}"
                ),
                format!(
                    "世界奇观 {wonders_done}/{ELECTRIFICATION_REQUIRED_WONDERS}"
                ),
                format!("筹备金镑 {ELECTRIFICATION_POUNDS_COST:.0}"),
            ],
            entries,
        }
    }
}
