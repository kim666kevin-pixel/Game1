use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::prestige_challenges_timelines_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SubTimelineSlot {
    pub slot: u8,
    pub active: bool,
    pub doctrine_id: String,
    pub elapsed_secs: f64,
    pub accumulated_credits_essence: f64,
    pub accumulated_flops_essence: f64,
    pub accumulated_research_essence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PrestigeTimelinesState {
    pub reincarnation_count: u32,
    pub total_genes_earned: u64,
    pub gene_levels: HashMap<String, u32>,
    pub active_doctrine_id: Option<String>,
    pub completed_doctrines: Vec<String>,
    #[serde(default)]
    pub pending_next_run_challenges: Vec<String>,
    #[serde(default, alias = "active_challenges")]
    pub locked_run_challenges: Vec<String>,
    pub challenge_stars: HashMap<String, u8>,
    pub timelines: Vec<SubTimelineSlot>,
    pub speedrun_elapsed_secs: f64,
    pub speedrun_failed: bool,
}

impl Default for PrestigeTimelinesState {
    fn default() -> Self {
        Self {
            reincarnation_count: 0,
            total_genes_earned: 0,
            gene_levels: HashMap::new(),
            active_doctrine_id: None,
            completed_doctrines: Vec::new(),
            pending_next_run_challenges: Vec::new(),
            locked_run_challenges: Vec::new(),
            challenge_stars: HashMap::new(),
            timelines: (1..=4)
                .map(|slot| SubTimelineSlot {
                    slot,
                    active: false,
                    doctrine_id: "agri_utopia".to_string(),
                    elapsed_secs: 0.0,
                    accumulated_credits_essence: 0.0,
                    accumulated_flops_essence: 0.0,
                    accumulated_research_essence: 0.0,
                })
                .collect(),
            speedrun_elapsed_secs: 0.0,
            speedrun_failed: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveChallengeModifiers {
    pub eternal_winter: bool,
    pub no_commerce: bool,
    pub storage_minus_85: bool,
    pub morale_cap_80: bool,
    pub no_focus_boost: bool,
    pub speedrun_24h: bool,
    pub winter_boost_pct: f64,
    pub self_industry_mult: f64,
    pub script_speed: f64,
    pub offline_flux_mult: f64,
    pub immune_negative_laws: bool,
    pub storage_reward_stars: u8,
}

impl ActiveChallengeModifiers {
    pub fn effective_focus(&self, raw_focus: f64) -> f64 {
        if self.no_focus_boost {
            0.0
        } else {
            raw_focus
        }
    }

    pub fn storage_cap_mult(&self) -> f64 {
        if self.storage_minus_85 {
            0.15
        } else if self.storage_reward_stars >= 3 {
            100.0
        } else {
            1.0
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TimelinesTickResult {
    pub credits_essence_gained: f64,
    pub flops_essence_gained: f64,
    pub research_essence_gained: f64,
    pub active_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6GeneNodeViewDto {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub tier: u8,
    pub level: u32,
    pub max_level: u32,
    pub cost_genes: u64,
    pub prereq_met: bool,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6ChallengeViewDto {
    pub id: String,
    pub name: String,
    pub rule_key: String,
    pub rule_desc: String,
    pub current_stars: u8,
    pub max_stars: u8,
    pub active: bool,
    pub pending_selected: bool,
    pub reward_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6TimelineViewDto {
    pub slot: u8,
    pub name: String,
    pub unlocked: bool,
    pub active: bool,
    pub doctrine_id: String,
    pub flops_cost_per_sec: f64,
    pub essence_return_ratio: f64,
    pub elapsed_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6PrestigeTimelinesPanelDto {
    pub reincarnation_count: u32,
    pub available_genes: u64,
    pub total_genes_earned: u64,
    pub preview_genes: u64,
    pub active_doctrine_id: Option<String>,
    pub completed_doctrines_count: usize,
    pub active_challenges: Vec<String>,
    pub locked_run_challenges: Vec<String>,
    pub pending_next_run_challenges: Vec<String>,
    pub total_challenge_stars: u32,
    pub completed_challenges_count: usize,
    pub gene_tree: Vec<Era6GeneNodeViewDto>,
    pub challenges: Vec<Era6ChallengeViewDto>,
    pub timelines: Vec<Era6TimelineViewDto>,
    pub timeline_workforce: u32,
}

impl PrestigeTimelinesState {
    pub fn ensure_initialized(&mut self) {
        if self.timelines.len() < 4 {
            for slot in (self.timelines.len() as u8 + 1)..=4 {
                self.timelines.push(SubTimelineSlot {
                    slot,
                    active: false,
                    doctrine_id: "agri_utopia".to_string(),
                    elapsed_secs: 0.0,
                    accumulated_credits_essence: 0.0,
                    accumulated_flops_essence: 0.0,
                    accumulated_research_essence: 0.0,
                });
            }
        }
    }

    pub fn preview_genes(
        &self,
        era6_earned_credits: f64,
        expedition_stage: u32,
        completed_wonders: usize,
    ) -> u64 {
        let threshold = if self.reincarnation_count == 0 {
            100_000.0
        } else {
            50_000.0
        };
        if era6_earned_credits < threshold {
            return 0;
        }
        let base = (era6_earned_credits / 1_000.0).powf(0.42).max(25.0);
        let prog = 1.0 + (expedition_stage as f64) * 0.02 + (completed_wonders as f64) * 0.25;
        let challenge_bonus = 1.0 + (self.locked_run_challenges.len() as f64) * 0.35;
        (base * prog * challenge_bonus).floor() as u64
    }

    pub fn doctrine_multiplier(&self, bonus_key: &str) -> f64 {
        let Some(did) = &self.active_doctrine_id else {
            return 1.0;
        };
        prestige_challenges_timelines_catalog()
            .civilization_doctrines
            .iter()
            .find(|d| &d.id == did && d.bonus_key == bonus_key)
            .map(|d| d.bonus_val)
            .unwrap_or(1.0)
    }

    pub fn gene_tree_multiplier(&self, bonus_key: &str) -> f64 {
        let cat = prestige_challenges_timelines_catalog();
        let mut add = 0.0;
        for node in &cat.gene_tree {
            if node.bonus_key == bonus_key {
                let lv = self.gene_levels.get(&node.id).copied().unwrap_or(0);
                add += (lv as f64) * node.bonus_val;
            }
        }
        1.0 + add
    }

    pub fn has_active_rule(&self, rule_key: &str) -> bool {
        let cat = prestige_challenges_timelines_catalog();
        self.locked_run_challenges.iter().any(|cid| {
            cat.challenges
                .iter()
                .find(|c| &c.id == cid)
                .is_some_and(|c| c.rule_key == rule_key)
        })
    }

    pub fn active_modifiers(&self) -> ActiveChallengeModifiers {
        ActiveChallengeModifiers {
            eternal_winter: self.has_active_rule("eternal_winter"),
            no_commerce: self.has_active_rule("no_commerce"),
            storage_minus_85: self.has_active_rule("storage_minus_85"),
            morale_cap_80: self.has_active_rule("morale_cap_80"),
            no_focus_boost: self.has_active_rule("no_focus_boost"),
            speedrun_24h: self.has_active_rule("speedrun_24h"),
            winter_boost_pct: (self.challenge_reward_multiplier("winter_boost_pct") - 1.0).max(0.0),
            self_industry_mult: self.challenge_reward_multiplier("self_industry_mult"),
            script_speed: self.challenge_reward_multiplier("script_speed_and_storage"),
            offline_flux_mult: self.challenge_reward_multiplier("offline_flux_mult"),
            immune_negative_laws: self
                .challenge_stars
                .get("ch_harsh_rule")
                .copied()
                .unwrap_or(0)
                >= 1,
            storage_reward_stars: self
                .challenge_stars
                .get("ch_minimal_workshop")
                .copied()
                .unwrap_or(0),
        }
    }

    pub fn completed_challenges_count(&self) -> usize {
        self.challenge_stars.values().filter(|&&s| s >= 1).count()
    }

    pub fn total_challenge_stars(&self) -> u32 {
        self.challenge_stars.values().map(|&s| s as u32).sum()
    }

    pub fn challenge_reward_multiplier(&self, reward_key: &str) -> f64 {
        let cat = prestige_challenges_timelines_catalog();
        let mut total = 0.0;
        for c in &cat.challenges {
            if c.reward_key == reward_key {
                let stars = self.challenge_stars.get(&c.id).copied().unwrap_or(0);
                total += (stars as f64) * c.reward_per_star;
            }
        }
        1.0 + total
    }

    pub fn unlock_gene_node(
        &mut self,
        node_id: &str,
        available_genes: &mut u64,
    ) -> Result<(String, u32), String> {
        let cat = prestige_challenges_timelines_catalog();
        let def = cat
            .gene_tree
            .iter()
            .find(|n| n.id == node_id)
            .ok_or_else(|| format!("未知文明基因节点：{node_id}"))?;
        let cur_lv = self.gene_levels.get(node_id).copied().unwrap_or(0);
        if cur_lv >= def.max_level {
            return Err(format!("基因节点「{}」已达满级", def.name));
        }
        if let Some(prereq) = &def.prereq_id {
            if self.gene_levels.get(prereq).copied().unwrap_or(0) == 0 {
                return Err(format!("需先激活前置文明基因「{prereq}」"));
            }
        }
        let cost = def.cost_genes * (cur_lv as u64 + 1);
        if *available_genes < cost {
            return Err(format!(
                "文明基因不足，升级「{}」需要 {cost} 基因（当前 {}）",
                def.name, *available_genes
            ));
        }
        *available_genes -= cost;
        let next_lv = cur_lv + 1;
        self.gene_levels.insert(node_id.to_string(), next_lv);
        Ok((def.name.clone(), next_lv))
    }

    pub fn toggle_challenge_selection(
        &mut self,
        challenge_id: &str,
        selected: bool,
    ) -> Result<(), String> {
        let cat = prestige_challenges_timelines_catalog();
        if !cat.challenges.iter().any(|c| c.id == challenge_id) {
            return Err(format!("未知星级挑战：{challenge_id}"));
        }
        if selected {
            if !self
                .pending_next_run_challenges
                .iter()
                .any(|c| c == challenge_id)
            {
                self.pending_next_run_challenges
                    .push(challenge_id.to_string());
            }
        } else {
            self.pending_next_run_challenges
                .retain(|c| c != challenge_id);
        }
        Ok(())
    }

    /// Settles current run's locked challenges on reincarnation, then locks pending selections for the next run.
    pub fn settle_active_challenges(&mut self) -> Vec<(String, u8)> {
        let cat = prestige_challenges_timelines_catalog();
        let mut upgraded = Vec::new();
        for cid in &self.locked_run_challenges {
            if cid == "ch_unification_24h" && self.speedrun_failed {
                continue;
            }
            if let Some(def) = cat.challenges.iter().find(|c| &c.id == cid) {
                let stars = self.challenge_stars.entry(cid.clone()).or_insert(0);
                if *stars < def.max_stars {
                    *stars += 1;
                    upgraded.push((def.name.clone(), *stars));
                }
            }
        }
        self.locked_run_challenges = self.pending_next_run_challenges.clone();
        self.speedrun_elapsed_secs = 0.0;
        self.speedrun_failed = false;
        upgraded
    }

    pub fn advance_speedrun_clock(&mut self, dt_secs: f64, era4_unlocked: bool) {
        if self.has_active_rule("speedrun_24h") && !era4_unlocked && !self.speedrun_failed {
            self.speedrun_elapsed_secs += dt_secs;
            if self.speedrun_elapsed_secs > 259_200.0 {
                self.speedrun_failed = true;
            }
        }
    }

    pub fn is_timeline_unlocked(
        &self,
        slot: u8,
        timelines_tab_unlocked: bool,
        slot_3_ready: bool,
        slot_4_ready: bool,
    ) -> bool {
        if !timelines_tab_unlocked {
            return false;
        }
        match slot {
            1 | 2 => true,
            3 => slot_3_ready,
            4 => slot_4_ready,
            _ => false,
        }
    }

    pub fn start_sub_timeline(
        &mut self,
        slot: u8,
        doctrine_id: &str,
        available_genes: &mut u64,
        timelines_tab_unlocked: bool,
        slot_3_ready: bool,
        slot_4_ready: bool,
    ) -> Result<String, String> {
        self.ensure_initialized();
        if !self.is_timeline_unlocked(slot, timelines_tab_unlocked, slot_3_ready, slot_4_ready) {
            return Err(format!("子时间线 #{slot} 尚未满足 §2.5 解锁条件"));
        }
        let cat = prestige_challenges_timelines_catalog();
        let doc = cat
            .civilization_doctrines
            .iter()
            .find(|d| d.id == doctrine_id)
            .ok_or_else(|| format!("未知文明流派：{doctrine_id}"))?;
        let spec = cat
            .timelines_spec
            .iter()
            .find(|t| t.slot == slot)
            .ok_or_else(|| format!("未知时间线槽位：{slot}"))?;

        let entry = self
            .timelines
            .iter_mut()
            .find(|t| t.slot == slot)
            .ok_or_else(|| format!("未找到时间线槽位：{slot}"))?;
        if !entry.active {
            if *available_genes < spec.gene_cost {
                return Err(format!(
                    "文明基因不足，启动「{}」需要 {} 基因",
                    spec.name, spec.gene_cost
                ));
            }
            *available_genes -= spec.gene_cost;
            entry.active = true;
        }
        entry.doctrine_id = doc.id.clone();
        Ok(format!("{} 已切换为「{}」并行推演", spec.name, doc.name))
    }

    pub fn stop_sub_timeline(&mut self, slot: u8) -> Result<(), String> {
        self.ensure_initialized();
        let entry = self
            .timelines
            .iter_mut()
            .find(|t| t.slot == slot)
            .ok_or_else(|| format!("未找到时间线槽位：{slot}"))?;
        entry.active = false;
        Ok(())
    }

    pub fn apply_warp_secs(
        &mut self,
        warp_secs: f64,
        flops_reserve: &mut f64,
        timeline_wf: u32,
        peak_credits_rate: f64,
    ) -> TimelinesTickResult {
        if warp_secs <= 0.0 || !warp_secs.is_finite() {
            return TimelinesTickResult::default();
        }
        self.ensure_initialized();
        let cat = prestige_challenges_timelines_catalog();
        let wf_mult = 1.0 + (timeline_wf as f64) * 0.03;
        let mut out = TimelinesTickResult::default();

        for slot_state in &mut self.timelines {
            if !slot_state.active {
                continue;
            }
            let Some(spec) = cat.timelines_spec.iter().find(|s| s.slot == slot_state.slot) else {
                continue;
            };
            // Synchronous warp consumes 20% of normal FLOPS; if reserve is insufficient, advance proportionally
            let flop_need = spec.flops_cost_per_sec * warp_secs * 0.2;
            if *flops_reserve <= 0.0 {
                continue;
            }
            let effective_dt = if flop_need <= 0.0 || *flops_reserve >= flop_need {
                *flops_reserve = (*flops_reserve - flop_need).max(0.0);
                warp_secs
            } else {
                let ratio = (*flops_reserve / flop_need).clamp(0.0, 1.0);
                *flops_reserve = 0.0;
                warp_secs * ratio
            };
            if effective_dt <= 0.0 {
                continue;
            }
            slot_state.elapsed_secs += effective_dt;
            out.active_count += 1;

            let base_c = (15_000.0 + peak_credits_rate.max(0.0) * 0.08)
                * spec.essence_return_ratio
                * wf_mult
                * effective_dt;
            let base_f = 2_000.0 * spec.essence_return_ratio * wf_mult * effective_dt;
            let base_r = 25.0 * spec.essence_return_ratio * wf_mult * effective_dt;
            slot_state.accumulated_credits_essence += base_c;
            slot_state.accumulated_flops_essence += base_f;
            slot_state.accumulated_research_essence += base_r;

            out.credits_essence_gained += base_c;
            out.flops_essence_gained += base_f;
            out.research_essence_gained += base_r;
        }
        out
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        flops_reserve: &mut f64,
        timeline_wf: u32,
        peak_credits_rate: f64,
    ) -> TimelinesTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return TimelinesTickResult::default();
        }
        self.ensure_initialized();
        let cat = prestige_challenges_timelines_catalog();
        let wf_mult = 1.0 + (timeline_wf as f64) * 0.03;
        let mut out = TimelinesTickResult::default();

        for slot_state in &mut self.timelines {
            if !slot_state.active {
                continue;
            }
            let Some(spec) = cat.timelines_spec.iter().find(|s| s.slot == slot_state.slot) else {
                continue;
            };
            let flop_need = spec.flops_cost_per_sec * dt_secs;
            if *flops_reserve < flop_need {
                continue;
            }
            *flops_reserve -= flop_need;
            slot_state.elapsed_secs += dt_secs;
            out.active_count += 1;

            let base_c = (15_000.0 + peak_credits_rate.max(0.0) * 0.08)
                * spec.essence_return_ratio
                * wf_mult
                * dt_secs;
            let base_f = 2_000.0 * spec.essence_return_ratio * wf_mult * dt_secs;
            let base_r = 25.0 * spec.essence_return_ratio * wf_mult * dt_secs;
            slot_state.accumulated_credits_essence += base_c;
            slot_state.accumulated_flops_essence += base_f;
            slot_state.accumulated_research_essence += base_r;

            out.credits_essence_gained += base_c;
            out.flops_essence_gained += base_f;
            out.research_essence_gained += base_r;
        }
        out
    }

    pub fn panel_dto(
        &self,
        available_genes: u64,
        era6_earned_credits: f64,
        expedition_stage: u32,
        completed_wonders: usize,
        timelines_tab_unlocked: bool,
        slot_3_ready: bool,
        slot_4_ready: bool,
        timeline_wf: u32,
    ) -> Era6PrestigeTimelinesPanelDto {
        let cat = prestige_challenges_timelines_catalog();

        let gene_tree = cat
            .gene_tree
            .iter()
            .map(|n| {
                let lv = self.gene_levels.get(&n.id).copied().unwrap_or(0);
                let prereq_met = n
                    .prereq_id
                    .as_ref()
                    .map(|p| self.gene_levels.get(p).copied().unwrap_or(0) > 0)
                    .unwrap_or(true);
                Era6GeneNodeViewDto {
                    id: n.id.clone(),
                    name: n.name.clone(),
                    branch: n.branch.clone(),
                    tier: n.tier,
                    level: lv,
                    max_level: n.max_level,
                    cost_genes: n.cost_genes * (lv as u64 + 1),
                    prereq_met,
                    bonus_key: n.bonus_key.clone(),
                    bonus_val: n.bonus_val,
                }
            })
            .collect();

        let challenges = cat
            .challenges
            .iter()
            .map(|c| Era6ChallengeViewDto {
                id: c.id.clone(),
                name: c.name.clone(),
                rule_key: c.rule_key.clone(),
                rule_desc: c.rule_desc.clone(),
                current_stars: self.challenge_stars.get(&c.id).copied().unwrap_or(0),
                max_stars: c.max_stars,
                active: self.locked_run_challenges.iter().any(|id| id == &c.id),
                pending_selected: self
                    .pending_next_run_challenges
                    .iter()
                    .any(|id| id == &c.id),
                reward_desc: c.reward_desc.clone(),
            })
            .collect();

        let timelines = cat
            .timelines_spec
            .iter()
            .map(|spec| {
                let st = self.timelines.iter().find(|t| t.slot == spec.slot);
                Era6TimelineViewDto {
                    slot: spec.slot,
                    name: spec.name.clone(),
                    unlocked: self.is_timeline_unlocked(
                        spec.slot,
                        timelines_tab_unlocked,
                        slot_3_ready,
                        slot_4_ready,
                    ),
                    active: st.is_some_and(|t| t.active),
                    doctrine_id: st
                        .map(|t| t.doctrine_id.clone())
                        .unwrap_or_else(|| "agri_utopia".to_string()),
                    flops_cost_per_sec: spec.flops_cost_per_sec,
                    essence_return_ratio: spec.essence_return_ratio,
                    elapsed_secs: st.map(|t| t.elapsed_secs).unwrap_or(0.0),
                }
            })
            .collect();

        Era6PrestigeTimelinesPanelDto {
            reincarnation_count: self.reincarnation_count,
            available_genes,
            total_genes_earned: self.total_genes_earned,
            preview_genes: self.preview_genes(
                era6_earned_credits,
                expedition_stage,
                completed_wonders,
            ),
            active_doctrine_id: self.active_doctrine_id.clone(),
            completed_doctrines_count: self.completed_doctrines.len(),
            active_challenges: self.locked_run_challenges.clone(),
            locked_run_challenges: self.locked_run_challenges.clone(),
            pending_next_run_challenges: self.pending_next_run_challenges.clone(),
            total_challenge_stars: self.total_challenge_stars(),
            completed_challenges_count: self.completed_challenges_count(),
            gene_tree,
            challenges,
            timelines,
            timeline_workforce: timeline_wf,
        }
    }
}
