use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3HousingTierDef {
    pub level: u32,
    pub name: String,
    pub capacity: u32,
    pub cost_town_coins: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3ProfessionDef {
    pub id: String,
    pub name: String,
    pub group: String,
    pub tab_id: String,
    pub default_cap: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3PresetDef {
    pub id: String,
    pub name: String,
    pub weights: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3TraitDef {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub effect_key: String,
    pub bonus_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3ElderDef {
    pub id: String,
    pub name: String,
    pub tab_id: String,
    pub workforce_cost: u32,
    pub max_rank: u8,
    pub synergy_group: String,
    pub effect_key: String,
    pub base_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3ElderSynergyDef {
    pub id: String,
    pub name: String,
    pub required_group: String,
    pub min_stationed: usize,
    pub bonus_key: String,
    pub bonus_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3PopulationEldersCatalog {
    pub housing_tiers: Vec<E3HousingTierDef>,
    pub professions: Vec<E3ProfessionDef>,
    pub presets: Vec<E3PresetDef>,
    pub traits: Vec<E3TraitDef>,
    pub elders: Vec<E3ElderDef>,
    pub elder_synergies: Vec<E3ElderSynergyDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MapResourceDef {
    pub id: String,
    pub name: String,
    pub base_price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MapDef {
    pub id: String,
    pub name: String,
    pub unlock_gate: String,
    pub open_cost_town_coins: f64,
    pub cycle_secs: u32,
    pub clue_drop_id: String,
    pub resources: Vec<E3MapResourceDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3ShipDef {
    pub id: String,
    pub name: String,
    pub cost_town_coins: f64,
    pub crew_needed: u32,
    pub morale_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3RouteDef {
    pub id: String,
    pub name: String,
    pub map_id: String,
    pub required_ship_id: String,
    pub loss_reduction: f64,
    pub crew_needed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3RiverFishDef {
    pub id: String,
    pub name: String,
    pub rarity: String,
    pub base_price: f64,
    pub is_antique: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3WildernessShippingCatalog {
    pub maps: Vec<E3MapDef>,
    pub ships: Vec<E3ShipDef>,
    pub routes: Vec<E3RouteDef>,
    pub river_fish: Vec<E3RiverFishDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3RecipeDef {
    pub id: String,
    pub workshop_id: String,
    pub name: String,
    pub cycle_secs: u32,
    pub base_value: f64,
    pub equip_tier: u8,
    pub feeds_era2_cellar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3HydroFacilityDef {
    pub id: String,
    pub name: String,
    pub kw_output: u32,
    pub kw_demand: u32,
    pub cost_town_coins: f64,
    pub is_dam: bool,
    pub is_flywheel: bool,
    pub default_priority: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MetallurgyHydroCatalog {
    pub recipes: Vec<E3RecipeDef>,
    pub hydro_facilities: Vec<E3HydroFacilityDef>,
    pub seasonal_hydro_multipliers: HashMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MerchantDef {
    pub id: String,
    pub name: String,
    pub unlock_tier: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MysteryBoxDef {
    pub id: String,
    pub name: String,
    pub cost_town_coins: f64,
    pub unlock_tier: u8,
    pub clue_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3TavernEventDef {
    pub id: String,
    pub name: String,
    pub duration_secs: u32,
    pub morale_bonus: f64,
    pub era2_vintage_cost: u64,
    pub cost_town_coins: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3TonicDef {
    pub id: String,
    pub name: String,
    pub duration_secs: u32,
    pub effect_type: String,
    pub cost_town_coins: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MarketTavernClinicCatalog {
    pub merchants: Vec<E3MerchantDef>,
    pub mystery_boxes: Vec<E3MysteryBoxDef>,
    pub tavern_events: Vec<E3TavernEventDef>,
    pub tonics: Vec<E3TonicDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3AcademyTierDef {
    pub level: u8,
    pub name: String,
    pub cost_town_coins: f64,
    pub min_pop: u32,
    pub rate_mult: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3ResearchTopicDef {
    pub id: String,
    pub name: String,
    pub duration_secs: u32,
    pub science_reward: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3RelicSetDef {
    pub id: String,
    pub name: String,
    pub bonus_key: String,
    pub set_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3RelicDef {
    pub id: String,
    pub set_id: String,
    pub name: String,
    pub fragments_needed: u32,
    pub repair_secs: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3PolicyDef {
    pub id: String,
    pub name: String,
    pub positive_key: String,
    pub positive_val: f64,
    pub negative_key: String,
    pub negative_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3FestivalDef {
    pub id: String,
    pub name: String,
    pub season: String,
    pub duration_secs: u32,
    pub cost_town_coins: f64,
    pub multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3MilitiaUnitDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub base_hp: f64,
    pub base_atk: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3CombatStageDef {
    pub stage: u32,
    pub zone: String,
    pub enemy_power: f64,
    pub reward_town_coins: f64,
    pub milestone_reward: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3ScienceArchaeologyMilitiaCatalog {
    pub academy_tiers: Vec<E3AcademyTierDef>,
    pub research_topics: Vec<E3ResearchTopicDef>,
    pub relic_sets: Vec<E3RelicSetDef>,
    pub relics: Vec<E3RelicDef>,
    pub policies: Vec<E3PolicyDef>,
    pub festivals: Vec<E3FestivalDef>,
    pub militia_units: Vec<E3MilitiaUnitDef>,
    pub combat_stages: Vec<E3CombatStageDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3AutomationRuleDef {
    pub id: String,
    pub group: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3TechDef {
    pub id: String,
    pub branch: String,
    pub name: String,
    pub science_cost: f64,
    pub town_coins_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3NamedDef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3CompendiumDef {
    pub id: String,
    pub category: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3TrialDef {
    pub id: String,
    pub name: String,
    pub reward_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E3AutomationTechCompendiumCatalog {
    pub automation_rules: Vec<E3AutomationRuleDef>,
    pub techs: Vec<E3TechDef>,
    pub inspirations: Vec<E3NamedDef>,
    pub milestones: Vec<E3NamedDef>,
    pub clues: Vec<E3NamedDef>,
    pub compendium: Vec<E3CompendiumDef>,
    pub trials: Vec<E3TrialDef>,
}

pub fn population_elders_catalog() -> &'static E3PopulationEldersCatalog {
    static CACHE: OnceLock<E3PopulationEldersCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e3_population_elders.json"
        ))
        .expect("invalid e3_population_elders.json")
    })
}

pub fn wilderness_shipping_catalog() -> &'static E3WildernessShippingCatalog {
    static CACHE: OnceLock<E3WildernessShippingCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e3_wilderness_shipping.json"
        ))
        .expect("invalid e3_wilderness_shipping.json")
    })
}

pub fn metallurgy_hydro_catalog() -> &'static E3MetallurgyHydroCatalog {
    static CACHE: OnceLock<E3MetallurgyHydroCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e3_metallurgy_hydro.json"
        ))
        .expect("invalid e3_metallurgy_hydro.json")
    })
}

pub fn market_tavern_clinic_catalog() -> &'static E3MarketTavernClinicCatalog {
    static CACHE: OnceLock<E3MarketTavernClinicCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e3_market_tavern_clinic.json"
        ))
        .expect("invalid e3_market_tavern_clinic.json")
    })
}

pub fn science_archaeology_militia_catalog() -> &'static E3ScienceArchaeologyMilitiaCatalog {
    static CACHE: OnceLock<E3ScienceArchaeologyMilitiaCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e3_science_archaeology_militia.json"
        ))
        .expect("invalid e3_science_archaeology_militia.json")
    })
}

pub fn automation_tech_compendium_catalog() -> &'static E3AutomationTechCompendiumCatalog {
    static CACHE: OnceLock<E3AutomationTechCompendiumCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e3_automation_tech_compendium.json"
        ))
        .expect("invalid e3_automation_tech_compendium.json")
    })
}
