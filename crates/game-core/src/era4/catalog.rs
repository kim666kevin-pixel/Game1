use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ZoneDef {
    pub id: String,
    pub name: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4BuildingDef {
    pub id: String,
    pub name: String,
    pub zone: String,
    pub grid_tier: u8,
    pub cost_guild_gold: f64,
    pub population_bonus: u32,
    pub land_value_base: f64,
    pub pollution: i32,
    pub tax_per_sec: f64,
    pub culture_per_sec: f64,
    pub is_park: bool,
    pub civic_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4SynergyRuleDef {
    pub id: String,
    pub name: String,
    pub source_tag: String,
    pub neighbor_tag: String,
    pub radius: u8,
    pub is_negative: bool,
    pub land_value_mult_delta: f64,
    pub output_mult_delta: f64,
    pub morale_penalty_pct: f64,
    pub mitigated_by_park: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CivicFacilityDef {
    pub id: String,
    pub name: String,
    pub cost_guild_gold: f64,
    pub pollution_reduce: i32,
    pub hygiene_gain: i32,
    pub order_gain: i32,
    pub night_offline_bonus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CouncilFactionDef {
    pub id: String,
    pub name: String,
    pub bonus_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CouncilLawDef {
    pub id: String,
    pub name: String,
    pub culture_cost: f64,
    pub faction_deltas: HashMap<String, i32>,
    pub bonus_key: String,
    pub bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ProfessionDef {
    pub id: String,
    pub name: String,
    pub group: String,
    pub tab_id: String,
    pub default_cap: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4WorkforcePresetDef {
    pub id: String,
    pub name: String,
    pub weights: HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4GridBuildingsCivicCatalog {
    pub zones: Vec<E4ZoneDef>,
    pub buildings: Vec<E4BuildingDef>,
    pub synergy_rules: Vec<E4SynergyRuleDef>,
    pub civic_facilities: Vec<E4CivicFacilityDef>,
    pub council_factions: Vec<E4CouncilFactionDef>,
    pub council_laws: Vec<E4CouncilLawDef>,
    pub citizen_professions: Vec<E4ProfessionDef>,
    pub workforce_presets: Vec<E4WorkforcePresetDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ScriptConditionDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub value_unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ScriptActionDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub cooldown_secs: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4BlueprintNodeDef {
    pub id: String,
    pub school: String,
    pub tier: u8,
    pub name: String,
    pub cost_legacy_points: f64,
    pub effect_key: String,
    pub effect_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4RelocationTerrainDef {
    pub id: String,
    pub name: String,
    pub bonus_summary: String,
    pub effect_key: String,
    pub effect_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ScriptingPrestigeCatalog {
    pub conditions: Vec<E4ScriptConditionDef>,
    pub actions: Vec<E4ScriptActionDef>,
    pub blueprint_nodes: Vec<E4BlueprintNodeDef>,
    pub relocation_terrains: Vec<E4RelocationTerrainDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4SteamFactoryDef {
    pub id: String,
    pub name: String,
    pub steam_bar_demand: u32,
    pub coal_per_batch: u32,
    pub cycle_secs: u32,
    pub base_value: f64,
    pub build_cost_guild_gold: f64,
    pub feeds_era1_farm_mult: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4BoilerTierDef {
    pub id: String,
    pub name: String,
    pub pressure_pct: u32,
    pub speed_mult: f64,
    pub coal_mult: f64,
    pub overpressure_risk: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4LuxuryRecipeDef {
    pub id: String,
    pub category: String,
    pub name: String,
    pub cycle_secs: u32,
    pub base_value: f64,
    pub morale_contribution: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4SteamLuxuryChainsCatalog {
    pub steam_factories: Vec<E4SteamFactoryDef>,
    pub boiler_tiers: Vec<E4BoilerTierDef>,
    pub luxury_recipes: Vec<E4LuxuryRecipeDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CityStateDef {
    pub id: String,
    pub name: String,
    pub exports: Vec<String>,
    pub imports: Vec<String>,
    pub base_travel_secs: u32,
    pub unlock_order: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CaravanDef {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub capacity: u32,
    pub speed_mult: f64,
    pub cost_guild_gold: f64,
    pub crew_needed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CityTechDef {
    pub id: String,
    pub city_id: String,
    pub name: String,
    pub required_affinity: u32,
    pub effect_key: String,
    pub effect_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4BankTierDef {
    pub id: String,
    pub name: String,
    pub lock_hours: u32,
    pub rate_mult: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4PublicationDef {
    pub id: String,
    pub name: String,
    pub culture_cost: f64,
    pub perm_bonus_key: String,
    pub perm_bonus_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4PublicOpinionDef {
    pub id: String,
    pub name: String,
    pub effect_key: String,
    pub effect_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4TradeBankPrintCatalog {
    pub city_states: Vec<E4CityStateDef>,
    pub caravans: Vec<E4CaravanDef>,
    pub city_techs: Vec<E4CityTechDef>,
    pub bank_tiers: Vec<E4BankTierDef>,
    pub publications: Vec<E4PublicationDef>,
    pub public_opinions: Vec<E4PublicOpinionDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4GuildDef {
    pub id: String,
    pub name: String,
    pub domain: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4MasterRecipeDef {
    pub id: String,
    pub guild_id: String,
    pub name: String,
    pub required_guild_level: u8,
    pub base_value: f64,
    pub cross_era_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4NotableDef {
    pub id: String,
    pub name: String,
    pub tab_id: String,
    pub workforce_cost: u32,
    pub max_level: u8,
    pub synergy_group: String,
    pub effect_key: String,
    pub base_bonus: f64,
    pub hire_cost_guild_gold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4NotableSynergyDef {
    pub id: String,
    pub name: String,
    pub required_group: String,
    pub min_stationed: usize,
    pub bonus_key: String,
    pub bonus_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ArmyUnitDef {
    pub id: String,
    pub name: String,
    pub row_pref: String,
    pub base_hp: f64,
    pub base_atk: f64,
    pub crew_needed: u32,
    pub cost_guild_gold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4ExpeditionStageDef {
    pub stage: u32,
    pub zone: String,
    pub enemy_power: f64,
    pub reward_guild_gold: f64,
    pub milestone_reward: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4GuildsSpecialistsCombatCatalog {
    pub guilds: Vec<E4GuildDef>,
    pub master_recipes: Vec<E4MasterRecipeDef>,
    pub notables: Vec<E4NotableDef>,
    pub notable_synergies: Vec<E4NotableSynergyDef>,
    pub army_units: Vec<E4ArmyUnitDef>,
    pub expedition_stages: Vec<E4ExpeditionStageDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4TechDef {
    pub id: String,
    pub branch: String,
    pub tier: u8,
    pub name: String,
    pub science_cost: f64,
    pub culture_cost: f64,
    pub guild_gold_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4NamedDef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4MilestoneDef {
    pub id: String,
    pub category: String,
    pub name: String,
    pub reward_guild_gold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4CompendiumDef {
    pub id: String,
    pub category: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4TrialDef {
    pub id: String,
    pub name: String,
    pub reward_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct E4TechCompendiumCatalog {
    pub techs: Vec<E4TechDef>,
    pub inspirations: Vec<E4NamedDef>,
    pub milestones: Vec<E4MilestoneDef>,
    pub clues: Vec<E4NamedDef>,
    pub compendium: Vec<E4CompendiumDef>,
    pub trials: Vec<E4TrialDef>,
}

pub fn grid_buildings_civic_catalog() -> &'static E4GridBuildingsCivicCatalog {
    static CACHE: OnceLock<E4GridBuildingsCivicCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e4_grid_buildings_civic.json"
        ))
        .expect("invalid e4_grid_buildings_civic.json")
    })
}

pub fn scripting_prestige_catalog() -> &'static E4ScriptingPrestigeCatalog {
    static CACHE: OnceLock<E4ScriptingPrestigeCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e4_scripting_prestige.json"
        ))
        .expect("invalid e4_scripting_prestige.json")
    })
}

pub fn steam_luxury_chains_catalog() -> &'static E4SteamLuxuryChainsCatalog {
    static CACHE: OnceLock<E4SteamLuxuryChainsCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e4_steam_luxury_chains.json"
        ))
        .expect("invalid e4_steam_luxury_chains.json")
    })
}

pub fn trade_bank_print_catalog() -> &'static E4TradeBankPrintCatalog {
    static CACHE: OnceLock<E4TradeBankPrintCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e4_trade_bank_print.json"
        ))
        .expect("invalid e4_trade_bank_print.json")
    })
}

pub fn guilds_specialists_combat_catalog() -> &'static E4GuildsSpecialistsCombatCatalog {
    static CACHE: OnceLock<E4GuildsSpecialistsCombatCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../configs/e4_guilds_specialists_combat.json"
        ))
        .expect("invalid e4_guilds_specialists_combat.json")
    })
}

pub fn tech_compendium_catalog() -> &'static E4TechCompendiumCatalog {
    static CACHE: OnceLock<E4TechCompendiumCatalog> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../configs/e4_tech_compendium.json"))
            .expect("invalid e4_tech_compendium.json")
    })
}
