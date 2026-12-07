use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::workforce::WorkforcePool;

use super::catalog::{
    futures_industry_catalog, provinces_railways_catalog, wonders_governors_catalog,
    E5GovernorTemplateDef, E5IndustryRecipeDef, E5RailwayDef, E5TrainTypeDef,
};

pub const MAX_LINE_QUEUES: u8 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HeavyIndustryLineState {
    pub line_id: String,
    pub queues: u8,
    pub active_recipe_ids: Vec<String>,
    pub progress_secs: Vec<f64>,
    pub total_batches: u64,
}

impl Default for HeavyIndustryLineState {
    fn default() -> Self {
        Self {
            line_id: "petrochemical".to_string(),
            queues: 1,
            active_recipe_ids: Vec::new(),
            progress_secs: vec![0.0],
            total_batches: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IndustryRailwayState {
    pub lines: HashMap<String, HeavyIndustryLineState>,
    pub synthetic_fertilizer_batches: u64,
    pub total_heavy_batches: u64,
    pub ordnance_sets_produced: u64,
    pub built_railways: Vec<String>,
    pub owned_trains: Vec<String>,
    pub governors: HashMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct IndustryTickResult {
    pub pounds_generated: f64,
    pub batches_completed: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5IndustryRecipeDto {
    pub id: String,
    pub name: String,
    pub line: String,
    pub duration_secs: u64,
    pub cost_pounds: f64,
    pub output_good_id: String,
    pub output_value_pounds: f64,
    pub tier: u8,
    pub era1_farm_mult: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5IndustryLineDto {
    pub line_id: String,
    pub line_name: String,
    pub queues: u8,
    pub max_queues: u8,
    pub next_queue_cost: Option<f64>,
    pub active_recipe_ids: Vec<String>,
    pub progress_pcts: Vec<f64>,
    pub total_batches: u64,
    pub recipes: Vec<Era5IndustryRecipeDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5HeavyIndustryPanelDto {
    pub total_heavy_batches: u64,
    pub ordnance_sets_produced: u64,
    pub synthetic_fertilizer_batches: u64,
    pub era1_farm_feedback_mult: f64,
    pub assigned_workforce: u32,
    pub lines: Vec<Era5IndustryLineDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5RailwayViewDto {
    pub id: String,
    pub name: String,
    pub from_province: String,
    pub to_province: String,
    pub cost_pounds: f64,
    pub workforce_req: u32,
    pub throughput_bonus_pct: u32,
    pub built: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5TrainViewDto {
    pub id: String,
    pub name: String,
    pub cost_pounds: f64,
    pub bonus_key: String,
    pub bonus_val: u32,
    pub owned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5GovernorTemplateDto {
    pub id: String,
    pub name: String,
    pub focus_key: String,
    pub output_bonus_pct: u32,
    pub research_bonus_pct: u32,
    pub disaster_guard_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5RailwaysGovernorsPanelDto {
    pub built_railways_count: usize,
    pub total_railways_count: usize,
    pub owned_trains_count: usize,
    pub total_trains_count: usize,
    pub zero_loss_network_active: bool,
    pub logistics_output_mult: f64,
    pub assigned_workforce: u32,
    pub railways: Vec<Era5RailwayViewDto>,
    pub trains: Vec<Era5TrainViewDto>,
    pub governor_templates: Vec<Era5GovernorTemplateDto>,
    pub province_governors: HashMap<String, String>,
}

pub fn line_recipes(line_id: &str) -> &'static [E5IndustryRecipeDef] {
    let cat = futures_industry_catalog();
    match line_id {
        "petrochemical" => &cat.petrochemical_recipes,
        "rare_metal" => &cat.rare_metal_recipes,
        "ordnance" => &cat.ordnance_recipes,
        _ => &[],
    }
}

pub fn line_display_name(line_id: &str) -> &'static str {
    match line_id {
        "petrochemical" => "石化炼油厂",
        "rare_metal" => "稀金属特种冶金厂",
        "ordnance" => "重型机械与军工厂",
        _ => "重工产线",
    }
}

pub fn find_railway_def(railway_id: &str) -> Option<&'static E5RailwayDef> {
    provinces_railways_catalog()
        .railways
        .iter()
        .find(|r| r.id == railway_id)
}

pub fn find_train_def(train_id: &str) -> Option<&'static E5TrainTypeDef> {
    provinces_railways_catalog()
        .train_types
        .iter()
        .find(|t| t.id == train_id)
}

pub fn find_governor_template(template_id: &str) -> Option<&'static E5GovernorTemplateDef> {
    wonders_governors_catalog()
        .governor_templates
        .iter()
        .find(|g| g.id == template_id)
}

impl IndustryRailwayState {
    pub fn ensure_initialized(&mut self) {
        for line_id in ["petrochemical", "rare_metal", "ordnance"] {
            let recipes = line_recipes(line_id);
            let default_recipe = recipes
                .first()
                .map(|r| r.id.clone())
                .unwrap_or_default();
            let entry = self
                .lines
                .entry(line_id.to_string())
                .or_insert_with(|| HeavyIndustryLineState {
                    line_id: line_id.to_string(),
                    queues: 1,
                    active_recipe_ids: vec![default_recipe.clone()],
                    progress_secs: vec![0.0],
                    total_batches: 0,
                });
            let q = entry.queues.clamp(1, MAX_LINE_QUEUES) as usize;
            while entry.active_recipe_ids.len() < q {
                entry.active_recipe_ids.push(default_recipe.clone());
            }
            while entry.progress_secs.len() < q {
                entry.progress_secs.push(0.0);
            }
        }
    }

    pub fn set_line_recipe(
        &mut self,
        line_id: &str,
        queue_idx: usize,
        recipe_id: &str,
    ) -> Result<String, String> {
        self.ensure_initialized();
        let recipe = line_recipes(line_id)
            .iter()
            .find(|r| r.id == recipe_id)
            .ok_or_else(|| format!("产线「{line_id}」不存在配方「{recipe_id}」"))?;
        let line = self
            .lines
            .get_mut(line_id)
            .ok_or_else(|| format!("未知重工产线：{line_id}"))?;
        if queue_idx >= line.queues as usize {
            return Err(format!(
                "队列槽位 #{} 尚未扩建（当前开放 {} 队列）",
                queue_idx + 1,
                line.queues
            ));
        }
        line.active_recipe_ids[queue_idx] = recipe.id.clone();
        line.progress_secs[queue_idx] = 0.0;
        Ok(recipe.name.clone())
    }

    pub fn upgrade_line_queues_cost(&self, line_id: &str) -> Result<(u8, f64), String> {
        let line = self
            .lines
            .get(line_id)
            .ok_or_else(|| format!("未知重工产线：{line_id}"))?;
        if line.queues >= MAX_LINE_QUEUES {
            return Err(format!(
                "{}已达最大 {MAX_LINE_QUEUES} 条并行队列",
                line_display_name(line_id)
            ));
        }
        let next_q = line.queues + 1;
        let base = match line_id {
            "petrochemical" => 15_000.0,
            "rare_metal" => 25_000.0,
            "ordnance" => 40_000.0,
            _ => 20_000.0,
        };
        let cost = base * if next_q == 2 { 1.0 } else { 4.0 };
        Ok((next_q, cost))
    }

    pub fn commit_upgrade_line_queues(&mut self, line_id: &str) -> Result<(String, u8), String> {
        self.ensure_initialized();
        let default_recipe = line_recipes(line_id)
            .first()
            .map(|r| r.id.clone())
            .unwrap_or_default();
        let line = self
            .lines
            .get_mut(line_id)
            .ok_or_else(|| format!("未知重工产线：{line_id}"))?;
        if line.queues < MAX_LINE_QUEUES {
            line.queues += 1;
            line.active_recipe_ids.push(default_recipe);
            line.progress_secs.push(0.0);
        }
        Ok((line_display_name(line_id).to_string(), line.queues))
    }

    pub fn build_railway_cost(
        &self,
        railway_id: &str,
        opened_provinces: &[String],
    ) -> Result<(String, f64), String> {
        let def = find_railway_def(railway_id)
            .ok_or_else(|| format!("未知跨省铁路干线：{railway_id}"))?;
        if self.built_railways.iter().any(|id| id == railway_id) {
            return Err(format!("铁路干线「{}」已贯通", def.name));
        }
        let from_ok = def.from_province == "capital"
            || opened_provinces.iter().any(|p| p == &def.from_province);
        let to_ok = def.to_province == "capital"
            || opened_provinces.iter().any(|p| p == &def.to_province);
        if !from_ok || !to_ok {
            return Err(format!(
                "铺设「{}」需先开拓起点与终点行省（{} → {}）",
                def.name, def.from_province, def.to_province
            ));
        }
        Ok((def.name.clone(), def.cost_pounds))
    }

    pub fn commit_build_railway(&mut self, railway_id: &str) -> Result<String, String> {
        let def = find_railway_def(railway_id)
            .ok_or_else(|| format!("未知跨省铁路干线：{railway_id}"))?;
        if !self.built_railways.iter().any(|id| id == railway_id) {
            self.built_railways.push(railway_id.to_string());
        }
        Ok(def.name.clone())
    }

    pub fn buy_train_cost(&self, train_id: &str) -> Result<(String, f64), String> {
        let def = find_train_def(train_id)
            .ok_or_else(|| format!("未知专列编组：{train_id}"))?;
        if self.owned_trains.iter().any(|id| id == train_id) {
            return Err(format!("专列编组「{}」已购置", def.name));
        }
        Ok((def.name.clone(), def.cost_pounds))
    }

    pub fn commit_buy_train(&mut self, train_id: &str) -> Result<String, String> {
        let def = find_train_def(train_id)
            .ok_or_else(|| format!("未知专列编组：{train_id}"))?;
        if !self.owned_trains.iter().any(|id| id == train_id) {
            self.owned_trains.push(train_id.to_string());
        }
        Ok(def.name.clone())
    }

    pub fn assign_governor(
        &mut self,
        province_id: &str,
        template_id: &str,
        province_unlocked: bool,
    ) -> Result<String, String> {
        if !province_unlocked {
            return Err(format!("行省「{province_id}」尚未开拓，无法委任总督"));
        }
        let tpl = find_governor_template(template_id)
            .ok_or_else(|| format!("未知行省总督模板：{template_id}"))?;
        self.governors
            .insert(province_id.to_string(), tpl.id.clone());
        Ok(tpl.name.clone())
    }

    pub fn era1_farm_feedback_multiplier(&self) -> f64 {
        if self.synthetic_fertilizer_batches >= 1 {
            20.0
        } else {
            1.0
        }
    }

    pub fn logistics_output_multiplier(&self) -> f64 {
        let mut bonus_pct = 0_u32;
        for rid in &self.built_railways {
            if let Some(def) = find_railway_def(rid) {
                bonus_pct = bonus_pct.saturating_add(def.throughput_bonus_pct);
            }
        }
        let full_network_bonus = if self.built_railways.len() >= 12 {
            0.50
        } else {
            0.0
        };
        1.0 + (bonus_pct as f64 / 100.0) + full_network_bonus
    }

    pub fn cold_chain_guard_pct(&self) -> u32 {
        if self.owned_trains.iter().any(|t| t == "train_cold_chain") {
            20
        } else {
            0
        }
    }

    pub fn governor_output_bonus_for(&self, province_id: &str) -> f64 {
        self.governors
            .get(province_id)
            .and_then(|tid| find_governor_template(tid))
            .map(|tpl| 1.0 + (tpl.output_bonus_pct as f64 / 100.0))
            .unwrap_or(1.0)
    }

    pub fn petro_batches_count(&self) -> u64 {
        self.lines
            .get("petrochemical")
            .map(|l| l.total_batches)
            .unwrap_or(0)
    }

    pub fn rare_metal_batches_count(&self) -> u64 {
        self.lines
            .get("rare_metal")
            .map(|l| l.total_batches)
            .unwrap_or(0)
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        workforce: &WorkforcePool,
        focus_mult: f64,
        goods: &mut HashMap<String, u64>,
    ) -> IndustryTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return IndustryTickResult::default();
        }
        self.ensure_initialized();
        let workers = workforce.allocated_on("prof_heavy_industry");
        let rail_workers = workforce.allocated_on("prof_railways");
        let speed_mult = (0.5 + (workers as f64) * 0.06)
            * (1.0 + (rail_workers as f64) * 0.02)
            * focus_mult
            * self.logistics_output_multiplier();

        let mut res = IndustryTickResult::default();
        for line_id in ["petrochemical", "rare_metal", "ordnance"] {
            let recipes = line_recipes(line_id);
            let Some(line) = self.lines.get_mut(line_id) else {
                continue;
            };
            let q = (line.queues as usize).min(line.active_recipe_ids.len());
            for i in 0..q {
                let rid = &line.active_recipe_ids[i];
                let Some(def) = recipes.iter().find(|r| &r.id == rid).or_else(|| recipes.first()) else {
                    continue;
                };
                let dur = def.duration_secs.max(1) as f64;
                line.progress_secs[i] += dt_secs * speed_mult;
                if line.progress_secs[i] >= dur {
                    let completed = (line.progress_secs[i] / dur).floor() as u64;
                    line.progress_secs[i] -= (completed as f64) * dur;
                    line.total_batches += completed;
                    self.total_heavy_batches += completed;
                    res.batches_completed += completed;

                    *goods.entry(def.output_good_id.clone()).or_insert(0) += completed;
                    res.pounds_generated += (completed as f64) * def.output_value_pounds * 0.10;

                    if def.id == "synthetic_fertilizer" {
                        self.synthetic_fertilizer_batches += completed;
                    }
                    if line_id == "ordnance" {
                        self.ordnance_sets_produced += completed;
                    }
                }
            }
        }
        res
    }

    pub fn heavy_industry_panel(&self, workforce: &WorkforcePool) -> Era5HeavyIndustryPanelDto {
        let mut lines_dto = Vec::with_capacity(3);
        for line_id in ["petrochemical", "rare_metal", "ordnance"] {
            let recipes = line_recipes(line_id);
            let line = self.lines.get(line_id);
            let queues = line.map(|l| l.queues).unwrap_or(1);
            let active_ids = line
                .map(|l| l.active_recipe_ids.clone())
                .unwrap_or_default();
            let progress_pcts = (0..queues as usize)
                .map(|idx| {
                    let prog = line
                        .and_then(|l| l.progress_secs.get(idx).copied())
                        .unwrap_or(0.0);
                    let rid = active_ids.get(idx).map(String::as_str).unwrap_or("");
                    let dur = recipes
                        .iter()
                        .find(|r| r.id == rid)
                        .map(|r| r.duration_secs as f64)
                        .unwrap_or(60.0)
                        .max(1.0);
                    ((prog / dur) * 100.0).clamp(0.0, 100.0)
                })
                .collect();

            lines_dto.push(Era5IndustryLineDto {
                line_id: line_id.to_string(),
                line_name: line_display_name(line_id).to_string(),
                queues,
                max_queues: MAX_LINE_QUEUES,
                next_queue_cost: self.upgrade_line_queues_cost(line_id).ok().map(|(_, c)| c),
                active_recipe_ids: active_ids,
                progress_pcts,
                total_batches: line.map(|l| l.total_batches).unwrap_or(0),
                recipes: recipes
                    .iter()
                    .map(|r| Era5IndustryRecipeDto {
                        id: r.id.clone(),
                        name: r.name.clone(),
                        line: r.line.clone(),
                        duration_secs: r.duration_secs,
                        cost_pounds: r.cost_pounds,
                        output_good_id: r.output_good_id.clone(),
                        output_value_pounds: r.output_value_pounds,
                        tier: r.tier,
                        era1_farm_mult: r.era1_farm_mult,
                    })
                    .collect(),
            });
        }

        Era5HeavyIndustryPanelDto {
            total_heavy_batches: self.total_heavy_batches,
            ordnance_sets_produced: self.ordnance_sets_produced,
            synthetic_fertilizer_batches: self.synthetic_fertilizer_batches,
            era1_farm_feedback_mult: self.era1_farm_feedback_multiplier(),
            assigned_workforce: workforce.allocated_on("prof_heavy_industry"),
            lines: lines_dto,
        }
    }

    pub fn railways_governors_panel(
        &self,
        workforce: &WorkforcePool,
    ) -> Era5RailwaysGovernorsPanelDto {
        let pr = provinces_railways_catalog();
        let wg = wonders_governors_catalog();

        Era5RailwaysGovernorsPanelDto {
            built_railways_count: self.built_railways.len(),
            total_railways_count: pr.railways.len(),
            owned_trains_count: self.owned_trains.len(),
            total_trains_count: pr.train_types.len(),
            zero_loss_network_active: self.built_railways.len() >= pr.railways.len(),
            logistics_output_mult: self.logistics_output_multiplier(),
            assigned_workforce: workforce.allocated_on("prof_railways"),
            railways: pr
                .railways
                .iter()
                .map(|r| Era5RailwayViewDto {
                    id: r.id.clone(),
                    name: r.name.clone(),
                    from_province: r.from_province.clone(),
                    to_province: r.to_province.clone(),
                    cost_pounds: r.cost_pounds,
                    workforce_req: r.workforce_req,
                    throughput_bonus_pct: r.throughput_bonus_pct,
                    built: self.built_railways.iter().any(|id| id == &r.id),
                })
                .collect(),
            trains: pr
                .train_types
                .iter()
                .map(|t| Era5TrainViewDto {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    cost_pounds: t.cost_pounds,
                    bonus_key: t.bonus_key.clone(),
                    bonus_val: t.bonus_val,
                    owned: self.owned_trains.iter().any(|id| id == &t.id),
                })
                .collect(),
            governor_templates: wg
                .governor_templates
                .iter()
                .map(|g| Era5GovernorTemplateDto {
                    id: g.id.clone(),
                    name: g.name.clone(),
                    focus_key: g.focus_key.clone(),
                    output_bonus_pct: g.output_bonus_pct,
                    research_bonus_pct: g.research_bonus_pct,
                    disaster_guard_pct: g.disaster_guard_pct,
                })
                .collect(),
            province_governors: self.governors.clone(),
        }
    }
}
