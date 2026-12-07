use serde::{Deserialize, Serialize};

use super::catalog::scripting_prestige_catalog;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PrestigeState {
    pub reincarnation_count: u64,
    pub total_legacy_points_earned: f64,
    pub unlocked_blueprint_ids: Vec<String>,
    pub active_terrain_id: Option<String>,
    pub completed_terrain_badges: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4BlueprintNodeDto {
    pub id: String,
    pub school: String,
    pub tier: u8,
    pub name: String,
    pub cost_legacy_points: f64,
    pub effect_key: String,
    pub effect_value: f64,
    pub unlocked: bool,
    pub can_unlock: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4TerrainDto {
    pub id: String,
    pub name: String,
    pub bonus_summary: String,
    pub effect_key: String,
    pub effect_value: f64,
    pub active: bool,
    pub badge_earned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4PrestigePanelDto {
    pub reincarnation_count: u64,
    pub current_legacy_points: f64,
    pub total_legacy_points_earned: f64,
    pub preview_legacy_points: f64,
    pub can_reincarnate: bool,
    pub active_terrain_id: Option<String>,
    pub completed_badges_count: usize,
    pub all_terrains_mastered: bool,
    pub unlocked_blueprints_count: usize,
    pub blueprints: Vec<Era4BlueprintNodeDto>,
    pub terrains: Vec<Era4TerrainDto>,
}

impl PrestigeState {
    pub fn preview_legacy_points(
        &self,
        era4_earned_gold: f64,
        pop: u32,
        techs_count: usize,
        expedition_stage: u32,
    ) -> f64 {
        let threshold = if self.reincarnation_count == 0 {
            200_000.0
        } else {
            50_000.0
        };
        if era4_earned_gold < threshold {
            return 0.0;
        }
        let base = (era4_earned_gold / 10_000.0).sqrt();
        let pop_factor = 1.0 + (pop as f64) / 2_000.0;
        let prog_factor =
            1.0 + (techs_count as f64) * 0.02 + (expedition_stage as f64) * 0.015;
        (base * pop_factor * prog_factor).floor().max(10.0)
    }

    pub fn is_node_unlocked(&self, node_id: &str) -> bool {
        self.unlocked_blueprint_ids.iter().any(|id| id == node_id)
    }

    pub fn can_unlock_node(&self, node_id: &str, legacy_points: f64) -> bool {
        if self.is_node_unlocked(node_id) {
            return false;
        }
        let cat = scripting_prestige_catalog();
        let Some(def) = cat.blueprint_nodes.iter().find(|n| n.id == node_id) else {
            return false;
        };
        if legacy_points + 1e-6 < def.cost_legacy_points {
            return false;
        }
        if def.tier <= 1 {
            return true;
        }
        cat.blueprint_nodes
            .iter()
            .find(|n| n.school == def.school && n.tier == def.tier - 1)
            .is_some_and(|prev| self.is_node_unlocked(&prev.id))
    }

    pub fn unlock_blueprint_node(
        &mut self,
        node_id: &str,
        legacy_points: &mut f64,
    ) -> Result<String, String> {
        let cat = scripting_prestige_catalog();
        let def = cat
            .blueprint_nodes
            .iter()
            .find(|n| n.id == node_id)
            .ok_or_else(|| format!("未知传承蓝图节点：{node_id}"))?;
        if self.is_node_unlocked(node_id) {
            return Err(format!("蓝图节点「{}」已点亮", def.name));
        }
        if def.tier > 1 {
            let prev_unlocked = cat
                .blueprint_nodes
                .iter()
                .find(|n| n.school == def.school && n.tier == def.tier - 1)
                .is_some_and(|prev| self.is_node_unlocked(&prev.id));
            if !prev_unlocked {
                return Err(format!("请先点亮「{}」的前置节点", def.name));
            }
        }
        if *legacy_points + 1e-6 < def.cost_legacy_points {
            return Err(format!(
                "传承蓝图点不足，点亮「{}」需要 {:.0} 点",
                def.name, def.cost_legacy_points
            ));
        }
        *legacy_points = (*legacy_points - def.cost_legacy_points).max(0.0);
        self.unlocked_blueprint_ids.push(def.id.clone());
        Ok(def.name.clone())
    }

    pub fn blueprint_bonus(&self, effect_key: &str) -> f64 {
        let cat = scripting_prestige_catalog();
        self.unlocked_blueprint_ids
            .iter()
            .filter_map(|id| cat.blueprint_nodes.iter().find(|n| n.id == *id))
            .filter(|n| n.effect_key == effect_key)
            .map(|n| n.effect_value)
            .sum()
    }

    pub fn active_terrain_bonus(&self, effect_key: &str) -> f64 {
        let Some(tid) = self.active_terrain_id.as_deref() else {
            return 0.0;
        };
        scripting_prestige_catalog()
            .relocation_terrains
            .iter()
            .find(|t| t.id == tid && t.effect_key == effect_key)
            .map(|t| t.effect_value)
            .unwrap_or(0.0)
    }

    pub fn all_terrains_mastered(&self) -> bool {
        self.completed_terrain_badges.len() >= 6
    }

    pub fn record_reincarnation(
        &mut self,
        terrain_id: &str,
        gained_points: f64,
    ) -> Result<String, String> {
        let def = scripting_prestige_catalog()
            .relocation_terrains
            .iter()
            .find(|t| t.id == terrain_id)
            .ok_or_else(|| format!("未知迁都地形：{terrain_id}"))?;
        self.reincarnation_count += 1;
        self.total_legacy_points_earned += gained_points;
        self.active_terrain_id = Some(def.id.clone());
        if !self
            .completed_terrain_badges
            .iter()
            .any(|id| id == &def.id)
        {
            self.completed_terrain_badges.push(def.id.clone());
        }
        Ok(def.name.clone())
    }

    pub fn panel_dto(
        &self,
        current_legacy_points: f64,
        preview_points: f64,
    ) -> Era4PrestigePanelDto {
        let cat = scripting_prestige_catalog();
        let blueprints = cat
            .blueprint_nodes
            .iter()
            .map(|n| Era4BlueprintNodeDto {
                id: n.id.clone(),
                school: n.school.clone(),
                tier: n.tier,
                name: n.name.clone(),
                cost_legacy_points: n.cost_legacy_points,
                effect_key: n.effect_key.clone(),
                effect_value: n.effect_value,
                unlocked: self.is_node_unlocked(&n.id),
                can_unlock: self.can_unlock_node(&n.id, current_legacy_points),
            })
            .collect();

        let terrains = cat
            .relocation_terrains
            .iter()
            .map(|t| Era4TerrainDto {
                id: t.id.clone(),
                name: t.name.clone(),
                bonus_summary: t.bonus_summary.clone(),
                effect_key: t.effect_key.clone(),
                effect_value: t.effect_value,
                active: self.active_terrain_id.as_deref() == Some(t.id.as_str()),
                badge_earned: self.completed_terrain_badges.iter().any(|id| id == &t.id),
            })
            .collect();

        Era4PrestigePanelDto {
            reincarnation_count: self.reincarnation_count,
            current_legacy_points,
            total_legacy_points_earned: self.total_legacy_points_earned,
            preview_legacy_points: preview_points,
            can_reincarnate: preview_points > 0.0,
            active_terrain_id: self.active_terrain_id.clone(),
            completed_badges_count: self.completed_terrain_badges.len(),
            all_terrains_mastered: self.all_terrains_mastered(),
            unlocked_blueprints_count: self.unlocked_blueprint_ids.len(),
            blueprints,
            terrains,
        }
    }
}
