use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::metallurgy_hydro_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WorkshopQueueState {
    pub recipe_id: Option<String>,
    pub progress_secs: f64,
    pub looping: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HeavyWorkshopState {
    pub id: String,
    pub unlocked_queues: u8,
    pub queues: Vec<WorkshopQueueState>,
    pub total_batches: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MetallurgyState {
    pub workshops: HashMap<String, HeavyWorkshopState>,
    pub highest_equip_tier: u8,
    pub gold_gear_count: u64,
    pub smithy_gear_crafted: u64,
    pub total_batches: u64,
    pub ceramic_jars_fed_to_era2: u64,
    pub pending_goods: HashMap<String, u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3HeavyWorkshopDto {
    pub id: String,
    pub name: String,
    pub unlocked_queues: u8,
    pub next_queue_cost: Option<f64>,
    pub total_batches: u64,
    pub queues: Vec<WorkshopQueueState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3RecipeViewDto {
    pub id: String,
    pub workshop_id: String,
    pub name: String,
    pub cycle_secs: u32,
    pub base_value: f64,
    pub equip_tier: u8,
    pub feeds_era2_cellar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3MetallurgyPanelDto {
    pub workshops: Vec<Era3HeavyWorkshopDto>,
    pub recipes: Vec<Era3RecipeViewDto>,
    pub highest_equip_tier: u8,
    pub gold_gear_count: u64,
    pub smithy_gear_crafted: u64,
    pub total_batches: u64,
    pub ceramic_jars_fed_to_era2: u64,
    pub pending_goods_count: u64,
}

const WORKSHOP_META: [(&str, &str); 4] = [
    ("smelter", "冶金熔炉"),
    ("blacksmith", "村落铁匠铺"),
    ("kiln", "砖瓦陶瓷窑"),
    ("lumber_stone", "木石建材厂"),
];

impl MetallurgyState {
    pub fn ensure_default_workshops(&mut self) {
        for (wid, _) in WORKSHOP_META {
            let entry = self
                .workshops
                .entry(wid.to_string())
                .or_insert_with(|| HeavyWorkshopState {
                    id: wid.to_string(),
                    unlocked_queues: 1,
                    queues: vec![WorkshopQueueState {
                        recipe_id: None,
                        progress_secs: 0.0,
                        looping: true,
                    }],
                    total_batches: 0,
                });
            entry.unlocked_queues = entry.unlocked_queues.clamp(1, 3);
            while entry.queues.len() < entry.unlocked_queues as usize {
                entry.queues.push(WorkshopQueueState {
                    recipe_id: None,
                    progress_secs: 0.0,
                    looping: true,
                });
            }
        }
    }

    pub fn set_recipe(
        &mut self,
        workshop_id: &str,
        queue_idx: u8,
        recipe_id: &str,
    ) -> Result<(), String> {
        self.ensure_default_workshops();
        let rec = metallurgy_hydro_catalog()
            .recipes
            .iter()
            .find(|r| r.id == recipe_id && r.workshop_id == workshop_id)
            .ok_or_else(|| format!("重作坊「{workshop_id}」不存在配方「{recipe_id}」"))?;
        let ws = self
            .workshops
            .get_mut(workshop_id)
            .ok_or_else(|| format!("未知重作坊：{workshop_id}"))?;
        let idx = queue_idx as usize;
        if idx >= ws.unlocked_queues as usize {
            return Err(format!("队列 #{} 尚未扩建解锁", idx + 1));
        }
        ws.queues[idx].recipe_id = Some(rec.id.clone());
        ws.queues[idx].progress_secs = 0.0;
        Ok(())
    }

    pub fn toggle_loop(&mut self, workshop_id: &str, queue_idx: u8) -> Result<bool, String> {
        self.ensure_default_workshops();
        let ws = self
            .workshops
            .get_mut(workshop_id)
            .ok_or_else(|| format!("未知重作坊：{workshop_id}"))?;
        let idx = queue_idx as usize;
        if idx >= ws.queues.len() {
            return Err(format!("无效队列索引：{idx}"));
        }
        ws.queues[idx].looping = !ws.queues[idx].looping;
        Ok(ws.queues[idx].looping)
    }

    pub fn upgrade_queue_cost(&self, workshop_id: &str) -> Result<f64, String> {
        let cur = self
            .workshops
            .get(workshop_id)
            .map(|w| w.unlocked_queues)
            .unwrap_or(1);
        match cur {
            1 => Ok(3_000.0),
            2 => Ok(15_000.0),
            _ => Err("该重作坊已扩建至最大 3 条并行队列".to_string()),
        }
    }

    pub fn upgrade_queues(&mut self, workshop_id: &str) -> Result<u8, String> {
        self.ensure_default_workshops();
        let ws = self
            .workshops
            .get_mut(workshop_id)
            .ok_or_else(|| format!("未知重作坊：{workshop_id}"))?;
        if ws.unlocked_queues >= 3 {
            return Err("该重作坊已扩建至最大 3 条并行队列".to_string());
        }
        ws.unlocked_queues += 1;
        ws.queues.push(WorkshopQueueState {
            recipe_id: None,
            progress_secs: 0.0,
            looping: true,
        });
        Ok(ws.unlocked_queues)
    }

    /// Ticks all active queues in O(1); returns Era 2 ceramic jars produced.
    pub fn step(
        &mut self,
        dt_secs: f64,
        workers_by_workshop: &HashMap<String, u32>,
        speed_mult: f64,
        gold_forge_charges: &mut u32,
    ) -> u64 {
        self.ensure_default_workshops();
        let mut ceramic_jars_produced = 0_u64;
        if dt_secs <= 0.0 {
            return 0;
        }
        let cat = metallurgy_hydro_catalog();

        for (wid, _) in WORKSHOP_META {
            let workers = workers_by_workshop.get(wid).copied().unwrap_or(0);
            if workers == 0 {
                continue;
            }
            let Some(ws) = self.workshops.get_mut(wid) else {
                continue;
            };
            let active_queues = ws
                .queues
                .iter()
                .filter(|q| q.recipe_id.is_some())
                .count() as u32;
            if active_queues == 0 {
                continue;
            }
            let dual_worker_speed = if workers >= active_queues * 2 {
                1.0 / 0.6
            } else {
                1.0
            };
            let eff_dt = dt_secs * dual_worker_speed * speed_mult.max(0.1);

            for q in &mut ws.queues {
                let Some(rid) = q.recipe_id.clone() else {
                    continue;
                };
                let Some(rec) = cat.recipes.iter().find(|r| r.id == rid) else {
                    continue;
                };
                let cycle = (rec.cycle_secs as f64).max(1.0);
                q.progress_secs += eff_dt;
                let batches = (q.progress_secs / cycle).floor() as u64;
                if batches == 0 {
                    continue;
                }
                let actual_batches = if q.looping {
                    q.progress_secs -= (batches as f64) * cycle;
                    batches
                } else {
                    q.progress_secs = 0.0;
                    q.recipe_id = None;
                    1
                };
                ws.total_batches += actual_batches;
                self.total_batches += actual_batches;
                *self.pending_goods.entry(rec.id.clone()).or_insert(0) += actual_batches;

                if rec.equip_tier > 0 {
                    self.highest_equip_tier = self.highest_equip_tier.max(rec.equip_tier);
                    self.smithy_gear_crafted += actual_batches;
                    if *gold_forge_charges > 0 {
                        let used = (*gold_forge_charges as u64).min(actual_batches);
                        *gold_forge_charges -= used as u32;
                        self.gold_gear_count += used;
                    }
                }
                if rec.feeds_era2_cellar {
                    self.ceramic_jars_fed_to_era2 += actual_batches;
                    ceramic_jars_produced += actual_batches;
                }
            }
        }
        ceramic_jars_produced
    }

    pub fn collect_all_pending(&mut self) -> HashMap<String, u64> {
        self.pending_goods.drain().collect()
    }

    pub fn panel_dto(&self) -> Era3MetallurgyPanelDto {
        let workshops = WORKSHOP_META
            .iter()
            .map(|(wid, name)| {
                let ws = self.workshops.get(*wid);
                let unlocked_queues = ws.map(|w| w.unlocked_queues).unwrap_or(1);
                let next_queue_cost = match unlocked_queues {
                    1 => Some(3_000.0),
                    2 => Some(15_000.0),
                    _ => None,
                };
                Era3HeavyWorkshopDto {
                    id: (*wid).to_string(),
                    name: (*name).to_string(),
                    unlocked_queues,
                    next_queue_cost,
                    total_batches: ws.map(|w| w.total_batches).unwrap_or(0),
                    queues: ws.map(|w| w.queues.clone()).unwrap_or_default(),
                }
            })
            .collect();
        let recipes = metallurgy_hydro_catalog()
            .recipes
            .iter()
            .map(|r| Era3RecipeViewDto {
                id: r.id.clone(),
                workshop_id: r.workshop_id.clone(),
                name: r.name.clone(),
                cycle_secs: r.cycle_secs,
                base_value: r.base_value,
                equip_tier: r.equip_tier,
                feeds_era2_cellar: r.feeds_era2_cellar,
            })
            .collect();
        Era3MetallurgyPanelDto {
            workshops,
            recipes,
            highest_equip_tier: self.highest_equip_tier,
            gold_gear_count: self.gold_gear_count,
            smithy_gear_crafted: self.smithy_gear_crafted,
            total_batches: self.total_batches,
            ceramic_jars_fed_to_era2: self.ceramic_jars_fed_to_era2,
            pending_goods_count: self.pending_goods.values().copied().sum(),
        }
    }
}
