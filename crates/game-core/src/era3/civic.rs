use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::era3::catalog::market_tavern_clinic_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveTavernEvent {
    pub event_id: String,
    pub name: String,
    pub remaining_secs: f64,
    pub morale_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CivicState {
    pub diet_score: f64,
    pub hygiene_score: f64,
    pub entertainment_score: f64,
    pub morale_pct: f64,
    pub peak_morale_pct: f64,
    pub active_event: Option<ActiveTavernEvent>,
    pub era2_vintages_consumed: u64,
    pub wanderers_attracted: u64,
    pub selected_tonic_id: Option<String>,
    pub tonic_progress_secs: f64,
    pub tonic_stock: HashMap<String, u64>,
    pub total_tonics_brewed: u64,
    pub cold_immune_secs: f64,
    pub injury_immune_secs: f64,
    pub epidemic_immune_secs: f64,
    pub battle_heal_charges: u64,
}

impl Default for CivicState {
    fn default() -> Self {
        Self {
            diet_score: 100.0,
            hygiene_score: 100.0,
            entertainment_score: 100.0,
            morale_pct: 100.0,
            peak_morale_pct: 100.0,
            active_event: None,
            era2_vintages_consumed: 0,
            wanderers_attracted: 0,
            selected_tonic_id: Some("tonic_01".to_string()),
            tonic_progress_secs: 0.0,
            tonic_stock: HashMap::new(),
            total_tonics_brewed: 0,
            cold_immune_secs: 0.0,
            injury_immune_secs: 0.0,
            epidemic_immune_secs: 0.0,
            battle_heal_charges: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3TavernEventViewDto {
    pub id: String,
    pub name: String,
    pub duration_secs: u32,
    pub morale_bonus: f64,
    pub era2_vintage_cost: u64,
    pub cost_town_coins: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3TonicViewDto {
    pub id: String,
    pub name: String,
    pub duration_secs: u32,
    pub effect_type: String,
    pub cost_town_coins: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3CivicPanelDto {
    pub diet_score: f64,
    pub hygiene_score: f64,
    pub entertainment_score: f64,
    pub morale_pct: f64,
    pub peak_morale_pct: f64,
    pub morale_output_multiplier: f64,
    pub active_event: Option<ActiveTavernEvent>,
    pub era2_vintages_consumed: u64,
    pub wanderers_attracted: u64,
    pub selected_tonic_id: Option<String>,
    pub total_tonics_brewed: u64,
    pub cold_immune_secs: u32,
    pub injury_immune_secs: u32,
    pub epidemic_immune_secs: u32,
    pub battle_heal_charges: u64,
    pub tavern_events: Vec<Era3TavernEventViewDto>,
    pub tonics: Vec<Era3TonicViewDto>,
}

impl CivicState {
    /// >100% grants +15% multiplicative output per +10% morale; <80% decays output.
    pub fn morale_output_multiplier(&self) -> f64 {
        if self.morale_pct > 100.0 {
            1.0 + ((self.morale_pct - 100.0) / 10.0) * 0.15
        } else if self.morale_pct < 80.0 {
            (self.morale_pct / 80.0).max(0.60)
        } else {
            1.0
        }
    }

    pub fn validate_tavern_event(
        &self,
        event_id: &str,
        available_era2_vintages: u64,
    ) -> Result<(String, f64, u64, u32, f64), String> {
        let def = market_tavern_clinic_catalog()
            .tavern_events
            .iter()
            .find(|e| e.id == event_id)
            .ok_or_else(|| format!("未知酒馆夜场：{event_id}"))?;
        if available_era2_vintages < def.era2_vintage_cost {
            return Err(format!(
                "举办「{}」需要 {} 瓶时代 2 陈酿（当前 {} 瓶）",
                def.name, def.era2_vintage_cost, available_era2_vintages
            ));
        }
        Ok((
            def.name.clone(),
            def.cost_town_coins,
            def.era2_vintage_cost,
            def.duration_secs,
            def.morale_bonus,
        ))
    }

    /// Activates a tavern event and returns an attracted high-tier trait ID.
    pub fn activate_tavern_event(
        &mut self,
        event_id: &str,
        name: String,
        vintages_spent: u64,
        duration_secs: u32,
        morale_bonus: f64,
    ) -> String {
        self.era2_vintages_consumed += vintages_spent;
        self.wanderers_attracted += 1;
        self.active_event = Some(ActiveTavernEvent {
            event_id: event_id.to_string(),
            name,
            remaining_secs: duration_secs as f64,
            morale_bonus,
        });
        if self.wanderers_attracted.is_multiple_of(3) {
            "trait_07".to_string() // gold trait
        } else {
            "trait_03".to_string() // purple trait
        }
    }

    pub fn select_tonic(&mut self, tonic_id: &str) -> Result<String, String> {
        let def = market_tavern_clinic_catalog()
            .tonics
            .iter()
            .find(|t| t.id == tonic_id)
            .ok_or_else(|| format!("未知草药汤剂：{tonic_id}"))?;
        self.selected_tonic_id = Some(def.id.clone());
        self.tonic_progress_secs = 0.0;
        Ok(def.name.clone())
    }

    pub fn consume_battle_heal(&mut self) -> bool {
        if self.battle_heal_charges > 0 {
            self.battle_heal_charges -= 1;
            true
        } else {
            false
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt_secs: f64,
        housing_level: u32,
        chefs: u32,
        servers: u32,
        herbalists: u32,
        era2_dish_variety: usize,
        pleasure_boat_morale: f64,
        speed_mult: f64,
    ) {
        if dt_secs <= 0.0 {
            return;
        }
        if let Some(ev) = &mut self.active_event {
            ev.remaining_secs -= dt_secs;
            if ev.remaining_secs <= 0.0 {
                self.active_event = None;
            }
        }
        self.cold_immune_secs = (self.cold_immune_secs - dt_secs).max(0.0);
        self.injury_immune_secs = (self.injury_immune_secs - dt_secs).max(0.0);
        self.epidemic_immune_secs = (self.epidemic_immune_secs - dt_secs).max(0.0);

        self.diet_score =
            (85.0 + (chefs as f64) * 5.0 + (era2_dish_variety.min(12) as f64) * 2.5).min(200.0);
        self.hygiene_score =
            (85.0 + (housing_level as f64) * 8.0 + (herbalists as f64) * 4.0).min(200.0);
        let event_pct = self
            .active_event
            .as_ref()
            .map(|e| e.morale_bonus * 100.0)
            .unwrap_or(0.0);
        self.entertainment_score =
            (80.0 + (servers as f64) * 6.0 + event_pct + pleasure_boat_morale * 100.0).min(200.0);

        self.morale_pct =
            ((self.diet_score + self.hygiene_score + self.entertainment_score) / 3.0)
                .clamp(50.0, 200.0);
        if self.morale_pct > self.peak_morale_pct {
            self.peak_morale_pct = self.morale_pct;
        }

        if herbalists > 0 {
            if let Some(tid) = self.selected_tonic_id.clone() {
                if let Some(def) = market_tavern_clinic_catalog()
                    .tonics
                    .iter()
                    .find(|t| t.id == tid)
                {
                    let cycle = (def.duration_secs as f64).max(1.0);
                    let worker_mult = 1.0 + (herbalists as f64) * 0.25;
                    self.tonic_progress_secs += dt_secs * worker_mult * speed_mult.max(0.1);
                    let batches = (self.tonic_progress_secs / cycle).floor() as u64;
                    if batches > 0 {
                        self.tonic_progress_secs -= (batches as f64) * cycle;
                        self.total_tonics_brewed += batches;
                        *self.tonic_stock.entry(tid).or_insert(0) += batches;
                        match def.effect_type.as_str() {
                            "cold_immune" => self.cold_immune_secs = 3_600.0,
                            "injury_immune" => self.injury_immune_secs = 3_600.0,
                            "epidemic_immune" => self.epidemic_immune_secs = 3_600.0,
                            "battle_heal" => self.battle_heal_charges += batches,
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    pub fn panel_dto(&self) -> Era3CivicPanelDto {
        let cat = market_tavern_clinic_catalog();
        let tavern_events = cat
            .tavern_events
            .iter()
            .map(|e| Era3TavernEventViewDto {
                id: e.id.clone(),
                name: e.name.clone(),
                duration_secs: e.duration_secs,
                morale_bonus: e.morale_bonus,
                era2_vintage_cost: e.era2_vintage_cost,
                cost_town_coins: e.cost_town_coins,
            })
            .collect();
        let tonics = cat
            .tonics
            .iter()
            .map(|t| Era3TonicViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                duration_secs: t.duration_secs,
                effect_type: t.effect_type.clone(),
                cost_town_coins: t.cost_town_coins,
            })
            .collect();
        Era3CivicPanelDto {
            diet_score: self.diet_score,
            hygiene_score: self.hygiene_score,
            entertainment_score: self.entertainment_score,
            morale_pct: self.morale_pct,
            peak_morale_pct: self.peak_morale_pct,
            morale_output_multiplier: self.morale_output_multiplier(),
            active_event: self.active_event.clone(),
            era2_vintages_consumed: self.era2_vintages_consumed,
            wanderers_attracted: self.wanderers_attracted,
            selected_tonic_id: self.selected_tonic_id.clone(),
            total_tonics_brewed: self.total_tonics_brewed,
            cold_immune_secs: self.cold_immune_secs.ceil() as u32,
            injury_immune_secs: self.injury_immune_secs.ceil() as u32,
            epidemic_immune_secs: self.epidemic_immune_secs.ceil() as u32,
            battle_heal_charges: self.battle_heal_charges,
            tavern_events,
            tonics,
        }
    }
}
