use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era5::wonders::ConstructionRuntime;

use super::catalog::wonders_gateway_catalog;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WondersSparkState {
    pub wonders: HashMap<String, ConstructionRuntime>,
    pub spark_tower: ConstructionRuntime,
    pub singularity_rank_score: f64,
    pub decoded_coordinates: Vec<String>,
    pub multiverse_gateway_active: bool,
    pub radio_signal_timer_secs: f64,
    pub captured_signals: u32,
    #[serde(default)]
    pub blueprint_unlocked_wonders: Vec<String>,
    #[serde(default)]
    pub auto_continue_wonders: bool,
}

impl Default for WondersSparkState {
    fn default() -> Self {
        Self {
            wonders: HashMap::new(),
            spark_tower: ConstructionRuntime {
                id: "civilization_spark_tower".to_string(),
                completed_stages: 0,
                in_progress: false,
                stage_elapsed_secs: 0.0,
            },
            singularity_rank_score: 0.0,
            decoded_coordinates: Vec::new(),
            multiverse_gateway_active: false,
            radio_signal_timer_secs: 0.0,
            captured_signals: 0,
            blueprint_unlocked_wonders: Vec::new(),
            auto_continue_wonders: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WondersSparkTickResult {
    pub completed_stages: u32,
    pub newly_captured_signals: u32,
    pub spark_tower_just_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6WonderViewDto {
    pub id: String,
    pub name: String,
    pub tier_group: String,
    pub completed_stages: u8,
    pub total_stages: u8,
    pub in_progress: bool,
    pub stage_progress_pct: f64,
    pub next_stage_cost: Option<f64>,
    pub locked_by_gate: bool,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6MultiverseCoordViewDto {
    pub id: String,
    pub name: String,
    pub signal_count_req: u32,
    pub decode_pulse_cost: f64,
    pub expansion_tag: String,
    pub preview_desc: String,
    pub decoded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6WondersSparkPanelDto {
    pub wonders: Vec<Era6WonderViewDto>,
    pub spark_tower_stage: u8,
    pub spark_tower_total_stages: u8,
    pub spark_tower_in_progress: bool,
    pub spark_tower_progress_pct: f64,
    pub spark_tower_next_cost: Option<f64>,
    pub next_stage_cost_credits: Option<f64>,
    pub completed_mid_wonders_count: usize,
    pub completed_new_wonders_count: usize,
    pub final_wonders_ready: bool,
    pub singularity_rank_score: f64,
    pub captured_signals: u32,
    pub decoded_coordinates: Vec<String>,
    pub multiverse_gateway_active: bool,
    pub coordinates: Vec<Era6MultiverseCoordViewDto>,
    pub eng_workforce: u32,
    #[serde(default)]
    pub auto_continue_wonders: bool,
}

impl WondersSparkState {
    pub fn ensure_initialized(&mut self) {
        let cat = wonders_gateway_catalog();
        for w in &cat.wonders {
            self.wonders
                .entry(w.id.clone())
                .or_insert_with(|| ConstructionRuntime {
                    id: w.id.clone(),
                    completed_stages: 0,
                    in_progress: false,
                    stage_elapsed_secs: 0.0,
                });
        }
        if self.spark_tower.id.is_empty() {
            self.spark_tower.id = cat.spark_tower.id.clone();
        }
    }

    pub fn has_blueprint(&self, wonder_id: &str) -> bool {
        self.blueprint_unlocked_wonders
            .iter()
            .any(|id| id == wonder_id)
    }

    pub fn sync_blueprints(&mut self) {
        let cat = wonders_gateway_catalog();
        for w in &cat.wonders {
            if self.is_wonder_completed(&w.id) && !self.has_blueprint(&w.id) {
                self.blueprint_unlocked_wonders.push(w.id.clone());
            }
        }
    }

    pub fn is_wonder_completed(&self, wonder_id: &str) -> bool {
        let cat = wonders_gateway_catalog();
        let Some(def) = cat.wonders.iter().find(|w| w.id == wonder_id) else {
            return false;
        };
        self.wonders
            .get(wonder_id)
            .is_some_and(|rt| rt.completed_stages >= def.stages)
    }

    pub fn completed_mid_wonders_count(&self) -> usize {
        wonders_gateway_catalog()
            .wonders
            .iter()
            .filter(|w| w.tier_group == "mid" && self.is_wonder_completed(&w.id))
            .count()
    }

    pub fn completed_new_wonders_count(&self) -> usize {
        wonders_gateway_catalog()
            .wonders
            .iter()
            .filter(|w| self.is_wonder_completed(&w.id))
            .count()
    }

    pub fn spark_tower_completed(&self) -> bool {
        self.spark_tower.completed_stages >= wonders_gateway_catalog().spark_tower.stages
    }

    pub fn expo_compendium_bonus_pct(&self, total_game_compendium: usize) -> f64 {
        if self.is_wonder_completed("world_expo_pavilion") && total_game_compendium >= 2_000 {
            0.04
        } else {
            0.02
        }
    }

    pub fn doomsday_gene_vault_completed(&self) -> bool {
        self.is_wonder_completed("doomsday_seed_gene_vault")
    }

    pub fn trade_port_multiplier(&self) -> f64 {
        if self.is_wonder_completed("global_free_trade_port") {
            5.0
        } else {
            1.0
        }
    }

    pub fn collider_multiplier(&self) -> f64 {
        if self.is_wonder_completed("large_hadron_collider") {
            10.0
        } else {
            1.0
        }
    }

    pub fn human_museum_multiplier(&self, peak_rate: f64) -> f64 {
        if !self.is_wonder_completed("human_civilization_museum") || peak_rate <= 1.0 {
            return 1.0;
        }
        1.0 + peak_rate.log10().max(0.0) * 0.25
    }

    pub fn start_wonder_stage(
        &mut self,
        wonder_id: &str,
        current_credits: f64,
        cost_mult: f64,
        final_wonders_ready: bool,
    ) -> Result<(String, u8, f64), String> {
        self.ensure_initialized();
        let cat = wonders_gateway_catalog();
        let def = cat
            .wonders
            .iter()
            .find(|w| w.id == wonder_id)
            .ok_or_else(|| format!("未知世界奇观：{wonder_id}"))?;
        if def.tier_group == "final" && !final_wonders_ready {
            return Err(format!(
                "终阶奇观「{}」尚未满足 §2.5 二次门控：需中阶 3 座全建成 且 禁区 ≥90 关 且 线程上限 ≥2,000",
                def.name
            ));
        }
        let rt = self
            .wonders
            .get_mut(wonder_id)
            .ok_or_else(|| format!("奇观状态未初始化：{wonder_id}"))?;
        if rt.completed_stages >= def.stages {
            return Err(format!("世界奇观「{}」已全面竣工", def.name));
        }
        if rt.in_progress {
            return Err(format!("世界奇观「{}」正在施工中", def.name));
        }
        let cost = (def.stage_cost_credits * cost_mult).round();
        if current_credits + 1e-6 < cost {
            return Err(format!(
                "全球信用点不足，推进「{}」第 {} 阶段需要 {cost:.0} 信用点",
                def.name,
                rt.completed_stages + 1
            ));
        }
        rt.in_progress = true;
        rt.stage_elapsed_secs = 0.0;
        Ok((def.name.clone(), rt.completed_stages + 1, cost))
    }

    /// Exponential stage cost for the 12-stage Civilization Spark Tower: 1e10 (stage 1) -> 1e14 (stage 12).
    pub fn spark_tower_stage_cost(stage: u8) -> f64 {
        let clamped = stage.clamp(1, 12);
        if clamped == 1 {
            return 1e10;
        }
        if clamped == 12 {
            return 1e14;
        }
        (1e10 * 10_f64.powf(4.0 * ((clamped - 1) as f64) / 11.0)).round()
    }

    pub fn start_spark_tower_stage(
        &mut self,
        current_credits: f64,
        cost_mult: f64,
    ) -> Result<(u8, f64), String> {
        self.ensure_initialized();
        let def = &wonders_gateway_catalog().spark_tower;
        if self.spark_tower.completed_stages >= def.stages {
            return Err("【文明火种塔 / 奇点观测站】已达 12 阶段封顶".to_string());
        }
        if self.spark_tower.in_progress {
            return Err("【文明火种塔】当前阶段正在施工中".to_string());
        }
        let next_stage = self.spark_tower.completed_stages + 1;
        let cost = (Self::spark_tower_stage_cost(next_stage) * cost_mult)
            .round()
            .min(1e14);
        if current_credits + 1e-6 < cost {
            return Err(format!(
                "全球信用点不足，推进【文明火种塔】第 {next_stage} 阶段需要 {cost:.0} 信用点"
            ));
        }
        self.spark_tower.in_progress = true;
        self.spark_tower.stage_elapsed_secs = 0.0;
        Ok((next_stage, cost))
    }

    pub fn decode_multiverse_coord(
        &mut self,
        coord_id: &str,
        singularity_pulse: &mut f64,
        signals_decoded: u32,
    ) -> Result<String, String> {
        let cat = wonders_gateway_catalog();
        let def = cat
            .multiverse_gateway
            .iter()
            .find(|c| c.id == coord_id)
            .ok_or_else(|| format!("未知多元宇宙坐标：{coord_id}"))?;
        if self.decoded_coordinates.iter().any(|id| id == coord_id) {
            return Err(format!("坐标「{}」已破译完成", def.name));
        }
        let total_signals = self.captured_signals + signals_decoded;
        if !self.is_wonder_completed("deep_space_radio_array") && signals_decoded == 0 {
            return Err("需建成《深空射电阵列》截获信号，或使用奇点脉冲秒译信号".to_string());
        }
        if total_signals < def.signal_count_req {
            if *singularity_pulse + 1e-6 < def.decode_pulse_cost {
                return Err(format!(
                    "破译「{}」需累计 {} 条异界信号（或消耗 {:.0} 奇点脉冲秒译）",
                    def.name, def.signal_count_req, def.decode_pulse_cost
                ));
            }
            *singularity_pulse -= def.decode_pulse_cost;
        }
        self.decoded_coordinates.push(def.id.clone());
        Ok(def.name.clone())
    }

    pub fn apply_warp_secs(&mut self, warp_secs: f64, eng_wf: u32, build_speed_mult: f64) -> WondersSparkTickResult {
        self.advance(warp_secs, eng_wf, build_speed_mult)
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        eng_wf: u32,
        build_speed_mult: f64,
    ) -> WondersSparkTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return WondersSparkTickResult::default();
        }
        self.ensure_initialized();
        let cat = wonders_gateway_catalog();
        let speed = (1.0 + (eng_wf as f64) * 0.025) * build_speed_mult.max(0.5);
        let mut out = WondersSparkTickResult::default();

        for w in &cat.wonders {
            let blueprint_mult = if self.has_blueprint(&w.id) { 2.0 } else { 1.0 };
            if let Some(rt) = self.wonders.get_mut(&w.id) {
                if rt.in_progress && rt.completed_stages < w.stages {
                    rt.stage_elapsed_secs += dt_secs * speed * blueprint_mult;
                    let dur = w.stage_duration_secs as f64;
                    if rt.stage_elapsed_secs + 1e-6 >= dur {
                        rt.stage_elapsed_secs = 0.0;
                        rt.in_progress = false;
                        rt.completed_stages += 1;
                        out.completed_stages += 1;
                    }
                }
                if rt.completed_stages >= w.stages
                    && !self.blueprint_unlocked_wonders.iter().any(|id| id == &w.id)
                {
                    self.blueprint_unlocked_wonders.push(w.id.clone());
                }
            }
        }

        let st_def = &cat.spark_tower;
        if self.spark_tower.in_progress && self.spark_tower.completed_stages < st_def.stages {
            self.spark_tower.stage_elapsed_secs += dt_secs * speed;
            let dur = st_def.stage_duration_secs as f64;
            if self.spark_tower.stage_elapsed_secs + 1e-6 >= dur {
                self.spark_tower.stage_elapsed_secs = 0.0;
                self.spark_tower.in_progress = false;
                self.spark_tower.completed_stages += 1;
                out.completed_stages += 1;
                if self.spark_tower.completed_stages >= st_def.stages {
                    out.spark_tower_just_completed = true;
                }
            }
        }

        if self.is_wonder_completed("deep_space_radio_array") {
            self.radio_signal_timer_secs += dt_secs;
            let gained = (self.radio_signal_timer_secs / 1800.0).floor() as u32;
            if gained > 0 {
                self.radio_signal_timer_secs -= (gained as f64) * 1800.0;
                self.captured_signals += gained;
                out.newly_captured_signals = gained;
            }
        }

        if self.spark_tower_completed() {
            self.singularity_rank_score += dt_secs * (1.0 + (eng_wf as f64) * 0.01);
        }

        out
    }

    pub fn panel_dto(
        &self,
        eng_wf: u32,
        cost_mult: f64,
        final_wonders_ready: bool,
    ) -> Era6WondersSparkPanelDto {
        let cat = wonders_gateway_catalog();
        let wonders = cat
            .wonders
            .iter()
            .map(|w| {
                let rt = self.wonders.get(&w.id);
                let completed = rt.map(|r| r.completed_stages).unwrap_or(0);
                let in_prog = rt.is_some_and(|r| r.in_progress);
                let elapsed = rt.map(|r| r.stage_elapsed_secs).unwrap_or(0.0);
                let pct = if in_prog {
                    ((elapsed / (w.stage_duration_secs.max(1) as f64)) * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                Era6WonderViewDto {
                    id: w.id.clone(),
                    name: w.name.clone(),
                    tier_group: w.tier_group.clone(),
                    completed_stages: completed,
                    total_stages: w.stages,
                    in_progress: in_prog,
                    stage_progress_pct: pct,
                    next_stage_cost: (completed < w.stages)
                        .then(|| (w.stage_cost_credits * cost_mult).round()),
                    locked_by_gate: w.tier_group == "final" && !final_wonders_ready,
                    effect_desc: w.effect_desc.clone(),
                }
            })
            .collect();

        let st_def = &cat.spark_tower;
        let st_pct = if self.spark_tower.in_progress {
            ((self.spark_tower.stage_elapsed_secs / (st_def.stage_duration_secs.max(1) as f64))
                * 100.0)
                .clamp(0.0, 100.0)
        } else {
            0.0
        };

        let coordinates = cat
            .multiverse_gateway
            .iter()
            .map(|c| Era6MultiverseCoordViewDto {
                id: c.id.clone(),
                name: c.name.clone(),
                signal_count_req: c.signal_count_req,
                decode_pulse_cost: c.decode_pulse_cost,
                expansion_tag: c.expansion_tag.clone(),
                preview_desc: c.preview_desc.clone(),
                decoded: self.decoded_coordinates.iter().any(|id| id == &c.id),
            })
            .collect();

        let next_spark_cost = (self.spark_tower.completed_stages < st_def.stages).then(|| {
            (Self::spark_tower_stage_cost(self.spark_tower.completed_stages + 1) * cost_mult)
                .round()
                .min(1e14)
        });
        Era6WondersSparkPanelDto {
            wonders,
            spark_tower_stage: self.spark_tower.completed_stages,
            spark_tower_total_stages: st_def.stages,
            spark_tower_in_progress: self.spark_tower.in_progress,
            spark_tower_progress_pct: st_pct,
            spark_tower_next_cost: next_spark_cost,
            next_stage_cost_credits: next_spark_cost,
            completed_mid_wonders_count: self.completed_mid_wonders_count(),
            completed_new_wonders_count: self.completed_new_wonders_count(),
            final_wonders_ready,
            singularity_rank_score: self.singularity_rank_score,
            captured_signals: self.captured_signals,
            decoded_coordinates: self.decoded_coordinates.clone(),
            multiverse_gateway_active: self.multiverse_gateway_active,
            coordinates,
            eng_workforce: eng_wf,
            auto_continue_wonders: self.auto_continue_wonders,
        }
    }
}
