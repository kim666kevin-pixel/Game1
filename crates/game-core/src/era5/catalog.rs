use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5SpecialtyDef {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub base_price_pounds: f64,
    pub rate_per_min: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5ProvinceDef {
    pub id: String,
    pub name: String,
    pub climate: String,
    pub unlock_gate_key: String,
    pub unlock_gate_desc: String,
    pub open_cost_pounds: f64,
    pub tier_base_cost_pounds: f64,
    pub population_per_tier: u32,
    pub base_pounds_per_sec: f64,
    pub research_bonus_pct: u32,
    pub debuff_id: String,
    pub debuff_name: String,
    pub debuff_penalty_pct: u32,
    pub counter_facility_id: String,
    pub counter_facility_name: String,
    pub counter_facility_cost_pounds: f64,
    pub specialties: Vec<E5SpecialtyDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5RailwayDef {
    pub id: String,
    pub name: String,
    pub from_province: String,
    pub to_province: String,
    pub cost_pounds: f64,
    pub workforce_req: u32,
    pub throughput_bonus_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5TrainTypeDef {
    pub id: String,
    pub name: String,
    pub cost_pounds: f64,
    pub bonus_key: String,
    pub bonus_val: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5ProfessionDef {
    pub id: String,
    pub name: String,
    pub group: String,
    pub tab_id: String,
    pub default_cap: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5WorkforcePresetDef {
    pub id: String,
    pub name: String,
    pub weights: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5ProvincesRailwaysCatalog {
    pub provinces: Vec<E5ProvinceDef>,
    pub railways: Vec<E5RailwayDef>,
    pub train_types: Vec<E5TrainTypeDef>,
    pub imperial_professions: Vec<E5ProfessionDef>,
    pub workforce_presets: Vec<E5WorkforcePresetDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5FuturesContractDef {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub base_price: f64,
    pub volatility: f64,
    pub margin_rate: f64,
    pub max_leverage: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5IndustryRecipeDef {
    pub id: String,
    pub name: String,
    pub line: String,
    pub duration_secs: u64,
    pub cost_pounds: f64,
    pub output_good_id: String,
    pub output_value_pounds: f64,
    pub tier: u8,
    #[serde(default)]
    pub era1_farm_mult: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5FuturesIndustryCatalog {
    pub futures_contracts: Vec<E5FuturesContractDef>,
    pub petrochemical_recipes: Vec<E5IndustryRecipeDef>,
    pub rare_metal_recipes: Vec<E5IndustryRecipeDef>,
    pub ordnance_recipes: Vec<E5IndustryRecipeDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5RegimeDef {
    pub id: String,
    pub name: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5PolicyDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub soft_power_cost: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5NotableDef {
    pub id: String,
    pub name: String,
    pub ministry: String,
    pub hire_cost_pounds: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5CabinetSynergyDef {
    pub id: String,
    pub name: String,
    pub required_notables: Vec<String>,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5NeighborDef {
    pub id: String,
    pub name: String,
    pub specialty_future_id: String,
    pub assimilation_soft_power: f64,
    pub tribute_pounds_per_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5SpyMissionDef {
    pub id: String,
    pub name: String,
    pub duration_secs: u64,
    pub cost_pounds: f64,
    pub effect_key: String,
    pub risk_pct: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5MuseumWingDef {
    pub id: String,
    pub name: String,
    pub source_era: String,
    pub soft_power_per_item: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5CabinetDiplomacyCatalog {
    pub regimes: Vec<E5RegimeDef>,
    pub policies: Vec<E5PolicyDef>,
    pub notables: Vec<E5NotableDef>,
    pub cabinet_synergies: Vec<E5CabinetSynergyDef>,
    pub neighbors: Vec<E5NeighborDef>,
    pub spy_missions: Vec<E5SpyMissionDef>,
    pub museum_wings: Vec<E5MuseumWingDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5ShipDef {
    pub id: String,
    pub name: String,
    pub cost_pounds: f64,
    pub speed: f64,
    pub cargo: u32,
    pub power: u32,
    pub workforce_req: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5SeaDef {
    pub id: String,
    pub name: String,
    pub duration_secs: u64,
    pub min_power: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5IslandDef {
    pub id: String,
    pub name: String,
    pub sea_id: String,
    pub reward_pounds: f64,
    pub relic_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5ArmyUnitDef {
    pub id: String,
    pub name: String,
    pub cost_pounds: f64,
    pub attack: u32,
    pub defense: u32,
    pub workforce_req: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5FrontierTheaterDef {
    pub theater_id: u32,
    pub name: String,
    pub start_stage: u32,
    pub end_stage: u32,
    pub boss_name: String,
    pub recommended_power: u64,
    pub reward_pounds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5VoyageFrontierCatalog {
    pub ships: Vec<E5ShipDef>,
    pub seas: Vec<E5SeaDef>,
    pub islands: Vec<E5IslandDef>,
    pub army_units: Vec<E5ArmyUnitDef>,
    pub frontier_theaters: Vec<E5FrontierTheaterDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5MegaprojectDef {
    pub id: String,
    pub name: String,
    pub stages: u8,
    pub stage_cost_pounds: f64,
    pub stage_duration_secs: u64,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5WonderDef {
    pub id: String,
    pub name: String,
    pub stages: u8,
    pub stage_cost_pounds: f64,
    pub stage_duration_secs: u64,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5GovernorTemplateDef {
    pub id: String,
    pub name: String,
    pub focus_key: String,
    pub output_bonus_pct: u32,
    pub research_bonus_pct: u32,
    pub disaster_guard_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5WondersGovernorsCatalog {
    pub megaprojects: Vec<E5MegaprojectDef>,
    pub wonders: Vec<E5WonderDef>,
    pub governor_templates: Vec<E5GovernorTemplateDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5TechDef {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    #[serde(default)]
    pub prereq_id: Option<String>,
    pub cost_research: f64,
    pub cost_culture: f64,
    pub cost_pounds: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5NamedDef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5MilestoneDef {
    pub id: String,
    pub category: String,
    pub name: String,
    pub target_value: f64,
    pub reward_pounds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5CompendiumDef {
    pub id: String,
    pub category: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5TrialDef {
    pub id: String,
    pub name: String,
    pub reward_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E5TechCompendiumCatalog {
    pub techs: Vec<E5TechDef>,
    pub inspirations: Vec<E5NamedDef>,
    pub milestones: Vec<E5MilestoneDef>,
    pub clues: Vec<E5NamedDef>,
    pub compendium: Vec<E5CompendiumDef>,
    pub trials: Vec<E5TrialDef>,
}

pub fn provinces_railways_catalog() -> &'static E5ProvincesRailwaysCatalog {
    static CACHE: OnceLock<E5ProvincesRailwaysCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e5_provinces_railways.json"
        ))
        .expect("invalid e5_provinces_railways.json")
    })
}

pub fn futures_industry_catalog() -> &'static E5FuturesIndustryCatalog {
    static CACHE: OnceLock<E5FuturesIndustryCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e5_futures_industry.json"
        ))
        .expect("invalid e5_futures_industry.json")
    })
}

pub fn cabinet_diplomacy_catalog() -> &'static E5CabinetDiplomacyCatalog {
    static CACHE: OnceLock<E5CabinetDiplomacyCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e5_cabinet_diplomacy.json"
        ))
        .expect("invalid e5_cabinet_diplomacy.json")
    })
}

pub fn voyage_frontier_catalog() -> &'static E5VoyageFrontierCatalog {
    static CACHE: OnceLock<E5VoyageFrontierCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e5_voyage_frontier.json"
        ))
        .expect("invalid e5_voyage_frontier.json")
    })
}

pub fn wonders_governors_catalog() -> &'static E5WondersGovernorsCatalog {
    static CACHE: OnceLock<E5WondersGovernorsCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e5_wonders_governors.json"
        ))
        .expect("invalid e5_wonders_governors.json")
    })
}

pub fn tech_compendium_catalog() -> &'static E5TechCompendiumCatalog {
    static CACHE: OnceLock<E5TechCompendiumCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e5_tech_compendium.json"
        ))
        .expect("invalid e5_tech_compendium.json")
    })
}
