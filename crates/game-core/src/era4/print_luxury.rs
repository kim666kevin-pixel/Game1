use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{steam_luxury_chains_catalog, trade_bank_print_catalog};

pub const MAX_LUXURY_QUEUES: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LuxuryQueueSlot {
    pub recipe_id: String,
    pub progress_secs: f64,
    pub pending_output: u64,
    pub total_crafted: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PrintLuxuryState {
    pub active_opinion_id: String,
    pub published_ids: Vec<String>,
    pub queues: Vec<LuxuryQueueSlot>,
    pub luxury_tier4_supplied: bool,
    pub total_luxury_crafted: u64,
}

impl Default for PrintLuxuryState {
    fn default() -> Self {
        Self {
            active_opinion_id: "tech_special".to_string(),
            published_ids: Vec::new(),
            queues: vec![
                LuxuryQueueSlot {
                    recipe_id: "lux_prec_01".to_string(),
                    ..LuxuryQueueSlot::default()
                },
                LuxuryQueueSlot {
                    recipe_id: "lux_inst_01".to_string(),
                    ..LuxuryQueueSlot::default()
                },
                LuxuryQueueSlot {
                    recipe_id: "lux_good_01".to_string(),
                    ..LuxuryQueueSlot::default()
                },
            ],
            luxury_tier4_supplied: false,
            total_luxury_crafted: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4PublicationDto {
    pub id: String,
    pub name: String,
    pub culture_cost: f64,
    pub perm_bonus_key: String,
    pub perm_bonus_val: f64,
    pub published: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4OpinionDto {
    pub id: String,
    pub name: String,
    pub effect_key: String,
    pub effect_value: f64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4LuxuryQueueDto {
    pub queue_idx: usize,
    pub recipe_id: String,
    pub recipe_name: String,
    pub category: String,
    pub cycle_secs: u32,
    pub base_value: f64,
    pub progress_pct: f64,
    pub pending_output: u64,
    pub total_crafted: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4PrintLuxuryPanelDto {
    pub active_opinion_id: String,
    pub published_count: usize,
    pub luxury_tier4_supplied: bool,
    pub effective_morale_pct: f64,
    pub morale_cap_pct: f64,
    pub total_luxury_crafted: u64,
    pub opinions: Vec<Era4OpinionDto>,
    pub publications: Vec<Era4PublicationDto>,
    pub queues: Vec<Era4LuxuryQueueDto>,
}

impl PrintLuxuryState {
    pub fn set_public_opinion(&mut self, opinion_id: &str) -> Result<String, String> {
        let def = trade_bank_print_catalog()
            .public_opinions
            .iter()
            .find(|o| o.id == opinion_id)
            .ok_or_else(|| format!("未知报社舆论导向：{opinion_id}"))?;
        self.active_opinion_id = def.id.clone();
        Ok(def.name.clone())
    }

    pub fn publish_edition(
        &mut self,
        pub_id: &str,
        culture_points: &mut f64,
    ) -> Result<String, String> {
        let def = trade_bank_print_catalog()
            .publications
            .iter()
            .find(|p| p.id == pub_id)
            .ok_or_else(|| format!("未知报刊典籍：{pub_id}"))?;
        if self.published_ids.iter().any(|id| id == pub_id) {
            return Err(format!("《{}》已出版", def.name));
        }
        if *culture_points + 1e-6 < def.culture_cost {
            return Err(format!(
                "文化点数不足，出版《{}》需要 {:.0} 文化点",
                def.name, def.culture_cost
            ));
        }
        *culture_points = (*culture_points - def.culture_cost).max(0.0);
        self.published_ids.push(def.id.clone());
        Ok(def.name.clone())
    }

    pub fn set_luxury_queue(&mut self, queue_idx: usize, recipe_id: &str) -> Result<String, String> {
        if queue_idx >= MAX_LUXURY_QUEUES {
            return Err(format!("精密奢品工坊仅支持 0–{} 号队列", MAX_LUXURY_QUEUES - 1));
        }
        let def = steam_luxury_chains_catalog()
            .luxury_recipes
            .iter()
            .find(|r| r.id == recipe_id)
            .ok_or_else(|| format!("未知精密奢品配方：{recipe_id}"))?;
        while self.queues.len() <= queue_idx {
            self.queues.push(LuxuryQueueSlot::default());
        }
        self.queues[queue_idx].recipe_id = def.id.clone();
        self.queues[queue_idx].progress_secs = 0.0;
        Ok(def.name.clone())
    }

    pub fn supply_tier4_luxury(&mut self, goods: &mut HashMap<String, u64>) -> Result<u64, String> {
        let cat = steam_luxury_chains_catalog();
        let target_id = cat
            .luxury_recipes
            .iter()
            .filter(|r| r.category == "luxury_good")
            .find(|r| goods.get(&r.id).copied().unwrap_or(0) > 0)
            .map(|r| r.id.clone())
            .ok_or_else(|| "商埠总仓暂无 4 级奢侈品成品可供投放".to_string())?;
        if let Some(cnt) = goods.get_mut(&target_id) {
            *cnt = cnt.saturating_sub(1);
            if *cnt == 0 {
                goods.remove(&target_id);
            }
        }
        self.luxury_tier4_supplied = true;
        Ok(1)
    }

    pub fn morale_cap_pct(&self, civic_all_three_met: bool) -> f64 {
        if self.luxury_tier4_supplied && civic_all_three_met {
            300.0
        } else if self.luxury_tier4_supplied {
            250.0
        } else {
            200.0
        }
    }

    pub fn effective_morale_pct(
        &self,
        grid_morale_penalty: f64,
        civic_all_three_met: bool,
    ) -> f64 {
        let cap = self.morale_cap_pct(civic_all_three_met);
        let raw = 120.0
            + (self.published_ids.len() as f64) * 4.0
            + if self.luxury_tier4_supplied { 100.0 } else { 0.0 }
            + if self.active_opinion_id == "civic_supplement" {
                30.0
            } else {
                0.0
            }
            - grid_morale_penalty;
        raw.clamp(50.0, cap)
    }

    pub fn morale_multiplier(
        &self,
        grid_morale_penalty: f64,
        civic_all_three_met: bool,
    ) -> f64 {
        self.effective_morale_pct(grid_morale_penalty, civic_all_three_met) / 100.0
    }

    pub fn step(
        &mut self,
        dt_secs: f64,
        printers: u32,
        artisans: u32,
        focus_energy: f64,
    ) -> f64 {
        if dt_secs <= 0.0 {
            return 0.0;
        }
        let culture_gained = (1.5 + (printers as f64) * 0.15)
            * (1.0 + (self.published_ids.len() as f64) * 0.08)
            * dt_secs;

        let cat = steam_luxury_chains_catalog();
        let speed = (1.0 + (artisans as f64) * 0.02) * if focus_energy >= 70.0 { 1.5 } else { 1.0 };
        for slot in &mut self.queues {
            let Some(def) = cat.luxury_recipes.iter().find(|r| r.id == slot.recipe_id) else {
                continue;
            };
            let cycle = (def.cycle_secs as f64).max(1.0);
            slot.progress_secs += dt_secs * speed;
            if slot.progress_secs >= cycle {
                let qty = (slot.progress_secs / cycle).floor() as u64;
                slot.progress_secs -= (qty as f64) * cycle;
                slot.pending_output += qty;
                slot.total_crafted += qty;
                self.total_luxury_crafted += qty;
            }
        }
        culture_gained
    }

    pub fn collect_luxury_outputs(&mut self, goods: &mut HashMap<String, u64>) -> u64 {
        let mut total = 0u64;
        for slot in &mut self.queues {
            if slot.pending_output > 0 {
                *goods.entry(slot.recipe_id.clone()).or_insert(0) += slot.pending_output;
                total += slot.pending_output;
                slot.pending_output = 0;
            }
        }
        total
    }

    pub fn panel_dto(
        &self,
        grid_morale_penalty: f64,
        civic_all_three_met: bool,
    ) -> Era4PrintLuxuryPanelDto {
        let tbp = trade_bank_print_catalog();
        let slc = steam_luxury_chains_catalog();

        let opinions = tbp
            .public_opinions
            .iter()
            .map(|o| Era4OpinionDto {
                id: o.id.clone(),
                name: o.name.clone(),
                effect_key: o.effect_key.clone(),
                effect_value: o.effect_value,
                active: self.active_opinion_id == o.id,
            })
            .collect();

        let publications = tbp
            .publications
            .iter()
            .map(|p| Era4PublicationDto {
                id: p.id.clone(),
                name: p.name.clone(),
                culture_cost: p.culture_cost,
                perm_bonus_key: p.perm_bonus_key.clone(),
                perm_bonus_val: p.perm_bonus_val,
                published: self.published_ids.iter().any(|id| id == &p.id),
            })
            .collect();

        let queues = self
            .queues
            .iter()
            .enumerate()
            .map(|(idx, slot)| {
                let def = slc.luxury_recipes.iter().find(|r| r.id == slot.recipe_id);
                let cycle_secs = def.map(|d| d.cycle_secs).unwrap_or(120);
                Era4LuxuryQueueDto {
                    queue_idx: idx,
                    recipe_id: slot.recipe_id.clone(),
                    recipe_name: def.map(|d| d.name.clone()).unwrap_or_default(),
                    category: def.map(|d| d.category.clone()).unwrap_or_default(),
                    cycle_secs,
                    base_value: def.map(|d| d.base_value).unwrap_or(0.0),
                    progress_pct: (slot.progress_secs / (cycle_secs as f64).max(1.0) * 100.0)
                        .clamp(0.0, 100.0),
                    pending_output: slot.pending_output,
                    total_crafted: slot.total_crafted,
                }
            })
            .collect();

        Era4PrintLuxuryPanelDto {
            active_opinion_id: self.active_opinion_id.clone(),
            published_count: self.published_ids.len(),
            luxury_tier4_supplied: self.luxury_tier4_supplied,
            effective_morale_pct: self
                .effective_morale_pct(grid_morale_penalty, civic_all_three_met),
            morale_cap_pct: self.morale_cap_pct(civic_all_three_met),
            total_luxury_crafted: self.total_luxury_crafted,
            opinions,
            publications,
            queues,
        }
    }
}
