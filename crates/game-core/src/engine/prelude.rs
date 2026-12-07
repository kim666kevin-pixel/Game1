#![allow(unused_imports)]
pub(crate) use crate::*;
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use std::collections::{HashMap, VecDeque};
pub(crate) use rand_chacha::ChaCha8Rng;
pub(crate) use rand_core::{RngCore, SeedableRng};
pub(crate) use crate::bignum::{softcap, BigNumber};
pub(crate) use crate::bonsai::{advance_bonsai, nurture_bonsai, BonsaiPanelDto, BonsaiState, MAX_BONSAI_STAGE};
pub(crate) use crate::capability::{CapabilityContext, CapabilityGate};
pub(crate) use crate::command::{
    CommandResult, DrawerQuickDto, Era2WarehouseItemDto, Era2WarehousePanelDto, EventLogItem,
    FocusSensorMode, GameCommand, HudSummaryDto, OfflineHighlightDto, OfflineReportDto,
    QuickActionItemDto, UnlockConditionDto, UnlockRoadmapItemDto,
};
pub(crate) use crate::heirloom::{
    active_resonance_count, advance_lineages_for_era, era1_manor_comfort_bonus, find_heirloom_def,
    heirloom_catalog, normalize_lineages, push_chronicle, resonance_catalog, warm_multiplier,
    ChronicleEntry, CompanionLineage, HeirloomChroniclePanelDto, HeirloomResonanceViewDto,
    HeirloomSlot, HeirloomSlotViewDto, MAX_HEIRLOOMS,
};
pub(crate) use crate::companions::{
    advance_companions, companion_feed_cost, default_companions, CompanionDef, CompanionViewDto,
    CompanionsPanelDto, CompanionsState, MAX_COMPANION_LEVEL,
};
pub(crate) use crate::compendium::{
    compendium_bonus_multiplier, default_clue_defs, ClueItemViewDto, ClueRevealOutcome,
    CompendiumCategoryDto, CompendiumEntryState, CompendiumEntryViewDto, CompendiumPanelDto,
    CompendiumState,
};
pub(crate) use crate::ecology::{
    default_insects, try_discover_insect, EcologyPanelDto, EcologyState, InsectDef, InsectViewDto,
    INSECT_TRAP_COST, INSECT_TRAP_INTERVAL_SECS,
};
pub(crate) use crate::endgame::{
    EndgamePanelDto, EndgameState, FestivalRequirementDto, FESTIVAL_COIN_COST,
    FESTIVAL_REQUIRED_COMPENDIUM, FESTIVAL_REQUIRED_PLOTS, FESTIVAL_REQUIRED_TECHS,
};
pub(crate) use crate::era2::cellar::{
    advance_cellar, aging_tier_for_secs, cellar_expand_spec, default_barrel_types,
    default_cellar_recipes, find_barrel, find_cellar_recipe, uncork_cellar_slot, warp_all_barrels,
    CellarPanelDto, CellarSlotViewDto, CELLAR_SLOTS_PER_WORKER, CELLAR_WARP_SECS,
    MASTER_BREWER_UNLOCK_COST, MAX_CELLAR_SLOTS,
};
pub(crate) use crate::era2::commerce::{
    advance_commerce_with_mult, default_auction_themes, default_salon_themes, default_vips,
    run_private_auction_with_mult, run_tasting_salon, CommercePanelDto, VipStatusDto,
    AUCTION_COOLDOWN_SECS, MASTER_ACCOUNTANT_UNLOCK_COST, SALON_COOLDOWN_SECS,
};
pub(crate) use crate::era2::crafts::{
    advance_crafts, default_craft_recipes, default_natural_dyes, find_craft_recipe, CraftLine,
    CraftQueueViewDto, CraftStockViewDto, CraftsPanelDto, ENGRAVE_SILVER_MULTIPLIER,
    MASTER_EMBROIDERER_UNLOCK_COST,
};
pub(crate) use crate::era2::greenhouse::{
    advance_greenhouse, cold_storage_tiers, default_fragrances, default_greenhouse_crops,
    default_honey_products, default_logistics_facilities, default_manor_auras,
    GreenhousePanelDto, GreenhouseStockItemDto, GreenhouseZoneViewDto, MASTER_FLORIST_UNLOCK_COST,
    MAX_ACTIVE_AURAS,
};
pub(crate) use crate::era2::kitchen::{
    advance_kitchen, default_combo_sets, default_dishes, eat_dish_with_duration_mult, find_dish,
    kitchen_active_multipliers, ActiveBuffViewDto, DishStockDto, KitchenPanelDto,
    MASTER_CHEF_UNLOCK_COST,
};
pub(crate) use crate::era2::livestock::{
    advance_livestock_with_bonus, barn_tiers, build_or_upgrade_barn,
    claim_animal_breeding_with_bonus, default_feeds, default_livestock_species,
    default_pedigree_traits, default_shiny_subspecies, find_barn_tier, find_feed, find_species,
    ActiveAnimalBreeding, BarnSlotViewDto, Era2GoodStockDto, LivestockPanelDto,
    ANIMAL_BREEDING_DURATION_SECS, ANIMAL_BREEDING_SILVER_COST, BARNS_PER_WORKER,
    MASTER_ANIU_UNLOCK_COST, MAX_BARNS,
};
pub(crate) use crate::era2::manor::{
    default_automation_rules, default_furniture, default_partner_synergies, default_rooms,
    default_style_sets, master_promote_cost, master_rank_label, ManorPanelDto, ManorState,
    MasterRankViewDto,
};
pub(crate) use crate::era2::progression::{
    default_era2_clues, default_era2_inspirations, default_era2_milestones, default_era2_techs,
    Era2ClueDef, Era2CompendiumCategoryDto, Era2CompendiumPanelDto, Era2MilestoneViewDto,
    Era2TechPanelDto, Era2TechViewDto, Era2TrialDef, ExpoRequirementDto, EXPO_REQUIRED_COMPENDIUM,
    EXPO_REQUIRED_REP, EXPO_REQUIRED_TECHS, EXPO_REQUIRED_TRIALS, EXPO_SILVER_COST,
};
pub(crate) use crate::era2::trusteeship::{
    advance_trusteeship, TrusteeshipPanelDto, MANURE_FERTILITY_LOCK, MANURE_INTERVAL_SECS,
    MANURE_YIELD_MULTIPLIER,
};
pub(crate) use crate::era2::workshops::{
    advance_workshops, default_workshop_recipes, find_workshop_recipe, workshop_queue_upgrade_cost,
    WorkshopBuildingViewDto, WorkshopKind, WorkshopQueueState, WorkshopQueueViewDto,
    WorkshopsPanelDto, MAX_QUEUES_PER_WORKSHOP,
};
pub(crate) use crate::era2::{
    era2_dorm_tiers, era2_workforce_nodes, market_saturation_multiplier, nobility_level_for_rep,
    nobility_title_for_rep, Era2OverviewPanelDto, Era2State, ERA2_OVERDRIVE_DURATION_SECS,
    ERA2_STARTING_SILVER_CAP, MAX_CRAFTSMANSHIP_ENERGY,
};
pub(crate) use crate::era3::{
    civic::Era3CivicPanelDto, governance::Era3GovernancePanelDto, hydro::Era3HydroPanelDto,
    market::Era3MarketPanelDto, metallurgy::Era3MetallurgyPanelDto, militia::Era3MilitiaPanelDto,
    progression::Era3ProgressionPanelDto, research::Era3ResearchPanelDto,
    shipping::Era3ShippingPanelDto, wilderness::Era3WildernessPanelDto, Era3OverviewPanelDto,
    Era3State, ERA3_STARTING_TOWN_COINS_CAP, MAX_COLLECTIVE_FLOW_ENERGY,
};
pub(crate) use crate::era4::{
    bank::Era4BankPanelDto, grid::CityGridPanelDto, guilds::Era4GuildsPanelDto,
    military_council::Era4MilitaryCouncilPanelDto, notables::Era4NotablesPanelDto,
    prestige::Era4PrestigePanelDto, print_luxury::Era4PrintLuxuryPanelDto,
    progression::Era4ProgressionPanelDto, scripting::{Era4ScriptingPanelDto, LogicOp},
    steam::Era4SteamPanelDto, trade::Era4TradePanelDto, Era4OverviewPanelDto, Era4State,
    ERA4_STARTING_GUILD_GOLD_CAP, MAX_OVERCLOCK_ENERGY,
};
pub(crate) use crate::era5::cabinet_diplomacy::{
    CrossEraMuseumCounts, Era5CabinetPolicyPanelDto, Era5DiplomacyMuseumPanelDto,
};
pub(crate) use crate::era5::futures_warehouse::Era5FuturesWarehousePanelDto;
pub(crate) use crate::era5::industry_railway::{Era5HeavyIndustryPanelDto, Era5RailwaysGovernorsPanelDto};
pub(crate) use crate::era5::progression::{Era5CompendiumPanelDto, Era5TechPanelDto};
pub(crate) use crate::era5::provinces::Era5ProvincesPanelDto;
pub(crate) use crate::era5::voyage_frontier::{Era5FrontierPanelDto, Era5OceanVoyagePanelDto};
pub(crate) use crate::era5::wonders::Era5WondersPanelDto;
pub(crate) use crate::era5::{
    Era5OverviewPanelDto, Era5State, ERA5_STARTING_POUNDS_CAP, MAX_EXECUTIVE_ENERGY,
};
pub(crate) use crate::era6::bank_council_forces::{
    DerivativeQuantRule, Era6CentralBankWarehousePanelDto, Era6CouncilExpeditionPanelDto,
};
pub(crate) use crate::era6::farm_university::Era6FarmUniversityPanelDto;
pub(crate) use crate::era6::grid_compute::Era6GridComputePanelDto;
pub(crate) use crate::era6::prestige_timelines::Era6PrestigeTimelinesPanelDto;
pub(crate) use crate::era6::progression::{Era6CompendiumPanelDto, Era6TechPanelDto};
pub(crate) use crate::era6::wonders_spark::Era6WondersSparkPanelDto;
pub(crate) use crate::era6::{
    Era6OverviewPanelDto, Era6State, ERA6_STARTING_CREDITS_CAP, MAX_SINGULARITY_PULSE,
};
pub(crate) use crate::events::{
    advance_events, default_travelers, settle_weather_guess, weather_from_str, EventsPanelDto,
    EventsState, TravelerDef,
};
pub(crate) use crate::farming::{
    advance_plot, apply_green_manure, apply_irrigation_tier_to_plot, current_solar_term,
    default_crops, default_solar_terms, find_crop, irrigation_tier_label, irrigation_upgrade_spec,
    land_tier_label, land_tier_upgrade_cost, next_plot_unlock_cost, reclaim_plot_spec,
    starter_plots, switch_plot_crop, ActiveReclaim, CropCatalogItemDto, CropCategory, CropDef,
    FarmingPanelDto, IntercropKind, MicroTerrain, PlotState, PlotViewDto, ReclaimQueueState,
    ReclaimViewDto, SolarTermDef, MAX_PLOTS, SOLAR_TERM_DURATION_SECS,
};
pub(crate) use crate::fishing::{
    advance_fishing, default_baits, default_fish, default_spots, BaitDef, BaitViewDto, FishDef,
    FishingPanelDto, FishingSpotDef, FishingSpotViewDto, FishingState, BAIT_DURATION_SECS,
    JOURNAL_TOTAL_FRAGMENTS,
};
pub(crate) use crate::foraging::{
    advance_foraging, default_forage_items, default_forage_zones, ForageItemDef, ForageZoneDef,
    ForageZoneViewDto, ForagingPanelDto, ForagingState,
};
pub(crate) use crate::genetics::{
    advance_genetics, claim_breeding, default_genes, ActiveBreeding, GeneDef, GeneViewDto,
    GeneticsPanelDto, GeneticsState, GraftedTree, BREEDING_DURATION_SECS, GRAFT_COST, MAX_GRAFTS,
};
pub(crate) use crate::inventory::{
    InventoryItemViewDto, InventoryPanelDto, InventoryState, ItemCategory, SeedStockViewDto,
    WAREHOUSE_UPGRADE_STEP,
};
pub(crate) use crate::modifier::StatCache;
pub(crate) use crate::progression::{
    default_inspirations, default_milestones, default_techs, inspiration_multiplier, mastery_level,
    roll_task_filtered, tech_to_modifier, ActiveTaskState, InspirationDef, InspirationViewDto,
    MasteryState, MilestoneDef, MilestoneMetric, MilestoneViewDto, MiniTaskKind,
    ProgressionPanelDto, TaskViewDto, TasksPanelDto, TechDef, TechPanelDto, TechViewDto,
};
pub(crate) use crate::snapshot::{migrate_snapshot, SaveSnapshot, SnapshotError};
pub(crate) use crate::tea::{
    active_tea_multipliers, advance_tea, default_teas, ActiveTeaDrying, TeaDef, TeaItemViewDto,
    TeaPanelDto, TeaState, TEA_DRY_DURATION_SECS,
};
pub(crate) use crate::tools::{
    default_affixes, default_tools, tool_affix_slots, tool_forge_duration_secs, tool_reforge_cost,
    tool_tier_label, tool_upgrade_cost, ActiveForge, AffixDef, ForgeViewDto, ToolDef, ToolViewDto,
    ToolsPanelDto, ToolsState,
};
pub(crate) use crate::totem_grid::{
    default_totems, evaluate_grid, TotemDef, TotemDefViewDto, TotemGridPanelDto, TotemGridState,
    TotemSlotViewDto,
};
pub(crate) use crate::weather::{
    advance_weather, WeatherKind, WeatherState, FROST_SHED_COST, RESERVOIR_COST, WINDBREAK_COST,
};
pub(crate) use crate::workforce::{default_workforce_nodes, WorkforcePool};


