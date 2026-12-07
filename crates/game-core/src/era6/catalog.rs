use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6PowerPlantDef {
    pub id: String,
    pub name: String,
    pub stage: String,
    pub base_cost_credits: f64,
    pub cost_growth: f64,
    pub mw_per_unit: f64,
    pub carbon_per_unit: f64,
    pub workforce_req: u32,
    #[serde(default)]
    pub requires_tech: Option<String>,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6EcologyParams {
    pub base_demand_mw: f64,
    pub demand_per_compute_tier_mw: f64,
    pub demand_per_factory_upgrade_mw: f64,
    pub superconduct_redundancy_threshold_pct: f64,
    pub superconduct_speed_bonus_pct: f64,
    pub carbon_capture_base_cost_credits: f64,
    pub carbon_capture_cost_growth: f64,
    pub carbon_capture_absorption_per_tower: f64,
    pub era1_orchard_carbon_sink_per_unit: f64,
    pub zero_carbon_utopia_duration_secs: f64,
    pub zero_carbon_utopia_mult: f64,
    pub tokamak_tech_id: String,
    pub min_carbon_capture_towers_for_utopia: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ComputeCenterDef {
    pub tier: u8,
    pub id: String,
    pub name: String,
    pub upgrade_cost_credits: f64,
    pub base_flops_per_sec: f64,
    pub max_threads: u32,
    pub script_slots: u32,
    pub requires_redundancy_pct: f64,
    #[serde(default)]
    pub requires_tech: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ScriptSpec {
    pub base_slots: u32,
    pub tier2_slots: u32,
    pub tier3_slots: u32,
    pub max_slots: u32,
    pub poll_interval_secs: f64,
    pub supports_nested_subroutines: bool,
    pub ai_optimizer_unlock_compute_tier: u8,
    pub ai_optimizer_flops_threshold: f64,
    pub ai_optimizer_bonus_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ProfessionDef {
    pub id: String,
    pub name: String,
    pub group: String,
    pub tab_id: String,
    pub default_cap: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6WorkforcePresetDef {
    pub id: String,
    pub name: String,
    pub weights: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6GridComputeEcologyCatalog {
    pub power_plants: Vec<E6PowerPlantDef>,
    pub ecology_params: E6EcologyParams,
    pub compute_centers: Vec<E6ComputeCenterDef>,
    pub script_spec: E6ScriptSpec,
    pub professions: Vec<E6ProfessionDef>,
    pub workforce_presets: Vec<E6WorkforcePresetDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6GeneNodeDef {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub tier: u8,
    #[serde(default)]
    pub prereq_id: Option<String>,
    pub cost_genes: u64,
    pub max_level: u32,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6DoctrineDef {
    pub id: String,
    pub name: String,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ChallengeDef {
    pub id: String,
    pub name: String,
    pub rule_key: String,
    pub rule_desc: String,
    pub max_stars: u8,
    pub reward_key: String,
    pub reward_per_star: f64,
    pub reward_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6TimelineSpecDef {
    pub slot: u8,
    pub name: String,
    pub unlock_gate: String,
    pub flops_cost_per_sec: f64,
    pub gene_cost: u64,
    pub essence_return_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6PrestigeChallengesTimelinesCatalog {
    pub gene_tree: Vec<E6GeneNodeDef>,
    pub civilization_doctrines: Vec<E6DoctrineDef>,
    pub challenges: Vec<E6ChallengeDef>,
    pub timelines_spec: Vec<E6TimelineSpecDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6VerticalFarmSpec {
    pub max_layers: u32,
    pub base_cost_credits: f64,
    pub cost_growth: f64,
    pub milestone_interval: u32,
    pub base_credits_per_layer_sec: f64,
    pub tier_exponential_mult_per_10_layers: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6SuperCropDef {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub fusion_secs: u64,
    pub min_affixes: u8,
    pub max_affixes: u8,
    pub base_value_credits: f64,
    pub era2_bonus_mult: f64,
    pub carbon_sink_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6GeneAffixDef {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub mult_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6FrontierMatrixDef {
    pub id: String,
    pub name: String,
    pub bonus_key: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6FrontierTopicDef {
    pub id: String,
    pub matrix_id: String,
    pub name: String,
    pub tier: u8,
    pub duration_secs: u64,
    pub cost_credits: f64,
    pub cost_research: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6VerticalFarmsFrontierCatalog {
    pub vertical_farm_spec: E6VerticalFarmSpec,
    pub super_crops: Vec<E6SuperCropDef>,
    pub gene_affixes: Vec<E6GeneAffixDef>,
    pub frontier_matrices: Vec<E6FrontierMatrixDef>,
    pub frontier_topics: Vec<E6FrontierTopicDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6CentralBankSpec {
    pub min_rate_pct: f64,
    pub max_rate_pct: f64,
    pub default_rate_pct: f64,
    pub step_pct: f64,
    pub low_rate_build_speed_bonus_per_pct: f64,
    pub high_rate_treasury_compound_per_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6DerivativeDef {
    pub id: String,
    pub name: String,
    pub base_price: f64,
    pub volatility: f64,
    pub max_leverage: u8,
    pub cycle_affinity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6EconomicCycleDef {
    pub id: String,
    pub name: String,
    pub duration_secs: u64,
    pub drift_pct: f64,
    pub build_speed_mult: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6CovenantDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub soft_power_cost: f64,
    pub credits_cost: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6DefenseUnitDef {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub cost_credits: f64,
    pub attack: u64,
    pub defense: u64,
    pub workforce_req: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ExpeditionZoneDef {
    pub zone_id: u32,
    pub name: String,
    pub start_stage: u32,
    pub end_stage: u32,
    pub recommended_power: u64,
    pub drop_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6ExpeditionStageDef {
    pub stage: u32,
    pub zone_id: u32,
    pub name: String,
    pub required_power: u64,
    pub reward_credits: f64,
    pub drops_multiverse_coords: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6CentralBankCouncilForcesCatalog {
    pub central_bank_spec: E6CentralBankSpec,
    pub derivatives: Vec<E6DerivativeDef>,
    pub economic_cycles: Vec<E6EconomicCycleDef>,
    pub covenant_base_slots: u8,
    pub covenant_expanded_slots: u8,
    pub global_covenants: Vec<E6CovenantDef>,
    pub defense_units: Vec<E6DefenseUnitDef>,
    pub expedition_zones: Vec<E6ExpeditionZoneDef>,
    pub expedition_stages: Vec<E6ExpeditionStageDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6WonderDef {
    pub id: String,
    pub name: String,
    pub tier_group: String,
    pub stages: u8,
    pub stage_cost_credits: f64,
    pub stage_duration_secs: u64,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6SparkTowerDef {
    pub id: String,
    pub name: String,
    pub stages: u8,
    pub stage_cost_credits: f64,
    pub stage_duration_secs: u64,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6MultiverseCoordDef {
    pub id: String,
    pub name: String,
    pub signal_count_req: u32,
    pub decode_pulse_cost: f64,
    pub expansion_tag: String,
    pub preview_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6WondersGatewayCatalog {
    pub wonders: Vec<E6WonderDef>,
    pub spark_tower: E6SparkTowerDef,
    pub multiverse_gateway: Vec<E6MultiverseCoordDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6TechDef {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    #[serde(default)]
    pub prereq_id: Option<String>,
    pub cost_research: f64,
    pub cost_culture: f64,
    pub cost_flops: f64,
    pub cost_credits: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6NamedDef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6MilestoneDef {
    pub id: String,
    pub category: String,
    pub name: String,
    pub target_value: f64,
    pub reward_credits: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6CompendiumDef {
    pub id: String,
    pub category: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6TrialDef {
    pub id: String,
    pub name: String,
    pub reward_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E6TechCompendiumCatalog {
    pub techs: Vec<E6TechDef>,
    pub inspirations: Vec<E6NamedDef>,
    pub milestones: Vec<E6MilestoneDef>,
    pub clues: Vec<E6NamedDef>,
    pub compendium: Vec<E6CompendiumDef>,
    pub trials: Vec<E6TrialDef>,
}

pub fn grid_compute_ecology_catalog() -> &'static E6GridComputeEcologyCatalog {
    static CACHE: OnceLock<E6GridComputeEcologyCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e6_grid_compute_ecology.json"
        ))
        .expect("invalid e6_grid_compute_ecology.json")
    })
}

pub fn prestige_challenges_timelines_catalog() -> &'static E6PrestigeChallengesTimelinesCatalog {
    static CACHE: OnceLock<E6PrestigeChallengesTimelinesCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e6_prestige_challenges_timelines.json"
        ))
        .expect("invalid e6_prestige_challenges_timelines.json")
    })
}

pub fn vertical_farms_frontier_catalog() -> &'static E6VerticalFarmsFrontierCatalog {
    static CACHE: OnceLock<E6VerticalFarmsFrontierCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e6_vertical_farms_frontier_sci.json"
        ))
        .expect("invalid e6_vertical_farms_frontier_sci.json")
    })
}

pub fn central_bank_council_forces_catalog() -> &'static E6CentralBankCouncilForcesCatalog {
    static CACHE: OnceLock<E6CentralBankCouncilForcesCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e6_central_bank_council_forces.json"
        ))
        .expect("invalid e6_central_bank_council_forces.json")
    })
}

pub fn wonders_gateway_catalog() -> &'static E6WondersGatewayCatalog {
    static CACHE: OnceLock<E6WondersGatewayCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../configs/e6_wonders_gateway.json"))
            .expect("invalid e6_wonders_gateway.json")
    })
}

pub fn tech_compendium_catalog() -> &'static E6TechCompendiumCatalog {
    static CACHE: OnceLock<E6TechCompendiumCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../configs/e6_tech_compendium.json"))
            .expect("invalid e6_tech_compendium.json")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_era6_catalogs_load_and_meet_design_capacities() {
        let g = grid_compute_ecology_catalog();
        assert_eq!(g.power_plants.len(), 12);
        assert_eq!(g.compute_centers.len(), 4);
        assert_eq!(g.script_spec.max_slots, 36);
        assert_eq!(g.professions.len(), 7);
        assert_eq!(g.workforce_presets.len(), 4);

        let p = prestige_challenges_timelines_catalog();
        assert_eq!(p.gene_tree.len(), 60);
        assert_eq!(p.civilization_doctrines.len(), 8);
        assert_eq!(p.challenges.len(), 6);
        assert_eq!(p.timelines_spec.len(), 4);

        let v = vertical_farms_frontier_catalog();
        assert_eq!(v.vertical_farm_spec.max_layers, 100);
        assert_eq!(v.super_crops.len(), 30);
        assert_eq!(v.frontier_matrices.len(), 4);
        assert!(v.frontier_topics.len() >= 60);

        let c = central_bank_council_forces_catalog();
        assert_eq!(c.derivatives.len(), 8);
        assert_eq!(c.economic_cycles.len(), 12);
        assert_eq!(c.global_covenants.len(), 60);
        assert_eq!(c.defense_units.len(), 16);
        assert_eq!(c.expedition_zones.len(), 15);
        assert_eq!(c.expedition_stages.len(), 150);
        assert!(c.expedition_stages[149].drops_multiverse_coords);

        let w = wonders_gateway_catalog();
        assert_eq!(w.wonders.len(), 6);
        assert_eq!(w.spark_tower.stages, 12);
        assert_eq!(w.multiverse_gateway.len(), 4);

        let t = tech_compendium_catalog();
        assert_eq!(t.techs.len(), 260);
        assert_eq!(t.inspirations.len(), 40);
        assert_eq!(t.milestones.len(), 240);
        assert_eq!(t.clues.len(), 5);
        assert!(t.compendium.len() >= 800);
        assert_eq!(t.trials.len(), 3);
        assert!(t.techs.iter().any(|tech| tech.id == "e6_tokamak_confinement"));
    }
}
