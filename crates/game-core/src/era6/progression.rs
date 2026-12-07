use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::bignum::unified_compendium_multiplier;
use crate::compendium::CompendiumEntryState;

use super::catalog::{tech_compendium_catalog, E6MilestoneDef, E6TechDef, E6TrialDef};

pub const SPARK_REQUIRED_WORKFORCE: u32 = 3_000;
pub const SPARK_REQUIRED_TECHS: usize = 130;
pub const SPARK_REQUIRED_EXPEDITION_STAGE: u32 = 150;
pub const SPARK_REQUIRED_WONDERS: usize = 8;
pub const SPARK_REQUIRED_CHALLENGES: usize = 2;
pub const SPARK_REQUIRED_TOWER_STAGE: u8 = 12;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era6ProgressionState {
    pub unlocked_techs: Vec<String>,
    pub unlocked_inspirations: Vec<String>,
    pub claimed_milestones: Vec<String>,
    pub compendium_states: HashMap<String, CompendiumEntryState>,
    pub clues: HashMap<String, u64>,
    pub completed_trials: Vec<String>,
    pub multiverse_endgame_completed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Era6MilestoneMetrics {
    pub credits_earned: f64,
    pub flops_total: f64,
    pub grid_mw: f64,
    pub farm_layers: f64,
    pub expedition_stage: f64,
    pub wonders_stages: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6TechViewDto {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    pub prereq_id: Option<String>,
    pub cost_research: f64,
    pub cost_culture: f64,
    pub cost_flops: f64,
    pub cost_credits: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub unlocked: bool,
    pub can_unlock: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6MilestoneViewDto {
    pub id: String,
    pub category: String,
    pub name: String,
    pub target_value: f64,
    pub current_value: f64,
    pub reward_credits: f64,
    pub claimed: bool,
    pub claimable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6TrialViewDto {
    pub id: String,
    pub name: String,
    pub reward_title: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6TechPanelDto {
    pub unlocked_count: usize,
    pub total_count: usize,
    pub research_points: f64,
    pub culture_points: f64,
    pub flops_reserve: f64,
    pub techs: Vec<Era6TechViewDto>,
    pub milestones: Vec<Era6MilestoneViewDto>,
    pub claimed_milestones_count: usize,
    pub total_milestones_count: usize,
    pub unlocked_inspirations_count: usize,
    pub total_inspirations_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6CompendiumPanelDto {
    pub discovered_count: usize,
    pub hinted_count: usize,
    pub total_count: usize,
    pub bonus_per_entry_pct: f64,
    pub compendium_multiplier: f64,
    pub world_expo_multiplier: f64,
    pub clues: HashMap<String, u64>,
    pub trials: Vec<Era6TrialViewDto>,
    pub completed_trials_count: usize,
    pub multiverse_endgame_completed: bool,
}

impl Era6ProgressionState {
    pub fn has_tech(&self, tech_id: &str) -> bool {
        self.unlocked_techs.iter().any(|t| t == tech_id)
    }

    pub fn tech_multiplier(&self, bonus_key: &str) -> f64 {
        static TECH_INDEX: OnceLock<HashMap<String, (String, f64)>> = OnceLock::new();
        let index = TECH_INDEX.get_or_init(|| {
            let cat = tech_compendium_catalog();
            let mut map = HashMap::with_capacity(cat.techs.len());
            for t in &cat.techs {
                map.insert(t.id.clone(), (t.bonus_key.clone(), t.bonus_val));
            }
            map
        });
        let mut add = 0.0;
        for tid in &self.unlocked_techs {
            if let Some((key, val)) = index.get(tid) {
                if key == bonus_key {
                    add += *val;
                }
            }
        }
        1.0 + add
    }

    pub fn discover_entry(&mut self, entry_id: &str) {
        self.compendium_states
            .insert(entry_id.to_string(), CompendiumEntryState::Discovered);
    }

    pub fn compendium_counts(&self) -> (usize, usize, usize) {
        let cat = tech_compendium_catalog();
        let total = cat.compendium.len();
        let discovered = self
            .compendium_states
            .values()
            .filter(|s| **s == CompendiumEntryState::Discovered)
            .count();
        let hinted = self
            .compendium_states
            .values()
            .filter(|s| **s == CompendiumEntryState::Hinted)
            .count();
        (discovered, hinted, total)
    }

    /// Strict unified softcap compendium multiplier (800 entries converge at ~4.96x, <= 5.0x).
    pub fn compendium_multiplier(
        &self,
        _expo_completed: bool,
        _total_game_compendium: usize,
    ) -> f64 {
        let (discovered, _, _) = self.compendium_counts();
        unified_compendium_multiplier(discovered)
    }

    /// Independent World Expo Pavilion multiplier: activates at >= 2,000 total compendium entries.
    /// Base cap 2.5x; with inspiration `e6_insp_16` (《万国收藏家》) cap rises to 3.0x.
    pub fn world_expo_multiplier(
        &self,
        expo_completed: bool,
        total_game_compendium: usize,
    ) -> f64 {
        if !expo_completed || total_game_compendium < 2_000 {
            return 1.0;
        }
        let collector_inspired = self
            .unlocked_inspirations
            .iter()
            .any(|i| i == "e6_insp_16");
        let cap = if collector_inspired { 2.0 } else { 1.5 };
        1.0 + ((total_game_compendium as f64) / 2_000.0).min(cap)
    }

    pub fn unlock_tech(
        &mut self,
        tech_id: &str,
        research: &mut f64,
        culture: &mut f64,
        flops: &mut f64,
        current_credits: f64,
    ) -> Result<(String, f64), String> {
        let cat = tech_compendium_catalog();
        let def: &E6TechDef = cat
            .techs
            .iter()
            .find(|t| t.id == tech_id)
            .ok_or_else(|| format!("未知时代 6 科技：{tech_id}"))?;
        if self.has_tech(tech_id) {
            return Err(format!("科技「{}」已研发", def.name));
        }
        if let Some(prereq) = &def.prereq_id {
            if !self.has_tech(prereq) {
                return Err(format!("需先研发前置科技「{prereq}」"));
            }
        }
        if *research + 1e-6 < def.cost_research {
            return Err(format!("科研点数不足，需要 {:.0}", def.cost_research));
        }
        if *culture + 1e-6 < def.cost_culture {
            return Err(format!("文化点数不足，需要 {:.0}", def.cost_culture));
        }
        if *flops + 1e-6 < def.cost_flops {
            return Err(format!("全球算力 FLOPS 不足，需要 {:.0}", def.cost_flops));
        }
        if current_credits + 1e-6 < def.cost_credits {
            return Err(format!("全球信用点不足，需要 {:.0}", def.cost_credits));
        }
        *research -= def.cost_research;
        *culture -= def.cost_culture;
        *flops -= def.cost_flops;
        self.unlocked_techs.push(def.id.clone());
        Ok((def.name.clone(), def.cost_credits))
    }

    /// Progressive reveal: unlocked techs + next available tech per branch.
    pub fn visible_techs(
        &self,
        research: f64,
        culture: f64,
        flops: f64,
        current_credits: f64,
    ) -> Vec<Era6TechViewDto> {
        let cat = tech_compendium_catalog();
        let mut next_per_branch: HashSet<String> = HashSet::new();
        for t in &cat.techs {
            if !self.has_tech(&t.id) {
                let prereq_ok = t
                    .prereq_id
                    .as_ref()
                    .map(|p| self.has_tech(p))
                    .unwrap_or(true);
                if prereq_ok && !next_per_branch.contains(&t.branch) {
                    next_per_branch.insert(t.branch.clone());
                    // mark by checking below
                }
            }
        }

        let mut shown_next_branches: HashSet<String> = HashSet::new();
        let mut out = Vec::new();
        for t in &cat.techs {
            let unlocked = self.has_tech(&t.id);
            let prereq_ok = t
                .prereq_id
                .as_ref()
                .map(|p| self.has_tech(p))
                .unwrap_or(true);
            let is_next = !unlocked && prereq_ok && !shown_next_branches.contains(&t.branch);
            if unlocked || is_next {
                if is_next {
                    shown_next_branches.insert(t.branch.clone());
                }
                let can_unlock = is_next
                    && research + 1e-6 >= t.cost_research
                    && culture + 1e-6 >= t.cost_culture
                    && flops + 1e-6 >= t.cost_flops
                    && current_credits + 1e-6 >= t.cost_credits;
                out.push(Era6TechViewDto {
                    id: t.id.clone(),
                    branch: t.branch.clone(),
                    tier: t.tier,
                    name: t.name.clone(),
                    prereq_id: t.prereq_id.clone(),
                    cost_research: t.cost_research,
                    cost_culture: t.cost_culture,
                    cost_flops: t.cost_flops,
                    cost_credits: t.cost_credits,
                    bonus_key: t.bonus_key.clone(),
                    bonus_val: t.bonus_val,
                    unlocked,
                    can_unlock,
                });
            }
        }
        out
    }

    fn metric_value(metrics: &Era6MilestoneMetrics, category: &str) -> f64 {
        match category {
            "credits" => metrics.credits_earned,
            "flops" => metrics.flops_total,
            "grid" => metrics.grid_mw,
            "farm" => metrics.farm_layers,
            "expedition" => metrics.expedition_stage,
            "wonders" => metrics.wonders_stages,
            _ => 0.0,
        }
    }

    pub fn visible_milestones(&self, metrics: &Era6MilestoneMetrics) -> Vec<Era6MilestoneViewDto> {
        let cat = tech_compendium_catalog();
        let mut active_cat: HashSet<String> = HashSet::new();
        let mut out = Vec::new();
        for m in &cat.milestones {
            let claimed = self.claimed_milestones.iter().any(|id| id == &m.id);
            let is_next = !claimed && !active_cat.contains(&m.category);
            if claimed || is_next {
                if is_next {
                    active_cat.insert(m.category.clone());
                }
                let cur = Self::metric_value(metrics, &m.category);
                out.push(Era6MilestoneViewDto {
                    id: m.id.clone(),
                    category: m.category.clone(),
                    name: m.name.clone(),
                    target_value: m.target_value,
                    current_value: cur,
                    reward_credits: m.reward_credits,
                    claimed,
                    claimable: is_next && cur + 1e-6 >= m.target_value,
                });
            }
        }
        out
    }

    pub fn claim_milestone(
        &mut self,
        milestone_id: &str,
        metrics: &Era6MilestoneMetrics,
    ) -> Result<(String, f64), String> {
        let cat = tech_compendium_catalog();
        let def: &E6MilestoneDef = cat
            .milestones
            .iter()
            .find(|m| m.id == milestone_id)
            .ok_or_else(|| format!("未知时代 6 里程碑：{milestone_id}"))?;
        if self.claimed_milestones.iter().any(|id| id == milestone_id) {
            return Err(format!("里程碑「{}」已领取", def.name));
        }
        // Must claim previous milestone in same category first
        if let Some(prev) = cat
            .milestones
            .iter()
            .take_while(|m| m.id != milestone_id)
            .filter(|m| m.category == def.category)
            .last()
        {
            if !self.claimed_milestones.iter().any(|id| id == &prev.id) {
                return Err(format!("需先领取前置里程碑「{}」", prev.name));
            }
        }
        let cur = Self::metric_value(metrics, &def.category);
        if cur + 1e-6 < def.target_value {
            return Err(format!(
                "尚未达成「{}」目标（{cur:.0}/{:.0}）",
                def.name, def.target_value
            ));
        }
        self.claimed_milestones.push(def.id.clone());
        Ok((def.name.clone(), def.reward_credits))
    }

    pub fn unlock_inspiration(&mut self, insp_id: &str) -> bool {
        let cat = tech_compendium_catalog();
        if !cat.inspirations.iter().any(|i| i.id == insp_id) {
            return false;
        }
        if !self.unlocked_inspirations.iter().any(|i| i == insp_id) {
            self.unlocked_inspirations.push(insp_id.to_string());
            return true;
        }
        false
    }

    pub fn use_clue(&mut self, clue_id: &str) -> Result<(String, f64, f64), String> {
        let count = self.clues.get(clue_id).copied().unwrap_or(0);
        if count == 0 {
            return Err(format!("线索道具「{clue_id}」库存不足"));
        }
        *self.clues.entry(clue_id.to_string()).or_insert(0) -= 1;

        let cat = tech_compendium_catalog();
        // 100% prioritize Unknown entries first
        if let Some(entry) = cat
            .compendium
            .iter()
            .find(|c| !self.compendium_states.contains_key(&c.id))
        {
            self.compendium_states
                .insert(entry.id.clone(), CompendiumEntryState::Hinted);
            return Ok((format!("线索揭示未知档案「{}」", entry.name), 0.0, 0.0));
        }
        // Then upgrade Hinted -> Discovered
        if let Some(entry) = cat.compendium.iter().find(|c| {
            self.compendium_states.get(&c.id) == Some(&CompendiumEntryState::Hinted)
        }) {
            self.compendium_states
                .insert(entry.id.clone(), CompendiumEntryState::Discovered);
            return Ok((format!("线索点亮档案「{}」", entry.name), 0.0, 0.0));
        }
        // Overflow converts to Global Credits + FLOPS
        Ok((
            "时代 6 图鉴已全部揭示，线索溢出转化为 50,000 信用点与 25,000 FLOPS".to_string(),
            50_000.0,
            25_000.0,
        ))
    }

    pub fn complete_trial(
        &mut self,
        trial_id: &str,
        zero_carbon_utopia_active: bool,
        compute_tier: u8,
        ai_optimizer_enabled: bool,
        workforce_cap: u32,
        expedition_stage: u32,
        completed_wonders: usize,
    ) -> Result<(String, String), String> {
        let cat = tech_compendium_catalog();
        let def: &E6TrialDef = cat
            .trials
            .iter()
            .find(|t| t.id == trial_id)
            .ok_or_else(|| format!("未知终极试炼：{trial_id}"))?;
        if self.completed_trials.iter().any(|t| t == trial_id) {
            return Err(format!("试炼「{}」已通关", def.name));
        }
        match trial_id {
            "trial_carbon_countdown" => {
                if !zero_carbon_utopia_active {
                    return Err("需先达成【零碳乌托邦】才可通过「全球碳中和倒计时」".to_string());
                }
            }
            "trial_compute_runaway" => {
                if compute_tier < 4 || !ai_optimizer_enabled {
                    return Err(
                        "需先建成 4 阶量子算力中心并启用 AI 自动优化器，方可通过「算力失控危机」"
                            .to_string(),
                    );
                }
            }
            "trial_singularity_hex" => {
                if workforce_cap < 2_000 || expedition_stage < 120 || completed_wonders < 6 {
                    return Err(
                        "「奇点六维大考」需线程 ≥2,000、远征 ≥120 关且奇观 ≥6 座".to_string(),
                    );
                }
            }
            _ => {}
        }
        self.completed_trials.push(def.id.clone());
        Ok((def.name.clone(), def.reward_title.clone()))
    }

    pub fn complete_spark_endgame(
        &mut self,
        workforce_cap: u32,
        expedition_stage: u32,
        has_multiverse_full_coords: bool,
        completed_total_wonders: usize,
        completed_challenges: usize,
        spark_tower_stage: u8,
    ) -> Result<(), String> {
        if self.multiverse_endgame_completed {
            return Err("已完成【文明火种塔封顶与多元宇宙跃迁】终局收官".to_string());
        }
        if workforce_cap < SPARK_REQUIRED_WORKFORCE {
            return Err(format!(
                "需专家/算力线程上限 ≥ {SPARK_REQUIRED_WORKFORCE}（当前 {workforce_cap}）"
            ));
        }
        if self.unlocked_techs.len() < SPARK_REQUIRED_TECHS {
            return Err(format!(
                "需研发时代 6 科技 ≥ {SPARK_REQUIRED_TECHS}/260（当前 {}）",
                self.unlocked_techs.len()
            ));
        }
        if expedition_stage < SPARK_REQUIRED_EXPEDITION_STAGE || !has_multiverse_full_coords {
            return Err("需通关第 150 关禁区远征并取得【多元宇宙完整坐标】".to_string());
        }
        if completed_total_wonders < SPARK_REQUIRED_WONDERS {
            return Err(format!(
                "需建成全部 8 座世界奇观（当前 {completed_total_wonders}/8）"
            ));
        }
        if completed_challenges < SPARK_REQUIRED_CHALLENGES {
            return Err(format!(
                "需至少通关 {SPARK_REQUIRED_CHALLENGES} 项星级限制挑战（当前 {completed_challenges}）"
            ));
        }
        if spark_tower_stage < SPARK_REQUIRED_TOWER_STAGE {
            return Err(format!(
                "需完成 12 阶段【文明火种塔】封顶（当前 {spark_tower_stage}/12）"
            ));
        }
        self.multiverse_endgame_completed = true;
        Ok(())
    }

    pub fn tech_panel(
        &self,
        research: f64,
        culture: f64,
        flops: f64,
        current_credits: f64,
        metrics: &Era6MilestoneMetrics,
    ) -> Era6TechPanelDto {
        let cat = tech_compendium_catalog();
        Era6TechPanelDto {
            unlocked_count: self.unlocked_techs.len(),
            total_count: cat.techs.len(),
            research_points: research,
            culture_points: culture,
            flops_reserve: flops,
            techs: self.visible_techs(research, culture, flops, current_credits),
            milestones: self.visible_milestones(metrics),
            claimed_milestones_count: self.claimed_milestones.len(),
            total_milestones_count: cat.milestones.len(),
            unlocked_inspirations_count: self.unlocked_inspirations.len(),
            total_inspirations_count: cat.inspirations.len(),
        }
    }

    pub fn compendium_panel(
        &self,
        expo_completed: bool,
        total_game_compendium: usize,
    ) -> Era6CompendiumPanelDto {
        let cat = tech_compendium_catalog();
        let (discovered, hinted, total) = self.compendium_counts();
        let per_entry_pct = if expo_completed && total_game_compendium >= 2_000 {
            4.0
        } else {
            2.0
        };
        let trials = cat
            .trials
            .iter()
            .map(|t| Era6TrialViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                reward_title: t.reward_title.clone(),
                completed: self.completed_trials.iter().any(|id| id == &t.id),
            })
            .collect();
        Era6CompendiumPanelDto {
            discovered_count: discovered,
            hinted_count: hinted,
            total_count: total,
            bonus_per_entry_pct: per_entry_pct,
            compendium_multiplier: self.compendium_multiplier(expo_completed, total_game_compendium),
            world_expo_multiplier: self.world_expo_multiplier(expo_completed, total_game_compendium),
            clues: self.clues.clone(),
            trials,
            completed_trials_count: self.completed_trials.len(),
            multiverse_endgame_completed: self.multiverse_endgame_completed,
        }
    }
}
