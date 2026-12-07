use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::workforce::WorkforcePool;

use super::catalog::vertical_farms_frontier_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveGeneFusion {
    pub crop_id: String,
    pub crop_name: String,
    pub affix_ids: Vec<String>,
    pub elapsed_secs: f64,
    pub duration_secs: f64,
    pub lossless_guaranteed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveFrontierTopic {
    pub topic_id: String,
    pub matrix_id: String,
    pub name: String,
    pub elapsed_secs: f64,
    pub duration_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FarmUniversityState {
    pub vertical_farm_layers: u32,
    pub active_fusion: Option<ActiveGeneFusion>,
    pub fused_super_crops: HashMap<String, u32>,
    pub active_topics: Vec<ActiveFrontierTopic>,
    pub completed_topics: Vec<String>,
    pub notable_level_cap_bonus: u32,
}

impl Default for FarmUniversityState {
    fn default() -> Self {
        Self {
            vertical_farm_layers: 0,
            active_fusion: None,
            fused_super_crops: HashMap::new(),
            active_topics: Vec::new(),
            completed_topics: Vec::new(),
            notable_level_cap_bonus: 0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct FarmUniversityTickResult {
    pub credits_generated: f64,
    pub credits_per_sec: f64,
    pub produced_crops: Vec<(String, String, f64, u64)>,
    pub completed_topic_ids: Vec<String>,
    pub fusion_ready_to_claim: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6FrontierTopicViewDto {
    pub id: String,
    pub matrix_id: String,
    pub name: String,
    pub tier: u8,
    pub duration_secs: u64,
    pub cost_credits: f64,
    pub cost_research: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub completed: bool,
    pub active: bool,
    pub progress_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6FarmUniversityPanelDto {
    pub vertical_farm_layers: u32,
    pub max_layers: u32,
    pub next_layer_cost_credits: Option<f64>,
    pub layer_milestone_tier: u32,
    pub vertical_farm_rate_per_sec: f64,
    pub active_fusion: Option<ActiveGeneFusion>,
    pub fused_super_crops_count: usize,
    pub total_super_crops_count: usize,
    pub era2_culinary_cellar_mult: f64,
    pub super_crop_carbon_sink: f64,
    pub notable_level_cap: u32,
    pub completed_topics_count: usize,
    pub info_ai_topics_completed: usize,
    pub active_topics: Vec<ActiveFrontierTopic>,
    pub frontier_topics: Vec<Era6FrontierTopicViewDto>,
    pub farm_workforce: u32,
    pub research_workforce: u32,
}

impl FarmUniversityState {
    pub fn next_layer_cost(&self) -> Option<f64> {
        let spec = &vertical_farms_frontier_catalog().vertical_farm_spec;
        if self.vertical_farm_layers >= spec.max_layers {
            return None;
        }
        Some(
            (spec.base_cost_credits * spec.cost_growth.powi(self.vertical_farm_layers as i32))
                .round(),
        )
    }

    pub fn expand_vertical_farm(&mut self, current_credits: f64) -> Result<(u32, f64), String> {
        let cost = self
            .next_layer_cost()
            .ok_or_else(|| "摩天垂直生态塔已达满级 100 层".to_string())?;
        if current_credits + 1e-6 < cost {
            return Err(format!("全球信用点不足，扩建垂直农场需要 {cost:.0} 信用点"));
        }
        self.vertical_farm_layers += 1;
        Ok((self.vertical_farm_layers, cost))
    }

    pub fn vertical_farm_credits_per_sec(&self, farm_wf: u32, doctrine_farm_mult: f64) -> f64 {
        if self.vertical_farm_layers == 0 {
            return 0.0;
        }
        let spec = &vertical_farms_frontier_catalog().vertical_farm_spec;
        let milestone_tiers = self.vertical_farm_layers / spec.milestone_interval.max(1);
        let tier_mult = spec
            .tier_exponential_mult_per_10_layers
            .powi(milestone_tiers as i32);
        let wf_mult = 1.0 + (farm_wf as f64) * 0.04;
        let crop_mult = 1.0 + (self.fused_super_crops.len() as f64) * 0.35;
        (self.vertical_farm_layers as f64)
            * spec.base_credits_per_layer_sec
            * tier_mult
            * wf_mult
            * crop_mult
            * doctrine_farm_mult
    }

    pub fn era2_culinary_cellar_multiplier(&self) -> f64 {
        if self.fused_super_crops.is_empty() {
            1.0
        } else {
            5.0
        }
    }

    pub fn total_super_crop_carbon_sink(&self) -> f64 {
        let cat = vertical_farms_frontier_catalog();
        let mut sink = 0.0;
        for (crop_id, &count) in &self.fused_super_crops {
            if let Some(def) = cat.super_crops.iter().find(|c| &c.id == crop_id) {
                sink += def.carbon_sink_bonus * (count.min(10) as f64);
            }
        }
        sink
    }

    pub fn start_gene_fusion(
        &mut self,
        crop_id: &str,
        affix_ids: Vec<String>,
        lossless_ready: &mut bool,
    ) -> Result<(String, u64), String> {
        if self.active_fusion.is_some() {
            return Err("基因编辑实验室当前已有正在融合的超级作物".to_string());
        }
        let cat = vertical_farms_frontier_catalog();
        let def = cat
            .super_crops
            .iter()
            .find(|c| c.id == crop_id)
            .ok_or_else(|| format!("未知未来基因超级作物：{crop_id}"))?;
        if affix_ids.len() < 4 || affix_ids.len() > 6 {
            return Err("基因融合需选择 4–6 条史诗/金色词条".to_string());
        }
        for aid in &affix_ids {
            if !cat.gene_affixes.iter().any(|a| &a.id == aid) {
                return Err(format!("未知基因词条：{aid}"));
            }
        }
        let guaranteed = *lossless_ready;
        if *lossless_ready {
            *lossless_ready = false;
        }
        self.active_fusion = Some(ActiveGeneFusion {
            crop_id: def.id.clone(),
            crop_name: def.name.clone(),
            affix_ids,
            elapsed_secs: 0.0,
            duration_secs: def.fusion_secs as f64,
            lossless_guaranteed: guaranteed,
        });
        Ok((def.name.clone(), def.fusion_secs))
    }

    pub fn claim_gene_fusion(&mut self) -> Result<(String, String, u32), String> {
        let fusion = self
            .active_fusion
            .as_ref()
            .ok_or_else(|| "当前没有待领取的基因融合任务".to_string())?;
        if fusion.elapsed_secs + 1e-6 < fusion.duration_secs {
            return Err("基因融合尚未完成".to_string());
        }
        let crop_id = fusion.crop_id.clone();
        let crop_name = fusion.crop_name.clone();
        self.active_fusion = None;
        let cnt = self.fused_super_crops.entry(crop_id.clone()).or_insert(0);
        *cnt += 1;
        Ok((crop_id, crop_name, *cnt))
    }

    pub fn info_ai_topics_completed(&self) -> usize {
        let cat = vertical_farms_frontier_catalog();
        self.completed_topics
            .iter()
            .filter(|tid| {
                cat.frontier_topics
                    .iter()
                    .find(|t| &t.id == *tid)
                    .is_some_and(|t| t.matrix_id == "info_ai")
            })
            .count()
    }

    pub fn wonder_army_cost_multiplier(&self) -> f64 {
        let cat = vertical_farms_frontier_catalog();
        let nano_done = self
            .completed_topics
            .iter()
            .filter(|tid| {
                cat.frontier_topics
                    .iter()
                    .find(|t| &t.id == *tid)
                    .is_some_and(|t| t.matrix_id == "superconduct_nano")
            })
            .count();
        (1.0 - (nano_done as f64) * 0.03).max(0.4)
    }

    pub fn start_frontier_topic(
        &mut self,
        topic_id: &str,
        current_credits: f64,
        research_points: &mut f64,
    ) -> Result<(String, f64), String> {
        let cat = vertical_farms_frontier_catalog();
        let def = cat
            .frontier_topics
            .iter()
            .find(|t| t.id == topic_id)
            .ok_or_else(|| format!("未知前沿矩阵课题：{topic_id}"))?;
        if self.completed_topics.iter().any(|t| t == topic_id) {
            return Err(format!("课题「{}」已完成", def.name));
        }
        if self
            .active_topics
            .iter()
            .any(|t| t.matrix_id == def.matrix_id)
        {
            return Err(format!("矩阵「{}」已有课题正在攻坚中", def.matrix_id));
        }
        if current_credits + 1e-6 < def.cost_credits {
            return Err(format!(
                "全球信用点不足，启动「{}」需要 {:.0} 信用点",
                def.name, def.cost_credits
            ));
        }
        if *research_points + 1e-6 < def.cost_research {
            return Err(format!(
                "科研点数不足，启动「{}」需要 {:.0} 科研点",
                def.name, def.cost_research
            ));
        }
        *research_points -= def.cost_research;
        self.active_topics.push(ActiveFrontierTopic {
            topic_id: def.id.clone(),
            matrix_id: def.matrix_id.clone(),
            name: def.name.clone(),
            elapsed_secs: 0.0,
            duration_secs: def.duration_secs as f64,
        });
        Ok((def.name.clone(), def.cost_credits))
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        workforce: &WorkforcePool,
        doctrine_farm_mult: f64,
        doctrine_research_mult: f64,
    ) -> FarmUniversityTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return FarmUniversityTickResult::default();
        }
        let farm_wf = workforce.allocated_on("prof_vertical_farm");
        let sci_wf = workforce.allocated_on("prof_frontier_sci");
        let focus_mult = if focus_energy >= 70.0 {
            2.0
        } else if focus_energy >= 30.0 {
            1.25
        } else {
            1.0
        };

        let credits_per_sec = self.vertical_farm_credits_per_sec(farm_wf, doctrine_farm_mult);
        let credits_generated = credits_per_sec * dt_secs;

        let mut fusion_ready_to_claim = false;
        if let Some(fusion) = &mut self.active_fusion {
            let speed = 1.0 + (farm_wf as f64) * 0.015;
            fusion.elapsed_secs = (fusion.elapsed_secs + dt_secs * speed).min(fusion.duration_secs);
            if fusion.elapsed_secs + 1e-6 >= fusion.duration_secs {
                fusion_ready_to_claim = true;
            }
        }

        // Produce periodic super-crop warehouse stock when vertical farm >= 10 layers
        let mut produced_crops = Vec::new();
        if self.vertical_farm_layers >= 10 && !self.fused_super_crops.is_empty() && dt_secs >= 1.0 {
            let cat = vertical_farms_frontier_catalog();
            let qty = ((dt_secs / 60.0).floor() as u64).max(1);
            if let Some(first_crop_id) = self.fused_super_crops.keys().next() {
                if let Some(def) = cat.super_crops.iter().find(|c| &c.id == first_crop_id) {
                    produced_crops.push((
                        def.id.clone(),
                        def.name.clone(),
                        def.base_value_credits,
                        qty,
                    ));
                }
            }
        }

        let sci_speed = (1.0 + (sci_wf as f64) * 0.03) * focus_mult * doctrine_research_mult;
        let mut completed_topic_ids = Vec::new();
        let mut remaining = Vec::new();
        for mut topic in self.active_topics.drain(..) {
            topic.elapsed_secs += dt_secs * sci_speed;
            if topic.elapsed_secs + 1e-6 >= topic.duration_secs {
                if !self.completed_topics.contains(&topic.topic_id) {
                    self.completed_topics.push(topic.topic_id.clone());
                    if topic.matrix_id == "bio_genetics" {
                        self.notable_level_cap_bonus += 5;
                    }
                    completed_topic_ids.push(topic.topic_id);
                }
            } else {
                remaining.push(topic);
            }
        }
        self.active_topics = remaining;

        FarmUniversityTickResult {
            credits_generated,
            credits_per_sec,
            produced_crops,
            completed_topic_ids,
            fusion_ready_to_claim,
        }
    }

    pub fn panel_dto(
        &self,
        workforce: &WorkforcePool,
        doctrine_farm_mult: f64,
    ) -> Era6FarmUniversityPanelDto {
        let cat = vertical_farms_frontier_catalog();
        let farm_wf = workforce.allocated_on("prof_vertical_farm");
        let sci_wf = workforce.allocated_on("prof_frontier_sci");

        let frontier_topics = cat
            .frontier_topics
            .iter()
            .map(|t| {
                let completed = self.completed_topics.iter().any(|id| id == &t.id);
                let active_entry = self.active_topics.iter().find(|a| a.topic_id == t.id);
                let progress_pct = if completed {
                    100
                } else if let Some(a) = active_entry {
                    ((a.elapsed_secs / a.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8
                } else {
                    0
                };
                Era6FrontierTopicViewDto {
                    id: t.id.clone(),
                    matrix_id: t.matrix_id.clone(),
                    name: t.name.clone(),
                    tier: t.tier,
                    duration_secs: t.duration_secs,
                    cost_credits: t.cost_credits,
                    cost_research: t.cost_research,
                    bonus_key: t.bonus_key.clone(),
                    bonus_val: t.bonus_val,
                    completed,
                    active: active_entry.is_some(),
                    progress_pct,
                }
            })
            .collect();

        Era6FarmUniversityPanelDto {
            vertical_farm_layers: self.vertical_farm_layers,
            max_layers: cat.vertical_farm_spec.max_layers,
            next_layer_cost_credits: self.next_layer_cost(),
            layer_milestone_tier: self.vertical_farm_layers / 10,
            vertical_farm_rate_per_sec: self
                .vertical_farm_credits_per_sec(farm_wf, doctrine_farm_mult),
            active_fusion: self.active_fusion.clone(),
            fused_super_crops_count: self.fused_super_crops.len(),
            total_super_crops_count: cat.super_crops.len(),
            era2_culinary_cellar_mult: self.era2_culinary_cellar_multiplier(),
            super_crop_carbon_sink: self.total_super_crop_carbon_sink(),
            notable_level_cap: 100 + self.notable_level_cap_bonus,
            completed_topics_count: self.completed_topics.len(),
            info_ai_topics_completed: self.info_ai_topics_completed(),
            active_topics: self.active_topics.clone(),
            frontier_topics,
            farm_workforce: farm_wf,
            research_workforce: sci_wf,
        }
    }
}
