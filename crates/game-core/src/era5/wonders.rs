use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{wonders_governors_catalog, E5MegaprojectDef, E5WonderDef};

pub const WONDER_RUSH_ENERGY_COST: f64 = 40.0;
pub const WONDER_RUSH_WARP_SECS: f64 = 7200.0;
pub const WONDER_RUSH_BUFF_SECS: f64 = 900.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ConstructionRuntime {
    pub id: String,
    pub completed_stages: u8,
    pub in_progress: bool,
    pub stage_elapsed_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WondersState {
    pub megaprojects: HashMap<String, ConstructionRuntime>,
    pub wonders: HashMap<String, ConstructionRuntime>,
    pub rush_buff_secs: f64,
    pub great_library_auto_insp_timer_secs: f64,
}

#[derive(Debug, Clone, Default)]
pub struct WondersTickResult {
    pub completed_stages: u32,
    pub auto_inspiration_triggers: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5ConstructionViewDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub completed_stages: u8,
    pub total_stages: u8,
    pub in_progress: bool,
    pub stage_progress_pct: f64,
    pub next_stage_cost: Option<f64>,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5WondersPanelDto {
    pub eng_workforce: u32,
    pub rush_buff_secs: u32,
    pub completed_megaprojects_count: usize,
    pub total_megaprojects_count: usize,
    pub completed_wonders_count: usize,
    pub total_wonders_count: usize,
    pub world_wonders_ready: bool,
    pub hanging_gardens_completed: bool,
    pub great_library_completed: bool,
    pub canal_stage: u8,
    pub megaprojects: Vec<Era5ConstructionViewDto>,
    pub wonders: Vec<Era5ConstructionViewDto>,
}

pub fn find_megaproject(id: &str) -> Option<&'static E5MegaprojectDef> {
    wonders_governors_catalog()
        .megaprojects
        .iter()
        .find(|m| m.id == id)
}

pub fn find_wonder(id: &str) -> Option<&'static E5WonderDef> {
    wonders_governors_catalog()
        .wonders
        .iter()
        .find(|w| w.id == id)
}

impl WondersState {
    pub fn ensure_initialized(&mut self) {
        let cat = wonders_governors_catalog();
        for m in &cat.megaprojects {
            self.megaprojects
                .entry(m.id.clone())
                .or_insert_with(|| ConstructionRuntime {
                    id: m.id.clone(),
                    completed_stages: 0,
                    in_progress: false,
                    stage_elapsed_secs: 0.0,
                });
        }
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
    }

    pub fn canal_stage(&self) -> u8 {
        self.megaprojects
            .get("transcontinental_canal")
            .map(|c| c.completed_stages)
            .unwrap_or(0)
    }

    pub fn completed_megaprojects_count(&self) -> usize {
        wonders_governors_catalog()
            .megaprojects
            .iter()
            .filter(|def| {
                self.megaprojects
                    .get(&def.id)
                    .is_some_and(|rt| rt.completed_stages >= def.stages)
            })
            .count()
    }

    pub fn completed_wonders_count(&self) -> usize {
        wonders_governors_catalog()
            .wonders
            .iter()
            .filter(|def| {
                self.wonders
                    .get(&def.id)
                    .is_some_and(|rt| rt.completed_stages >= def.stages)
            })
            .count()
    }

    pub fn hanging_gardens_completed(&self) -> bool {
        find_wonder("hanging_gardens").is_some_and(|def| {
            self.wonders
                .get(&def.id)
                .is_some_and(|rt| rt.completed_stages >= def.stages)
        })
    }

    pub fn great_library_completed(&self) -> bool {
        find_wonder("great_library").is_some_and(|def| {
            self.wonders
                .get(&def.id)
                .is_some_and(|rt| rt.completed_stages >= def.stages)
        })
    }

    pub fn polar_icebreaker_port_completed(&self) -> bool {
        find_megaproject("polar_icebreaker_port").is_some_and(|def| {
            self.megaprojects
                .get(&def.id)
                .is_some_and(|rt| rt.completed_stages >= def.stages)
        })
    }

    pub fn start_megaproject_stage_cost(&self, id: &str) -> Result<(String, u8, f64), String> {
        let def = find_megaproject(id)
            .ok_or_else(|| format!("未知国家大工程：{id}"))?;
        let rt = self
            .megaprojects
            .get(id)
            .ok_or_else(|| format!("大工程尚未初始化：{id}"))?;
        if rt.completed_stages >= def.stages {
            return Err(format!("国家大工程《{}》已全部竣工", def.name));
        }
        if rt.in_progress {
            return Err(format!("国家大工程《{}》当前阶段正在施工中", def.name));
        }
        let next_stage = rt.completed_stages + 1;
        let cost = (def.stage_cost_pounds * 1.45_f64.powi(rt.completed_stages as i32)).round();
        Ok((def.name.clone(), next_stage, cost))
    }

    pub fn commit_start_megaproject_stage(&mut self, id: &str) -> Result<(String, u8), String> {
        self.ensure_initialized();
        let def = find_megaproject(id)
            .ok_or_else(|| format!("未知国家大工程：{id}"))?;
        let rt = self
            .megaprojects
            .get_mut(id)
            .ok_or_else(|| format!("大工程尚未初始化：{id}"))?;
        rt.in_progress = true;
        rt.stage_elapsed_secs = 0.0;
        Ok((def.name.clone(), rt.completed_stages + 1))
    }

    pub fn start_wonder_stage_cost(
        &self,
        id: &str,
        world_wonders_ready: bool,
    ) -> Result<(String, u8, f64), String> {
        let def = find_wonder(id)
            .ok_or_else(|| format!("未知世界奇观：{id}"))?;
        if !world_wonders_ready {
            return Err(format!(
                "动工世界奇观《{}》需至少建成 3 座大工程 + 科技《宏伟建筑学》+ 新增金镑 ≥ 1,500,000",
                def.name
            ));
        }
        let rt = self
            .wonders
            .get(id)
            .ok_or_else(|| format!("奇观尚未初始化：{id}"))?;
        if rt.completed_stages >= def.stages {
            return Err(format!("世界奇观《{}》已宏伟落成", def.name));
        }
        if rt.in_progress {
            return Err(format!("世界奇观《{}》当前阶段正在施工中", def.name));
        }
        let next_stage = rt.completed_stages + 1;
        let discount = if self.completed_megaprojects_count() >= 6 {
            0.75
        } else {
            1.0
        };
        let cost =
            (def.stage_cost_pounds * 1.35_f64.powi(rt.completed_stages as i32) * discount).round();
        Ok((def.name.clone(), next_stage, cost))
    }

    pub fn commit_start_wonder_stage(&mut self, id: &str) -> Result<(String, u8), String> {
        self.ensure_initialized();
        let def = find_wonder(id)
            .ok_or_else(|| format!("未知世界奇观：{id}"))?;
        let rt = self
            .wonders
            .get_mut(id)
            .ok_or_else(|| format!("奇观尚未初始化：{id}"))?;
        rt.in_progress = true;
        rt.stage_elapsed_secs = 0.0;
        Ok((def.name.clone(), rt.completed_stages + 1))
    }

    pub fn rush_all_constructions(&mut self) -> Result<usize, String> {
        self.ensure_initialized();
        let mut rushed = 0_usize;
        for def in &wonders_governors_catalog().megaprojects {
            if let Some(rt) = self.megaprojects.get_mut(&def.id) {
                if rt.in_progress {
                    rushed += 1;
                    rt.stage_elapsed_secs += WONDER_RUSH_WARP_SECS;
                    let dur = def.stage_duration_secs.max(1) as f64;
                    if rt.stage_elapsed_secs >= dur {
                        rt.stage_elapsed_secs = 0.0;
                        rt.in_progress = false;
                        rt.completed_stages = (rt.completed_stages + 1).min(def.stages);
                    }
                }
            }
        }
        for def in &wonders_governors_catalog().wonders {
            if let Some(rt) = self.wonders.get_mut(&def.id) {
                if rt.in_progress {
                    rushed += 1;
                    rt.stage_elapsed_secs += WONDER_RUSH_WARP_SECS;
                    let dur = def.stage_duration_secs.max(1) as f64;
                    if rt.stage_elapsed_secs >= dur {
                        rt.stage_elapsed_secs = 0.0;
                        rt.in_progress = false;
                        rt.completed_stages = (rt.completed_stages + 1).min(def.stages);
                    }
                }
            }
        }
        if rushed == 0 {
            return Err("当前无正在施工中的大工程或世界奇观".to_string());
        }
        self.rush_buff_secs = WONDER_RUSH_BUFF_SECS;
        Ok(rushed)
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        focus_energy: f64,
        eng_workforce: u32,
        industrial_regime: bool,
    ) -> WondersTickResult {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return WondersTickResult::default();
        }
        self.ensure_initialized();
        if self.rush_buff_secs > 0.0 {
            self.rush_buff_secs = (self.rush_buff_secs - dt_secs).max(0.0);
        }

        let speed_mult = (1.0 + (eng_workforce as f64) * 0.04)
            * if focus_energy >= 70.0 { 3.0 } else { 1.0 }
            * if industrial_regime { 1.4 } else { 1.0 }
            * if self.rush_buff_secs > 0.0 { 2.0 } else { 1.0 };

        let mut res = WondersTickResult::default();
        let cat = wonders_governors_catalog();
        for def in &cat.megaprojects {
            if let Some(rt) = self.megaprojects.get_mut(&def.id) {
                if rt.in_progress && rt.completed_stages < def.stages {
                    rt.stage_elapsed_secs += dt_secs * speed_mult;
                    let dur = def.stage_duration_secs.max(1) as f64;
                    if rt.stage_elapsed_secs >= dur {
                        rt.stage_elapsed_secs = 0.0;
                        rt.in_progress = false;
                        rt.completed_stages = (rt.completed_stages + 1).min(def.stages);
                        res.completed_stages += 1;
                    }
                }
            }
        }
        for def in &cat.wonders {
            if let Some(rt) = self.wonders.get_mut(&def.id) {
                if rt.in_progress && rt.completed_stages < def.stages {
                    rt.stage_elapsed_secs += dt_secs * speed_mult;
                    let dur = def.stage_duration_secs.max(1) as f64;
                    if rt.stage_elapsed_secs >= dur {
                        rt.stage_elapsed_secs = 0.0;
                        rt.in_progress = false;
                        rt.completed_stages = (rt.completed_stages + 1).min(def.stages);
                        res.completed_stages += 1;
                    }
                }
            }
        }

        if self.great_library_completed() {
            self.great_library_auto_insp_timer_secs += dt_secs;
            while self.great_library_auto_insp_timer_secs >= 86_400.0 {
                self.great_library_auto_insp_timer_secs -= 86_400.0;
                res.auto_inspiration_triggers += 1;
            }
        }

        res
    }

    pub fn panel_dto(
        &self,
        eng_workforce: u32,
        world_wonders_ready: bool,
    ) -> Era5WondersPanelDto {
        let cat = wonders_governors_catalog();
        let all_6_mega = self.completed_megaprojects_count() >= cat.megaprojects.len();
        let megaprojects = cat
            .megaprojects
            .iter()
            .map(|def| {
                let rt = self.megaprojects.get(&def.id);
                let done = rt.map(|r| r.completed_stages).unwrap_or(0);
                let in_prog = rt.map(|r| r.in_progress).unwrap_or(false);
                let elapsed = rt.map(|r| r.stage_elapsed_secs).unwrap_or(0.0);
                let dur = def.stage_duration_secs.max(1) as f64;
                Era5ConstructionViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    kind: "megaproject".to_string(),
                    completed_stages: done,
                    total_stages: def.stages,
                    in_progress: in_prog,
                    stage_progress_pct: if in_prog {
                        ((elapsed / dur) * 100.0).clamp(0.0, 100.0)
                    } else {
                        0.0
                    },
                    next_stage_cost: if done < def.stages && !in_prog {
                        Some((def.stage_cost_pounds * 1.45_f64.powi(done as i32)).round())
                    } else {
                        None
                    },
                    effect_desc: def.effect_desc.clone(),
                }
            })
            .collect();

        let wonders = cat
            .wonders
            .iter()
            .map(|def| {
                let rt = self.wonders.get(&def.id);
                let done = rt.map(|r| r.completed_stages).unwrap_or(0);
                let in_prog = rt.map(|r| r.in_progress).unwrap_or(false);
                let elapsed = rt.map(|r| r.stage_elapsed_secs).unwrap_or(0.0);
                let dur = def.stage_duration_secs.max(1) as f64;
                let disc = if all_6_mega { 0.75 } else { 1.0 };
                Era5ConstructionViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    kind: "wonder".to_string(),
                    completed_stages: done,
                    total_stages: def.stages,
                    in_progress: in_prog,
                    stage_progress_pct: if in_prog {
                        ((elapsed / dur) * 100.0).clamp(0.0, 100.0)
                    } else {
                        0.0
                    },
                    next_stage_cost: if done < def.stages && !in_prog {
                        Some(
                            (def.stage_cost_pounds * 1.35_f64.powi(done as i32) * disc).round(),
                        )
                    } else {
                        None
                    },
                    effect_desc: def.effect_desc.clone(),
                }
            })
            .collect();

        Era5WondersPanelDto {
            eng_workforce,
            rush_buff_secs: self.rush_buff_secs.ceil() as u32,
            completed_megaprojects_count: self.completed_megaprojects_count(),
            total_megaprojects_count: cat.megaprojects.len(),
            completed_wonders_count: self.completed_wonders_count(),
            total_wonders_count: cat.wonders.len(),
            world_wonders_ready,
            hanging_gardens_completed: self.hanging_gardens_completed(),
            great_library_completed: self.great_library_completed(),
            canal_stage: self.canal_stage(),
            megaprojects,
            wonders,
        }
    }
}
