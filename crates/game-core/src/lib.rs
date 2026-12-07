pub mod bignum;
pub mod bonsai;
pub mod capability;
pub mod command;
pub mod companions;
pub mod compendium;
pub mod ecology;
pub mod endgame;
pub mod era2;
pub mod era3;
pub mod era4;
pub mod era5;
pub mod era6;
pub mod events;
pub mod farming;
pub mod fishing;
pub mod foraging;
pub mod genetics;
pub mod heirloom;
pub mod inventory;
pub mod modifier;
pub mod progression;
pub mod snapshot;
pub mod tea;
pub mod tools;
pub mod totem_grid;
pub mod weather;
pub mod workforce;

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

use rand_chacha::ChaCha8Rng;
use rand_core::{RngCore, SeedableRng};

use crate::bignum::{softcap, BigNumber};
use crate::bonsai::{advance_bonsai, nurture_bonsai, BonsaiPanelDto, BonsaiState, MAX_BONSAI_STAGE};
use crate::capability::{CapabilityContext, CapabilityGate};
use crate::command::{
    CommandResult, DrawerQuickDto, Era2WarehouseItemDto, Era2WarehousePanelDto, EventLogItem,
    GameCommand, HudSummaryDto, OfflineHighlightDto, OfflineReportDto, QuickActionItemDto,
    UnlockConditionDto, UnlockRoadmapItemDto,
};
use crate::heirloom::{
    active_resonance_count, advance_lineages_for_era, era1_manor_comfort_bonus, find_heirloom_def,
    heirloom_catalog, normalize_lineages, push_chronicle, resonance_catalog, warm_multiplier,
    ChronicleEntry, CompanionLineage, HeirloomChroniclePanelDto, HeirloomResonanceViewDto,
    HeirloomSlot, HeirloomSlotViewDto, MAX_HEIRLOOMS,
};
use crate::companions::{
    advance_companions, companion_feed_cost, default_companions, CompanionDef, CompanionViewDto,
    CompanionsPanelDto, CompanionsState, MAX_COMPANION_LEVEL,
};
use crate::compendium::{
    compendium_bonus_multiplier, default_clue_defs, ClueItemViewDto, ClueRevealOutcome,
    CompendiumCategoryDto, CompendiumEntryState, CompendiumEntryViewDto, CompendiumPanelDto,
    CompendiumState,
};
use crate::ecology::{
    default_insects, try_discover_insect, EcologyPanelDto, EcologyState, InsectDef, InsectViewDto,
    INSECT_TRAP_COST, INSECT_TRAP_INTERVAL_SECS,
};
use crate::endgame::{
    EndgamePanelDto, EndgameState, FestivalRequirementDto, FESTIVAL_COIN_COST,
    FESTIVAL_REQUIRED_COMPENDIUM, FESTIVAL_REQUIRED_PLOTS, FESTIVAL_REQUIRED_TECHS,
};
use crate::era2::cellar::{
    advance_cellar, aging_tier_for_secs, cellar_expand_spec, default_barrel_types,
    default_cellar_recipes, find_barrel, find_cellar_recipe, uncork_cellar_slot, warp_all_barrels,
    CellarPanelDto, CellarSlotViewDto, CELLAR_SLOTS_PER_WORKER, CELLAR_WARP_SECS,
    MASTER_BREWER_UNLOCK_COST, MAX_CELLAR_SLOTS,
};
use crate::era2::commerce::{
    advance_commerce_with_mult, default_auction_themes, default_salon_themes, default_vips,
    run_private_auction_with_mult, run_tasting_salon, CommercePanelDto, VipStatusDto,
    AUCTION_COOLDOWN_SECS, MASTER_ACCOUNTANT_UNLOCK_COST, SALON_COOLDOWN_SECS,
};
use crate::era2::crafts::{
    advance_crafts, default_craft_recipes, default_natural_dyes, find_craft_recipe, CraftLine,
    CraftQueueViewDto, CraftStockViewDto, CraftsPanelDto, ENGRAVE_SILVER_MULTIPLIER,
    MASTER_EMBROIDERER_UNLOCK_COST,
};
use crate::era2::greenhouse::{
    advance_greenhouse, cold_storage_tiers, default_fragrances, default_greenhouse_crops,
    default_honey_products, default_logistics_facilities, default_manor_auras,
    GreenhousePanelDto, GreenhouseStockItemDto, GreenhouseZoneViewDto, MASTER_FLORIST_UNLOCK_COST,
    MAX_ACTIVE_AURAS,
};
use crate::era2::kitchen::{
    advance_kitchen, default_combo_sets, default_dishes, eat_dish_with_duration_mult, find_dish,
    kitchen_active_multipliers, ActiveBuffViewDto, DishStockDto, KitchenPanelDto,
    MASTER_CHEF_UNLOCK_COST,
};
use crate::era2::livestock::{
    advance_livestock_with_bonus, barn_tiers, build_or_upgrade_barn,
    claim_animal_breeding_with_bonus, default_feeds, default_livestock_species,
    default_pedigree_traits, default_shiny_subspecies, find_barn_tier, find_feed, find_species,
    ActiveAnimalBreeding, BarnSlotViewDto, Era2GoodStockDto, LivestockPanelDto,
    ANIMAL_BREEDING_DURATION_SECS, ANIMAL_BREEDING_SILVER_COST, BARNS_PER_WORKER,
    MASTER_ANIU_UNLOCK_COST, MAX_BARNS,
};
use crate::era2::manor::{
    default_automation_rules, default_furniture, default_partner_synergies, default_rooms,
    default_style_sets, master_promote_cost, master_rank_label, ManorPanelDto, ManorState,
    MasterRankViewDto,
};
use crate::era2::progression::{
    default_era2_clues, default_era2_inspirations, default_era2_milestones, default_era2_techs,
    Era2ClueDef, Era2CompendiumCategoryDto, Era2CompendiumPanelDto, Era2MilestoneViewDto,
    Era2TechPanelDto, Era2TechViewDto, Era2TrialDef, ExpoRequirementDto, EXPO_REQUIRED_COMPENDIUM,
    EXPO_REQUIRED_REP, EXPO_REQUIRED_TECHS, EXPO_REQUIRED_TRIALS, EXPO_SILVER_COST,
};
use crate::era2::trusteeship::{
    advance_trusteeship, TrusteeshipPanelDto, MANURE_FERTILITY_LOCK, MANURE_INTERVAL_SECS,
    MANURE_YIELD_MULTIPLIER,
};
use crate::era2::workshops::{
    advance_workshops, default_workshop_recipes, find_workshop_recipe, workshop_queue_upgrade_cost,
    WorkshopBuildingViewDto, WorkshopKind, WorkshopQueueState, WorkshopQueueViewDto,
    WorkshopsPanelDto, MAX_QUEUES_PER_WORKSHOP,
};
use crate::era2::{
    era2_dorm_tiers, era2_workforce_nodes, market_saturation_multiplier, nobility_level_for_rep,
    nobility_title_for_rep, Era2OverviewPanelDto, Era2State, ERA2_OVERDRIVE_DURATION_SECS,
    ERA2_STARTING_SILVER_CAP, MAX_CRAFTSMANSHIP_ENERGY,
};
use crate::era3::{
    civic::Era3CivicPanelDto, governance::Era3GovernancePanelDto, hydro::Era3HydroPanelDto,
    market::Era3MarketPanelDto, metallurgy::Era3MetallurgyPanelDto, militia::Era3MilitiaPanelDto,
    progression::Era3ProgressionPanelDto, research::Era3ResearchPanelDto,
    shipping::Era3ShippingPanelDto, wilderness::Era3WildernessPanelDto, Era3OverviewPanelDto,
    Era3State, ERA3_STARTING_TOWN_COINS_CAP, MAX_COLLECTIVE_FLOW_ENERGY,
};
use crate::era4::{
    bank::Era4BankPanelDto, grid::CityGridPanelDto, guilds::Era4GuildsPanelDto,
    military_council::Era4MilitaryCouncilPanelDto, notables::Era4NotablesPanelDto,
    prestige::Era4PrestigePanelDto, print_luxury::Era4PrintLuxuryPanelDto,
    progression::Era4ProgressionPanelDto, scripting::{Era4ScriptingPanelDto, LogicOp},
    steam::Era4SteamPanelDto, trade::Era4TradePanelDto, Era4OverviewPanelDto, Era4State,
    ERA4_STARTING_GUILD_GOLD_CAP, MAX_OVERCLOCK_ENERGY,
};
use crate::era5::cabinet_diplomacy::{
    CrossEraMuseumCounts, Era5CabinetPolicyPanelDto, Era5DiplomacyMuseumPanelDto,
};
use crate::era5::futures_warehouse::Era5FuturesWarehousePanelDto;
use crate::era5::industry_railway::{Era5HeavyIndustryPanelDto, Era5RailwaysGovernorsPanelDto};
use crate::era5::progression::{Era5CompendiumPanelDto, Era5TechPanelDto};
use crate::era5::provinces::Era5ProvincesPanelDto;
use crate::era5::voyage_frontier::{Era5FrontierPanelDto, Era5OceanVoyagePanelDto};
use crate::era5::wonders::Era5WondersPanelDto;
use crate::era5::{
    Era5OverviewPanelDto, Era5State, ERA5_STARTING_POUNDS_CAP, MAX_EXECUTIVE_ENERGY,
};
use crate::era6::bank_council_forces::{
    DerivativeQuantRule, Era6CentralBankWarehousePanelDto, Era6CouncilExpeditionPanelDto,
};
use crate::era6::farm_university::Era6FarmUniversityPanelDto;
use crate::era6::grid_compute::Era6GridComputePanelDto;
use crate::era6::prestige_timelines::Era6PrestigeTimelinesPanelDto;
use crate::era6::progression::{Era6CompendiumPanelDto, Era6TechPanelDto};
use crate::era6::wonders_spark::Era6WondersSparkPanelDto;
use crate::era6::{
    Era6OverviewPanelDto, Era6State, ERA6_STARTING_CREDITS_CAP, MAX_SINGULARITY_PULSE,
};
use crate::events::{
    advance_events, default_travelers, settle_weather_guess, weather_from_str, EventsPanelDto,
    EventsState, TravelerDef,
};
use crate::farming::{
    advance_plot, apply_green_manure, apply_irrigation_tier_to_plot, current_solar_term,
    default_crops, default_solar_terms, find_crop, irrigation_tier_label, irrigation_upgrade_spec,
    land_tier_label, land_tier_upgrade_cost, next_plot_unlock_cost, reclaim_plot_spec,
    starter_plots, switch_plot_crop, ActiveReclaim, CropCatalogItemDto, CropCategory, CropDef,
    FarmingPanelDto, IntercropKind, MicroTerrain, PlotState, PlotViewDto, ReclaimQueueState,
    ReclaimViewDto, SolarTermDef, MAX_PLOTS, SOLAR_TERM_DURATION_SECS,
};
use crate::fishing::{
    advance_fishing, default_baits, default_fish, default_spots, BaitDef, BaitViewDto, FishDef,
    FishingPanelDto, FishingSpotDef, FishingSpotViewDto, FishingState, BAIT_DURATION_SECS,
    JOURNAL_TOTAL_FRAGMENTS,
};
use crate::foraging::{
    advance_foraging, default_forage_items, default_forage_zones, ForageItemDef, ForageZoneDef,
    ForageZoneViewDto, ForagingPanelDto, ForagingState,
};
use crate::genetics::{
    advance_genetics, claim_breeding, default_genes, ActiveBreeding, GeneDef, GeneViewDto,
    GeneticsPanelDto, GeneticsState, GraftedTree, BREEDING_DURATION_SECS, GRAFT_COST, MAX_GRAFTS,
};
use crate::inventory::{
    InventoryItemViewDto, InventoryPanelDto, InventoryState, ItemCategory, SeedStockViewDto,
    WAREHOUSE_UPGRADE_STEP,
};
use crate::modifier::StatCache;
use crate::progression::{
    default_inspirations, default_milestones, default_techs, inspiration_multiplier, mastery_level,
    roll_task_filtered, tech_to_modifier, ActiveTaskState, InspirationDef, InspirationViewDto,
    MasteryState, MilestoneDef, MilestoneMetric, MilestoneViewDto, MiniTaskKind,
    ProgressionPanelDto, TaskViewDto, TasksPanelDto, TechDef, TechPanelDto, TechViewDto,
};
use crate::snapshot::{migrate_snapshot, SaveSnapshot, SnapshotError};
use crate::tea::{
    active_tea_multipliers, advance_tea, default_teas, ActiveTeaDrying, TeaDef, TeaItemViewDto,
    TeaPanelDto, TeaState, TEA_DRY_DURATION_SECS,
};
use crate::tools::{
    default_affixes, default_tools, tool_affix_slots, tool_forge_duration_secs, tool_reforge_cost,
    tool_tier_label, tool_upgrade_cost, ActiveForge, AffixDef, ForgeViewDto, ToolDef, ToolViewDto,
    ToolsPanelDto, ToolsState,
};
use crate::totem_grid::{
    default_totems, evaluate_grid, TotemDef, TotemDefViewDto, TotemGridPanelDto, TotemGridState,
    TotemSlotViewDto,
};
use crate::weather::{
    advance_weather, WeatherKind, WeatherState, FROST_SHED_COST, RESERVOIR_COST, WINDBREAK_COST,
};
use crate::workforce::{default_workforce_nodes, WorkforcePool};

const MAX_OFFLINE_SECS: f64 = 604_800.0; // 7 days safety clamp
const MAX_OFFLINE_FLUX_SECS: f64 = 57_600.0; // 16 hours cap
const MACRO_STEP_SECS: f64 = 60.0;
const MAX_EVENT_LOG_LEN: usize = 20;
const FOCUS_DECAY_BUFFER_SECS: f64 = 60.0;
const FOCUS_GAIN_PER_ACTIVE_SEC: f64 = 0.20; // 12%/min: ~8.3m active to full
const FOCUS_DECAY_PER_SEC: f64 = 15.0 / 60.0; // 15%/min decay after 60s buffer
const MAX_WORKFLOW_ENERGY: f64 = 100.0;
const OVERDRIVE_DURATION_SECS: f64 = 600.0;
const TOOL_ENCHANT_DURATION_SECS: f64 = 3600.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftPanelDto {
    pub tools: ToolsPanelDto,
    pub totem_grid: TotemGridPanelDto,
    pub tea: TeaPanelDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WonderPanelDto {
    pub genetics: GeneticsPanelDto,
    pub bonsai: BonsaiPanelDto,
    pub events: EventsPanelDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompendiumEndgamePanelDto {
    pub compendium: CompendiumPanelDto,
    pub endgame: EndgamePanelDto,
}

/// Deterministic headless game engine: never reads wall-clock or OS entropy directly.
pub struct GameEngine {
    revision: u64,
    last_tick_ms: i64,
    rng_seed: [u8; 32],
    rng: ChaCha8Rng,
    focus_energy: f64,
    offline_flux_secs: f64,
    perennial_age_secs: f64,
    world_time_secs: f64,
    skin_id: String,
    resources: HashMap<String, BigNumber>,
    plots: Vec<PlotState>,
    crops: Vec<CropDef>,
    solar_terms: Vec<SolarTermDef>,
    fishing: FishingState,
    spots: Vec<FishingSpotDef>,
    fish: Vec<FishDef>,
    baits: Vec<BaitDef>,
    foraging: ForagingState,
    forage_zones: Vec<ForageZoneDef>,
    forage_items: Vec<ForageItemDef>,
    companions_state: CompanionsState,
    companion_defs: Vec<CompanionDef>,
    tools: ToolsState,
    tool_defs: Vec<ToolDef>,
    affixes: Vec<AffixDef>,
    totem_grid: TotemGridState,
    totem_defs: Vec<TotemDef>,
    tea: TeaState,
    tea_defs: Vec<TeaDef>,
    genetics: GeneticsState,
    genes: Vec<GeneDef>,
    bonsai: BonsaiState,
    events_state: EventsState,
    travelers: Vec<TravelerDef>,
    techs: Vec<TechDef>,
    unlocked_techs: Vec<String>,
    inspirations: Vec<InspirationDef>,
    unlocked_inspirations: Vec<String>,
    milestones: Vec<MilestoneDef>,
    claimed_milestones: Vec<String>,
    discovered_crops: Vec<String>,
    endgame: EndgameState,
    mastery: MasteryState,
    active_tasks: Vec<ActiveTaskState>,
    task_seq: u64,
    stats: StatCache,
    inventory: InventoryState,
    weather: WeatherState,
    ecology: EcologyState,
    insects: Vec<InsectDef>,
    total_harvests: u64,
    completed_tasks: u64,
    auto_replant: bool,
    boss_hidden: bool,
    last_offline_report: Option<OfflineReportDto>,
    events: VecDeque<EventLogItem>,
    workforce: WorkforcePool,
    focus_buffer_secs: f64,
    workflow_energy: f64,
    overdrive_secs: f64,
    tool_enchant_secs: f64,
    breeding_catalyst_active: bool,
    irrigation_tier: u8,
    reclaim_queue: ReclaimQueueState,
    last_solar_index: usize,
    compendium_state: CompendiumState,
    farm_auto_harvest_accum_secs: f64,
    era2: Era2State,
    era3: Era3State,
    era4: Era4State,
    era5: Era5State,
    era6: Era6State,
    lifetime_coins_earned: f64,
    heirlooms: Vec<HeirloomSlot>,
    chronicles: Vec<ChronicleEntry>,
    companion_lineages: Vec<CompanionLineage>,
}

impl GameEngine {
    pub fn new(initial_now_ms: i64) -> Self {
        let snap = SaveSnapshot {
            last_tick_ms: initial_now_ms,
            ..SaveSnapshot::default()
        };
        Self::from_snapshot(snap).expect("default snapshot must be valid")
    }

    pub fn from_snapshot(snapshot: SaveSnapshot) -> Result<Self, SnapshotError> {
        let snap = migrate_snapshot(snapshot)?;
        let mut rng = ChaCha8Rng::from_seed(snap.rng_seed);
        rng.set_word_pos(snap.rng_word_pos);
        let mut events = VecDeque::with_capacity(MAX_EVENT_LOG_LEN);
        events.push_front(EventLogItem {
            ts_ms: snap.last_tick_ms,
            text: "农田引擎就绪，开始挂机演算".to_string(),
            fx_event: None,
            level: Some("blue".to_string()),
            target_tab: Some("farming".to_string()),
        });
        let plots = if snap.plots.is_empty() {
            starter_plots()
        } else {
            snap.plots
        };
        let techs = default_techs();
        let mut stats = StatCache::default();
        for tid in &snap.unlocked_techs {
            if let Some(t) = techs.iter().find(|t| &t.id == tid) {
                stats.upsert_modifier(tech_to_modifier(t));
            }
        }
        let mut task_seq = snap.task_seq.max(1);
        let mut active_tasks = snap.active_tasks;
        let can_fish_init = snap.era2.unlocked
            || snap.endgame.festival_completed
            || snap.fishing.total_catches > 0
            || (snap.workforce.total_capacity >= 2 && snap.lifetime_coins_earned >= 2_500.0);
        let can_tech_init = snap.era2.unlocked
            || snap.endgame.festival_completed
            || !snap.unlocked_techs.is_empty()
            || (plots.len() >= 3 && snap.completed_tasks >= 3 && snap.lifetime_coins_earned >= 12_000.0);
        while active_tasks.len() < 3 {
            active_tasks.push(roll_task_filtered(task_seq, can_fish_init, can_tech_init, &mut rng));
            task_seq += 1;
        }

        let mut companions_state = snap.companions;
        companions_state.ensure_all();
        let mut tools = snap.tools;
        tools.ensure_all();

        let mut discovered_crops = snap.discovered_crops;
        for p in &plots {
            if !discovered_crops.contains(&p.crop_id) {
                discovered_crops.push(p.crop_id.clone());
            }
        }
        let mut workforce = snap.workforce;
        workforce.enforce_invariant();
        let mut bonsai = snap.bonsai;
        bonsai.ensure_slots();
        let mut era2 = snap.era2;
        era2.workforce.enforce_invariant();

        let coin_f64 = snap
            .resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero)
            .to_f64_clamped();
        let lifetime_coins_earned = snap.lifetime_coins_earned.max(coin_f64);
        let mut companion_lineages = snap.companion_lineages;
        normalize_lineages(&mut companion_lineages);
        let mut chronicles = snap.chronicles;
        if chronicles.is_empty() {
            push_chronicle(
                &mut chronicles,
                ChronicleEntry {
                    ts_ms: snap.last_tick_ms,
                    era: 1,
                    tag: "origin".to_string(),
                    text: "时代 1·荒野农耕：在 1 号荒田播下第一颗小萝卜，文明由此启程。".to_string(),
                },
            );
        }
        Ok(Self {
            revision: snap.revision,
            last_tick_ms: snap.last_tick_ms,
            rng_seed: snap.rng_seed,
            rng,
            focus_energy: snap.focus_energy.clamp(0.0, 100.0),
            offline_flux_secs: snap.offline_flux_secs.clamp(0.0, MAX_OFFLINE_FLUX_SECS),
            perennial_age_secs: snap.perennial_age_secs.max(0.0),
            world_time_secs: snap.world_time_secs.max(0.0),
            skin_id: snap.skin_id,
            resources: snap.resources,
            plots,
            crops: default_crops(),
            solar_terms: default_solar_terms(),
            fishing: snap.fishing,
            spots: default_spots(),
            fish: default_fish(),
            baits: default_baits(),
            foraging: snap.foraging,
            forage_zones: default_forage_zones(),
            forage_items: default_forage_items(),
            companions_state,
            companion_defs: default_companions(),
            tools,
            tool_defs: default_tools(),
            affixes: default_affixes(),
            totem_grid: snap.totem_grid,
            totem_defs: default_totems(),
            tea: snap.tea,
            tea_defs: default_teas(),
            genetics: snap.genetics,
            genes: default_genes(),
            bonsai,
            events_state: snap.events_state,
            travelers: default_travelers(),
            techs,
            unlocked_techs: snap.unlocked_techs,
            inspirations: default_inspirations(),
            unlocked_inspirations: snap.unlocked_inspirations,
            milestones: default_milestones(),
            claimed_milestones: snap.claimed_milestones,
            discovered_crops,
            endgame: snap.endgame,
            mastery: snap.mastery,
            active_tasks,
            task_seq,
            stats,
            inventory: snap.inventory,
            weather: snap.weather,
            ecology: snap.ecology,
            insects: default_insects(),
            total_harvests: snap.total_harvests,
            completed_tasks: snap.completed_tasks,
            auto_replant: snap.auto_replant,
            boss_hidden: false,
            last_offline_report: None,
            events,
            workforce,
            focus_buffer_secs: snap.focus_buffer_secs.max(0.0),
            workflow_energy: snap.workflow_energy.clamp(0.0, MAX_WORKFLOW_ENERGY),
            overdrive_secs: snap.overdrive_secs.max(0.0),
            tool_enchant_secs: snap.tool_enchant_secs.max(0.0),
            breeding_catalyst_active: snap.breeding_catalyst_active,
            irrigation_tier: snap.irrigation_tier.min(3),
            reclaim_queue: snap.reclaim_queue,
            last_solar_index: snap.last_solar_index,
            compendium_state: snap.compendium_state,
            farm_auto_harvest_accum_secs: 0.0,
            era2,
            era3: snap.era3,
            era4: snap.era4,
            era5: snap.era5,
            era6: snap.era6,
            lifetime_coins_earned,
            heirlooms: snap.heirlooms,
            chronicles,
            companion_lineages,
        })
    }

    pub fn export_snapshot(&self) -> SaveSnapshot {
        SaveSnapshot {
            schema_version: snapshot::CURRENT_SCHEMA_VERSION,
            revision: self.revision,
            last_tick_ms: self.last_tick_ms,
            rng_seed: self.rng_seed,
            rng_word_pos: self.rng.get_word_pos(),
            focus_energy: self.focus_energy,
            offline_flux_secs: self.offline_flux_secs,
            perennial_age_secs: self.perennial_age_secs,
            world_time_secs: self.world_time_secs,
            auto_replant: self.auto_replant,
            skin_id: self.skin_id.clone(),
            plots: self.plots.clone(),
            fishing: self.fishing.clone(),
            unlocked_techs: self.unlocked_techs.clone(),
            mastery: self.mastery.clone(),
            active_tasks: self.active_tasks.clone(),
            task_seq: self.task_seq,
            resources: self.resources.clone(),
            inventory: self.inventory.clone(),
            total_harvests: self.total_harvests,
            completed_tasks: self.completed_tasks,
            weather: self.weather.clone(),
            ecology: self.ecology.clone(),
            foraging: self.foraging.clone(),
            companions: self.companions_state.clone(),
            tools: self.tools.clone(),
            totem_grid: self.totem_grid.clone(),
            tea: self.tea.clone(),
            genetics: self.genetics.clone(),
            bonsai: self.bonsai.clone(),
            events_state: self.events_state.clone(),
            unlocked_inspirations: self.unlocked_inspirations.clone(),
            claimed_milestones: self.claimed_milestones.clone(),
            discovered_crops: self.discovered_crops.clone(),
            endgame: self.endgame.clone(),
            workforce: self.workforce.clone(),
            focus_buffer_secs: self.focus_buffer_secs,
            workflow_energy: self.workflow_energy,
            overdrive_secs: self.overdrive_secs,
            tool_enchant_secs: self.tool_enchant_secs,
            breeding_catalyst_active: self.breeding_catalyst_active,
            irrigation_tier: self.irrigation_tier,
            reclaim_queue: self.reclaim_queue.clone(),
            last_solar_index: self.last_solar_index,
            compendium_state: self.compendium_state.clone(),
            era2: self.era2.clone(),
            era3: self.era3.clone(),
            era4: self.era4.clone(),
            era5: self.era5.clone(),
            era6: self.era6.clone(),
            lifetime_coins_earned: self.lifetime_coins_earned,
            heirlooms: self.heirlooms.clone(),
            chronicles: self.chronicles.clone(),
            companion_lineages: self.companion_lineages.clone(),
        }
    }

    /// Advances simulation using explicit caller-provided timestamp (clamps negative clock skew to 0).
    pub fn tick(&mut self, now_ms: i64) -> Option<OfflineReportDto> {
        if now_ms < self.last_tick_ms {
            self.push_event("检测到系统时间回拨，已钳制增量保护存档".to_string(), None);
            let report = OfflineReportDto {
                elapsed_secs: 0.0,
                flux_gained_secs: 0.0,
                wheat_gained_display: "0".to_string(),
                steps_executed: 0,
                clock_skew_detected: true,
                era_label: self.active_era_label().to_string(),
                currency_label: self.active_currency_label().to_string(),
                currency_gained_display: "0".to_string(),
                highlights: Vec::new(),
                show_digest: false,
            };
            self.last_offline_report = Some(report.clone());
            return Some(report);
        }

        let raw_delta_secs = (now_ms - self.last_tick_ms) as f64 / 1000.0;
        let delta_secs = raw_delta_secs.clamp(0.0, MAX_OFFLINE_SECS);
        self.last_tick_ms = now_ms;
        if delta_secs <= 0.0 {
            return None;
        }

        if delta_secs >= MACRO_STEP_SECS {
            let wheat_before = self
                .resources
                .get("wheat")
                .copied()
                .unwrap_or_else(BigNumber::zero);
            let e1_earned_before = self.lifetime_coins_earned;
            let e2_earned_before = self.era2.total_silver_earned.to_f64_clamped();
            let e3_earned_before = self.era3.era3_total_town_coins_earned.to_f64_clamped();
            let e4_earned_before = self.era4.era4_total_guild_gold_earned.to_f64_clamped();
            let e5_earned_before = self.era5.era5_total_pounds_earned.to_f64_clamped();
            let e4_exp_before = self.era4.military_council.max_stage_cleared;
            let e4_trips_before = self.era4.trade.total_arbitrage_trips;
            let bottles_before = self.fishing.bottle_count;
            let comp1_before = self.compendium_discovered_total();
            let cellar_tier2_before: usize = self
                .era2
                .cellar
                .slots
                .iter()
                .filter(|s| s.recipe_id.is_some() && crate::era2::cellar::aging_tier_for_secs(s.elapsed_secs).0 >= 2)
                .count();
            let mutants_before = self.era2.livestock.discovered_shinies.len();
            let stage_before = self.era3.militia.max_stage_cleared;
            let relics_before = self.era3.research.repaired_relics.len();

            let flux_before = self.offline_flux_secs;
            let (_, _, _, tea_flux_mult) = active_tea_multipliers(&self.tea, &self.tea_defs);
            let manor_flux_mult = if self.era2.unlocked {
                self.era2.manor.comfort_flux_multiplier()
            } else {
                1.0
            };
            let heirloom_flux_mult = warm_multiplier(&self.heirlooms);
            self.offline_flux_secs = (self.offline_flux_secs
                + delta_secs * 0.25 * tea_flux_mult * manor_flux_mult * heirloom_flux_mult)
                .min(MAX_OFFLINE_FLUX_SECS);
            let flux_gained_secs = self.offline_flux_secs - flux_before;
            self.perennial_age_secs += delta_secs;

            let steps = (delta_secs / MACRO_STEP_SECS).floor() as u64;
            let rem = delta_secs - (steps as f64 * MACRO_STEP_SECS);
            for _ in 0..steps {
                self.step(MACRO_STEP_SECS);
            }
            if rem > 0.0 {
                self.step(rem);
            }

            let wheat_after = self
                .resources
                .get("wheat")
                .copied()
                .unwrap_or_else(BigNumber::zero);
            let approx_gain =
                (wheat_after.to_f64_clamped() - wheat_before.to_f64_clamped()).max(0.0);

            let (era_label, currency_label, currency_gained_display) = if self.era5.unlocked {
                let g = (self.era5.era5_total_pounds_earned.to_f64_clamped() - e5_earned_before).max(0.0);
                ("时代 5·铁血邦国", "国库金镑", BigNumber::from_f64(g).format_short())
            } else if self.era4.unlocked {
                let g = (self.era4.era4_total_guild_gold_earned.to_f64_clamped() - e4_earned_before).max(0.0);
                ("时代 4·商业城镇", "商埠金币", BigNumber::from_f64(g).format_short())
            } else if self.era3.unlocked {
                let g = (self.era3.era3_total_town_coins_earned.to_f64_clamped() - e3_earned_before).max(0.0);
                ("时代 3·繁荣村庄", "村镇通宝", BigNumber::from_f64(g).format_short())
            } else if self.era2.unlocked {
                let g = (self.era2.total_silver_earned.to_f64_clamped() - e2_earned_before).max(0.0);
                ("时代 2·自给家园", "庄园银币", BigNumber::from_f64(g).format_short())
            } else {
                let g = (self.lifetime_coins_earned - e1_earned_before).max(0.0);
                ("时代 1·荒野农耕", "铜钱", BigNumber::from_f64(g).format_short())
            };

            let mut highlights: Vec<OfflineHighlightDto> = Vec::new();
            if let Some(first_ready) = self.ready_heirloom_slots().first() {
                let target_era = if self.era5.unlocked {
                    "era5"
                } else if self.era4.unlocked {
                    "era4"
                } else if self.era3.unlocked {
                    "era3"
                } else if self.era2.unlocked {
                    "era2"
                } else {
                    "era1"
                };
                let target_tab = if self.era5.unlocked {
                    "e5_compendium"
                } else if self.era4.unlocked {
                    "e4_compendium"
                } else if self.era3.unlocked {
                    "e3_compendium"
                } else if self.era2.unlocked {
                    "e2_compendium"
                } else {
                    "compendium"
                };
                highlights.push(OfflineHighlightDto {
                    text: format!("✨ 可封存传家宝：{}（点击直达）", first_ready.title),
                    target_era: target_era.to_string(),
                    target_tab: target_tab.to_string(),
                });
            }
            if self.era4.unlocked {
                let matured_cnt = self.era4.bank.term_deposits.iter().filter(|d| d.matured).count();
                if matured_cnt > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("商会银行 {matured_cnt} 笔定期复利金库已到期可领"),
                        target_era: "era4".to_string(),
                        target_tab: "bank_bonds".to_string(),
                    });
                }
                let trips_gain = self.era4.trade.total_arbitrage_trips.saturating_sub(e4_trips_before);
                if trips_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("八城商队完成 +{trips_gain} 趟三角套利航程"),
                        target_era: "era4".to_string(),
                        target_tab: "trade_warehouse".to_string(),
                    });
                }
                let exp_gain = self.era4.military_council.max_stage_cleared.saturating_sub(e4_exp_before);
                if exp_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("正规军团外围远征推进 +{exp_gain} 关（最高第 {} 关）", self.era4.military_council.max_stage_cleared),
                        target_era: "era4".to_string(),
                        target_tab: "army_council".to_string(),
                    });
                }
            } else if self.era3.unlocked {
                let stage_gain = self.era3.militia.max_stage_cleared.saturating_sub(stage_before);
                if stage_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("民兵野外清剿推进 +{stage_gain} 关（最高第 {} 关）", self.era3.militia.max_stage_cleared),
                        target_era: "era3".to_string(),
                        target_tab: "militia".to_string(),
                    });
                }
                let relic_gain = self.era3.research.repaired_relics.len().saturating_sub(relics_before);
                if relic_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("学堂考古完成 +{relic_gain} 件远古圣物修复"),
                        target_era: "era3".to_string(),
                        target_tab: "research".to_string(),
                    });
                }
                if !self.era3.market.active_merchant_ids.is_empty() {
                    highlights.push(OfflineHighlightDto {
                        text: "巡回游商携奇货到访，可前往大集市挑选".to_string(),
                        target_era: "era3".to_string(),
                        target_tab: "market_warehouse".to_string(),
                    });
                }
            } else if self.era2.unlocked {
                let cellar_tier2_after: usize = self
                    .era2
                    .cellar
                    .slots
                    .iter()
                    .filter(|s| s.recipe_id.is_some() && crate::era2::cellar::aging_tier_for_secs(s.elapsed_secs).0 >= 2)
                    .count();
                if cellar_tier2_after > cellar_tier2_before {
                    highlights.push(OfflineHighlightDto {
                        text: format!("地下酒窖新增 {} 桶迈入 2 阶及以上醇香陈酿", cellar_tier2_after - cellar_tier2_before),
                        target_era: "era2".to_string(),
                        target_tab: "cellar".to_string(),
                    });
                }
                let mutant_gain = self.era2.livestock.discovered_shinies.len().saturating_sub(mutants_before);
                if mutant_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("牧场育出 +{mutant_gain} 种闪光异色亚种"),
                        target_era: "era2".to_string(),
                        target_tab: "livestock".to_string(),
                    });
                }
                if !self.era2.commerce.active_noble_orders.is_empty() {
                    highlights.push(OfflineHighlightDto {
                        text: "庄园总仓已自动积累原料，可检视贵族大单与拍卖".to_string(),
                        target_era: "era2".to_string(),
                        target_tab: "commerce".to_string(),
                    });
                }
            } else {
                let bottle_gain = self.fishing.bottle_count.saturating_sub(bottles_before);
                if bottle_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("水岸新收获 +{bottle_gain} 只漂流瓶待拆封"),
                        target_era: "era1".to_string(),
                        target_tab: "fishing".to_string(),
                    });
                }
                let comp_gain = self.compendium_discovered_total().saturating_sub(comp1_before);
                if comp_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("手账图鉴新点亮 +{comp_gain} 格条目"),
                        target_era: "era1".to_string(),
                        target_tab: "compendium".to_string(),
                    });
                }
                if approx_gain > 0.0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("农田稳产积累 +{} 作物，可前往背包集市变现", BigNumber::from_f64(approx_gain).format_short()),
                        target_era: "era1".to_string(),
                        target_tab: "inventory".to_string(),
                    });
                }
            }
            if highlights.is_empty() {
                let (te, tt) = if self.era3.unlocked {
                    ("era3", "market_warehouse")
                } else if self.era2.unlocked {
                    ("era2", "warehouse")
                } else {
                    ("era1", "farming")
                };
                highlights.push(OfflineHighlightDto {
                    text: format!("挂机稳步沉淀中，时间沙漏新增 +{:.0}s", flux_gained_secs),
                    target_era: te.to_string(),
                    target_tab: tt.to_string(),
                });
            }
            highlights.truncate(3);

            let report = OfflineReportDto {
                elapsed_secs: delta_secs,
                flux_gained_secs,
                wheat_gained_display: BigNumber::from_f64(approx_gain).format_short(),
                steps_executed: steps + u64::from(rem > 0.0),
                clock_skew_detected: false,
                era_label: era_label.to_string(),
                currency_label: currency_label.to_string(),
                currency_gained_display,
                highlights,
                show_digest: delta_secs >= 900.0,
            };
            self.push_event(
                format!(
                    "离线结算 {:.0}m: 沙漏+{:.0}s, 产出+{}",
                    delta_secs / 60.0,
                    flux_gained_secs,
                    report.wheat_gained_display
                ),
                Some("fx_offline"),
            );
            self.last_offline_report = Some(report.clone());
            Some(report)
        } else {
            self.perennial_age_secs += delta_secs;
            self.step(delta_secs);
            None
        }
    }

    fn perennial_multiplier(&self) -> f64 {
        let age_hours = self.perennial_age_secs / 3600.0;
        1.0 + 0.15 * (1.0 + age_hours).ln()
    }

    fn focus_tier_multiplier(&self) -> f64 {
        if self.focus_energy >= 70.0 {
            2.5
        } else if self.focus_energy >= 30.0 {
            1.5
        } else {
            1.0
        }
    }

    fn focus_tier_label(&self) -> &'static str {
        if self.overdrive_secs > 0.0 {
            "农忙狂风"
        } else if self.focus_energy >= 70.0 {
            "心流丰收 2.5x"
        } else if self.focus_energy >= 30.0 {
            "专注加速 1.5x"
        } else {
            "基础挂机 1.0x"
        }
    }

    fn has_morale_supply(&self) -> bool {
        if self.tea.remaining_secs > 0.0 {
            return true;
        }
        self.inventory.items.iter().any(|(id, e)| {
            e.quantity > 0
                && find_crop(&self.crops, id)
                    .map(|c| c.category == CropCategory::Grain)
                    .unwrap_or(false)
        })
    }

    fn focus_multiplier(&mut self) -> f64 {
        let base_tier = if self.focus_energy >= 70.0 {
            2.5
        } else if self.focus_energy >= 30.0 {
            1.5
        } else {
            1.0
        };
        let focus_tech = self.stats.evaluate("focus", 1.0);
        let tech_bonus = 1.0 + softcap((focus_tech - 1.0).max(0.0), 0.60, 0.55);
        let overdrive_mult = if self.overdrive_secs > 0.0 { 2.0 } else { 1.0 };
        base_tier * tech_bonus * overdrive_mult
    }

    fn current_rate_f64(&mut self) -> f64 {
        let base_rate = self.stats.evaluate("farming", 1.2) * (self.plots.len().max(1) as f64 / 3.0);
        let focus_mult = self.focus_multiplier();
        let mastery_mult = self.mastery.global_multiplier();
        let ecology_mult =
            self.ecology.bonus_multiplier() * self.ecology.aura_bonus_multiplier();
        let journal_mult = self.fishing.journal_multiplier();
        let companion_mult = self.companions_state.farming_multiplier();
        let tool_mult = self.tools.farming_multiplier(&self.affixes)
            * if self.tool_enchant_secs > 0.0 { 1.25 } else { 1.0 };
        let totem_mult = evaluate_grid(&self.totem_grid, &self.totem_defs).farming_mult;
        let (tea_farm_mult, _, _, _) = active_tea_multipliers(&self.tea, &self.tea_defs);
        let genetics_mult = self.genetics.bonus_multiplier();
        let bonsai_mult = self.bonsai.bonus_multiplier();
        let insp_mult = inspiration_multiplier(self.unlocked_inspirations.len());
        let comp_mult = compendium_bonus_multiplier(self.compendium_discovered_total());
        let festival_mult = if self.endgame.festival_completed {
            1.30
        } else {
            1.0
        };
        let labor_mult = 1.0 + 0.08 * (self.workforce.allocated_on("farming") as f64);
        let morale_mult = self.workforce.morale_multiplier(self.has_morale_supply());
        let e6_winter_mult = if self.era6.prestige_timelines.has_active_rule("eternal_winter") {
            0.3
        } else {
            let term = current_solar_term(self.world_time_secs, &self.solar_terms);
            if term.season == "冬" {
                let bonus_pct = self
                    .era6
                    .prestige_timelines
                    .challenge_reward_multiplier("winter_boost_pct")
                    - 1.0;
                1.0 + bonus_pct / 100.0
            } else {
                1.0
            }
        };
        base_rate
            * focus_mult
            * self.perennial_multiplier()
            * mastery_mult
            * ecology_mult
            * journal_mult
            * companion_mult
            * tool_mult
            * totem_mult
            * tea_farm_mult
            * genetics_mult
            * bonsai_mult
            * insp_mult
            * comp_mult
            * festival_mult
            * labor_mult
            * morale_mult
            * e6_winter_mult
    }

    fn market_saturation_active(&self) -> bool {
        self.plots.len() >= 4 || self.discovered_crops.len() >= 4
    }

    pub fn era1_unlocked_tabs(&self) -> Vec<String> {
        let lifetime_coins = self.lifetime_coins_earned.max(self.coin_f64());
        let plots_cnt = self.plots.len();
        let pop_cap = self.workforce.total_capacity;
        let tech_cnt = self.unlocked_techs.len();
        let has_stone_hoe = self.tools.tools.iter().any(|t| t.id == "hoe" && t.tier >= 1);
        let mastery_10_crops = self
            .crops
            .iter()
            .filter(|c| {
                mastery_level(self.mastery.item_xp.get(&c.id).copied().unwrap_or(0.0)) >= 10
            })
            .count();
        let legacy_unlocked = self.era2.unlocked || self.endgame.festival_completed;

        let mut unlocked_tabs = vec![
            "farming".to_string(),
            "inventory".to_string(),
            "compendium".to_string(),
        ];
        if legacy_unlocked || (plots_cnt >= 2 && self.total_harvests >= 15) {
            unlocked_tabs.push("tasks".to_string());
        }
        if legacy_unlocked
            || self.fishing.total_catches > 0
            || (pop_cap >= 2 && lifetime_coins >= 2_500.0)
        {
            unlocked_tabs.push("fishing".to_string());
        }
        if legacy_unlocked
            || !self.unlocked_techs.is_empty()
            || (plots_cnt >= 3 && self.completed_tasks >= 3 && lifetime_coins >= 12_000.0)
        {
            unlocked_tabs.push("tech".to_string());
        }
        if legacy_unlocked
            || self.tea.total_brewed > 0
            || (plots_cnt >= 4 && self.fishing.total_catches >= 25 && tech_cnt >= 4)
        {
            unlocked_tabs.push("craft".to_string());
        }
        if legacy_unlocked
            || self.foraging.total_forages > 0
            || (pop_cap >= 3 && has_stone_hoe && tech_cnt >= 8)
        {
            unlocked_tabs.push("foraging".to_string());
        }
        if legacy_unlocked
            || self.genetics.total_breeds > 0
            || (plots_cnt >= 8
                && mastery_10_crops >= 2
                && tech_cnt >= 20
                && lifetime_coins >= 500_000.0)
        {
            unlocked_tabs.push("wonder".to_string());
        }
        unlocked_tabs
    }

    pub fn is_era1_tab_unlocked(&self, tab: &str) -> bool {
        self.era1_unlocked_tabs().iter().any(|t| t == tab)
    }

    pub fn era1_unlock_roadmap(&self) -> Vec<UnlockRoadmapItemDto> {
        let lifetime_coins = self.lifetime_coins_earned.max(self.coin_f64());
        let coins_short = BigNumber::from_f64(lifetime_coins).format_short();
        let plots_cnt = self.plots.len();
        let pop_cap = self.workforce.total_capacity;
        let tech_cnt = self.unlocked_techs.len();
        let has_stone_hoe = self.tools.tools.iter().any(|t| t.id == "hoe" && t.tier >= 1);
        let mastery_10_crops = self
            .crops
            .iter()
            .filter(|c| {
                mastery_level(self.mastery.item_xp.get(&c.id).copied().unwrap_or(0.0)) >= 10
            })
            .count();
        let unlocked = self.era1_unlocked_tabs();
        let has = |id: &str| unlocked.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "tasks".to_string(),
                tab_name: "任务旅人与竞猜".to_string(),
                unlocked: has("tasks"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/2"),
                        met: plots_cnt >= 2,
                        source_hint: Some("在「农田与节气」开垦荒地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计收获 {}/15", self.total_harvests),
                        met: self.total_harvests >= 15,
                        source_hint: Some("收获成熟作物即可累计".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "fishing".to_string(),
                tab_name: "溪畔垂钓".to_string(),
                unlocked: has("fishing"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("人口上限 {pop_cap}/2"),
                        met: pop_cap >= 2,
                        source_hint: Some("点击顶部人口栏扩建居所".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计铜钱 {coins_short}/2.5k"),
                        met: lifetime_coins >= 2_500.0,
                        source_hint: Some("在集市出售作物换取铜钱".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "tech".to_string(),
                tab_name: "农学科技".to_string(),
                unlocked: has("tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/3"),
                        met: plots_cnt >= 3,
                        source_hint: Some("在「农田与节气」开垦第 3 块地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("完成任务 {}/3", self.completed_tasks),
                        met: self.completed_tasks >= 3,
                        source_hint: Some("在「任务旅人与竞猜」交付迷你任务".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计铜钱 {coins_short}/12k"),
                        met: lifetime_coins >= 12_000.0,
                        source_hint: Some("出售作物或鱼获累计铜钱".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "craft".to_string(),
                tab_name: "工具晒茶与生态".to_string(),
                unlocked: has("craft"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/4"),
                        met: plots_cnt >= 4,
                        source_hint: Some("在「农田与节气」开垦第 4 块地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计垂钓 {}/25", self.fishing.total_catches),
                        met: self.fishing.total_catches >= 25,
                        source_hint: Some("在「溪畔垂钓」派驻人力自动垂钓".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {tech_cnt}/4"),
                        met: tech_cnt >= 4,
                        source_hint: Some("在「农学科技」研发任意 4 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "foraging".to_string(),
                tab_name: "荒野采集与伴侣".to_string(),
                unlocked: has("foraging"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("人口上限 {pop_cap}/3"),
                        met: pop_cap >= 3,
                        source_hint: Some("点击顶部人口栏扩建居所".to_string()),
                    },
                    UnlockConditionDto {
                        label: "石制锄头".to_string(),
                        met: has_stone_hoe,
                        source_hint: Some("在「工具晒茶与生态」将锄头锻造至石制".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {tech_cnt}/8"),
                        met: tech_cnt >= 8,
                        source_hint: Some("在「农学科技」研发任意 8 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "wonder".to_string(),
                tab_name: "育种嫁接与盆景".to_string(),
                unlocked: has("wonder"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/8"),
                        met: plots_cnt >= 8,
                        source_hint: Some("在「农田与节气」开垦至 8 块地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("Lv.10作物 {mastery_10_crops}/2"),
                        met: mastery_10_crops >= 2,
                        source_hint: Some("反复种植收获提升 2 种作物熟练度".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {tech_cnt}/20"),
                        met: tech_cnt >= 20,
                        source_hint: Some("在「农学科技」研发 20 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计铜钱 {coins_short}/500k"),
                        met: lifetime_coins >= 500_000.0,
                        source_hint: Some("多品类种植与垂钓采集累计铜钱".to_string()),
                    },
                ],
            },
        ]
    }

    fn reclaim_gate_for(&self, target_plot_id: u32) -> CapabilityGate {
        let (_, _, min_hoe_tier) = reclaim_plot_spec(target_plot_id);
        if min_hoe_tier == 0 {
            CapabilityGate::None
        } else {
            CapabilityGate::ToolTier {
                tool_id: "hoe".to_string(),
                min_tier: min_hoe_tier,
            }
        }
    }

    fn is_gate_met(&self, gate: &CapabilityGate) -> bool {
        let ctx = CapabilityContext {
            tools: &self.tools,
            unlocked_techs: &self.unlocked_techs,
            compendium_count: self.compendium_discovered_total(),
            plots_count: self.plots.len(),
            housing_level: self.workforce.housing_level,
        };
        gate.is_met(&ctx)
    }

    fn complete_reclaim_plot(&mut self, target_plot_id: u32) {
        if self.plots.len() >= MAX_PLOTS {
            return;
        }
        let next_id = target_plot_id.max((self.plots.len() + 1) as u32);
        let terrain = if next_id >= 11 && (self.rng.next_u32() % 10) < 6 {
            MicroTerrain::Chernozem
        } else {
            MicroTerrain::from_plot_id(next_id)
        };
        self.plots.push(PlotState {
            plot_id: next_id,
            crop_id: "wheat".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 90.0,
            moisture: 90.0,
            ph: 6.8,
            microbe: 80.0,
            last_category: Some(CropCategory::Grain),
            rotation_streak: 0,
            terrain,
            land_tier: 0,
            intercrop: IntercropKind::None,
        });
        let _ = self.workforce.allocations.remove("reclaim");
        let msg = format!("开垦竣工：新增地块 #{next_id}（{}）", terrain.label());
        self.push_event(msg, Some("fx_unlock"));
    }

    fn compendium_candidates(&self) -> Vec<(String, String, String, String)> {
        let mut out = Vec::with_capacity(264);
        for c in &self.crops {
            out.push((
                format!("crop:{}", c.id),
                "crop".to_string(),
                c.name.clone(),
                format!("属于「{}」分类，集市购种或播种收获即可收录", c.category.label()),
            ));
        }
        for f in &self.fish {
            out.push((
                format!("fish:{}", f.id),
                "fish".to_string(),
                f.name.clone(),
                format!("在「{}」钓点挂机垂钓有机会捕获", f.spot_id),
            ));
        }
        for it in &self.forage_items {
            out.push((
                format!("forage:{}", it.id),
                "forage".to_string(),
                it.name.clone(),
                format!("前往荒野「{}」采集带探索可发现", it.zone_id),
            ));
        }
        for ins in &self.insects {
            out.push((
                format!("insect:{}", ins.id),
                "insect".to_string(),
                ins.name.clone(),
                format!("{}；耕作收获或建诱虫灯可捕获", ins.rarity.label()),
            ));
        }
        for t in &self.tea_defs {
            out.push((
                format!("tea:{}", t.id),
                "tea".to_string(),
                t.name.clone(),
                format!("在工坊晒茶区冲泡「{}」即可点亮", t.name),
            ));
        }
        out
    }

    fn compendium_discovered_set(&self) -> Vec<String> {
        let mut set = Vec::new();
        for id in &self.discovered_crops {
            set.push(format!("crop:{id}"));
        }
        for id in &self.fishing.discovered_fish {
            set.push(format!("fish:{id}"));
        }
        for id in &self.foraging.discovered_items {
            set.push(format!("forage:{id}"));
        }
        for id in &self.ecology.discovered_insects {
            set.push(format!("insect:{id}"));
        }
        for id in &self.tea.discovered_teas {
            set.push(format!("tea:{id}"));
        }
        set
    }

    fn compendium_discovered_total(&self) -> usize {
        self.discovered_crops.len()
            + self.fishing.discovered_fish.len()
            + self.foraging.discovered_items.len()
            + self.ecology.discovered_insects.len()
            + self.tea.discovered_teas.len()
            + self.genetics.unlocked_genes.len()
            + (self.fishing.journal_fragments as usize)
    }

    fn milestone_progress(&self, metric: MilestoneMetric) -> u64 {
        match metric {
            MilestoneMetric::HarvestCount => self.total_harvests,
            MilestoneMetric::FishCatches => self.fishing.total_catches,
            MilestoneMetric::ForageCount => self.foraging.total_forages,
            MilestoneMetric::ItemsSold => self.inventory.total_sold_count,
            MilestoneMetric::TechsUnlocked => self.unlocked_techs.len() as u64,
            MilestoneMetric::TasksCompleted => self.completed_tasks,
            MilestoneMetric::CompendiumCount => self.compendium_discovered_total() as u64,
            MilestoneMetric::WonderActivity => {
                self.genetics.total_breeds
                    + self.events_state.travelers_hosted
                    + self.events_state.guess.wins
                    + self.tea.total_brewed
            }
        }
    }

    fn check_inspirations(&mut self) {
        let bagua = evaluate_grid(&self.totem_grid, &self.totem_defs).bagua_resonance;
        let has_steel_tool = self.tools.tools.iter().any(|t| t.tier >= 2);
        let comp_total = self.compendium_discovered_total();
        let mut newly_unlocked: Vec<(String, String)> = Vec::new();

        for insp in &self.inspirations {
            if self.unlocked_inspirations.contains(&insp.id) {
                continue;
            }
            let met = match insp.id.as_str() {
                "insp_first_harvest" => self.total_harvests >= 1,
                "insp_plots_9" => self.plots.len() >= 9,
                "insp_rice_fish" => self.ecology.rice_fish_harvests >= 1,
                "insp_mushroom" => self.ecology.understory_mushroom_harvests >= 1,
                "insp_bagua" => bagua,
                "insp_all_crops" => self.discovered_crops.len() >= 15,
                "insp_winter_bonsai" => self.bonsai.winter_immunity,
                "insp_travelers" => self.events_state.travelers_hosted >= 5,
                "insp_tasks" => self.completed_tasks >= 10,
                "insp_abyss_slate" => self.fishing.mystery_slates >= 1,
                "insp_fish_100" => self.fishing.total_catches >= 100,
                "insp_forage_50" => self.foraging.total_forages >= 50,
                "insp_tool_steel" => has_steel_tool,
                "insp_tea_5" => self.tea.total_brewed >= 3,
                "insp_gene_5" => self.genetics.unlocked_genes.len() >= 3,
                "insp_guess_3" => self.events_state.guess.wins >= 1,
                "insp_warehouse_up" => self.inventory.upgrade_level >= 1,
                "insp_insects_10" => self.ecology.discovered_insects.len() >= 8,
                "insp_journal_ch3" => self.fishing.journal_chapters() >= 1,
                "insp_comp_all" => comp_total >= 40,
                _ => false,
            };
            if met {
                newly_unlocked.push((insp.id.clone(), insp.name.clone()));
            }
        }

        for (id, name) in newly_unlocked {
            self.unlocked_inspirations.push(id);
            self.push_event(format!("灵感顿悟: {name} (全局产率 +4%)"), Some("fx_inspiration"));
        }
    }

    fn advance_task_progress(&mut self, kind: MiniTaskKind, amount: u32) {
        for task in &mut self.active_tasks {
            if task.kind == kind {
                task.progress = task.progress.saturating_add(amount).min(task.target);
            }
        }
    }

    fn coin_f64(&self) -> f64 {
        self.resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero)
            .to_f64_clamped()
    }

    fn step(&mut self, dt_secs: f64) {
        let before = self.coin_f64();
        self.step_inner(dt_secs);
        let after = self.coin_f64();
        if after > before {
            self.lifetime_coins_earned += after - before;
        }
    }

    fn step_inner(&mut self, dt_secs: f64) {
        self.world_time_secs += dt_secs;
        let term = current_solar_term(self.world_time_secs, &self.solar_terms).clone();
        if term.index != self.last_solar_index {
            let prev_season = self
                .solar_terms
                .get(self.last_solar_index)
                .map(|s| s.season.as_str())
                .unwrap_or("");
            let season_changed = prev_season != term.season;
            self.inventory.on_solar_term_change(season_changed);
            self.last_solar_index = term.index;
        }
        self.inventory.advance_sapling_restock(dt_secs);
        self.inventory.ensure_starter_seeds();
        if let Some(weather_ev) = advance_weather(&mut self.weather, dt_secs, &mut self.rng) {
            self.push_event(weather_ev, Some("fx_weather"));
            if let Some((won, coins, flux)) =
                settle_weather_guess(&mut self.events_state.guess, self.weather.current, &mut self.rng)
            {
                let coin = self
                    .resources
                    .entry("coin".to_string())
                    .or_insert_with(BigNumber::zero);
                *coin = coin.add(BigNumber::from_f64(coins as f64));
                self.offline_flux_secs =
                    (self.offline_flux_secs + flux).min(MAX_OFFLINE_FLUX_SECS);
                let msg = if won {
                    format!("农谚气象竞猜命中! +{coins} 铜钱, +{flux:.0}s 沙漏")
                } else {
                    format!("气象竞猜未中，获安慰奖 +{coins} 铜钱")
                };
                self.push_event(msg, Some("fx_guess"));
            }
        }

        let protected = self.weather.defenses.is_protected(self.weather.current);
        let winter_immune = self.bonsai.winter_immunity;
        let (weather_speed_mult, weather_moisture_delta, weather_fertility_delta): (f64, f64, f64) =
            match (self.weather.current, protected) {
                (WeatherKind::Drought, false) => (0.95, -0.25, 0.0),
                (WeatherKind::Rainstorm, _) => (1.0, 0.5, -0.03),
                (WeatherKind::Frost, false) => {
                    if winter_immune {
                        (1.0, 0.0, 0.0)
                    } else {
                        (0.85, 0.0, 0.0)
                    }
                }
                (WeatherKind::Gale, false) => (0.90, -0.05, 0.0),
                (WeatherKind::DenseFog, _) => (0.92, 0.08, 0.0),
                (WeatherKind::Hail, false) => (0.80, 0.05, -0.04),
                _ => (1.0, 0.0, 0.0),
            };

        let hanging_gardens =
            self.era5.unlocked && self.era5.wonders.hanging_gardens_completed();
        let weather_speed_mult = if hanging_gardens {
            weather_speed_mult.max(1.0)
        } else {
            weather_speed_mult
        };
        let weather_moisture_delta = if hanging_gardens {
            weather_moisture_delta.max(0.0)
        } else {
            weather_moisture_delta
        };
        let weather_fertility_delta = if hanging_gardens {
            weather_fertility_delta.max(0.0)
        } else {
            weather_fertility_delta
        };

        let rate = self.current_rate_f64();
        let gain = BigNumber::from_f64(rate * dt_secs);
        let entry = self
            .resources
            .entry("wheat".to_string())
            .or_insert_with(BigNumber::zero);
        *entry = entry.add(gain);

        let manure_active = self.era2.unlocked && self.era2.trusteeship.manure_buff_active;
        let speed_mult = self.focus_tier_multiplier()
            * if self.overdrive_secs > 0.0 { 2.0 } else { 1.0 }
            * if self.irrigation_tier == 1 { 0.85 } else { 1.0 }
            * if manure_active { MANURE_YIELD_MULTIPLIER } else { 1.0 }
            * if self.era4.unlocked {
                self.era4.steam.era1_farm_feedback_multiplier()
            } else {
                1.0
            }
            * if self.era5.unlocked {
                self.era5.industry_railway.era1_farm_feedback_multiplier()
            } else {
                1.0
            };
        let eff_weather_moisture = match (self.weather.current, self.irrigation_tier) {
            (WeatherKind::Drought, 2) => weather_moisture_delta * 0.5,
            (WeatherKind::Drought, 3) => 0.0,
            _ => weather_moisture_delta,
        };
        let tend_cap = self.farm_tend_capacity();
        for (idx, plot) in self.plots.iter_mut().enumerate() {
            if manure_active {
                plot.fertility = MANURE_FERTILITY_LOCK;
            }
            if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                let plot_speed_mult = if hanging_gardens && plot.rotation_streak >= 1 {
                    speed_mult * 2.0
                } else {
                    speed_mult
                };
                advance_plot(
                    plot,
                    crop,
                    &term,
                    plot_speed_mult,
                    weather_speed_mult,
                    eff_weather_moisture,
                    weather_fertility_delta,
                    dt_secs,
                    idx < tend_cap,
                );
                apply_irrigation_tier_to_plot(plot, self.irrigation_tier);
            }
        }
        if tend_cap > 0 {
            let secs_per_plot = self.auto_harvest_secs_per_plot();
            self.farm_auto_harvest_accum_secs += dt_secs;
            while self.farm_auto_harvest_accum_secs >= secs_per_plot {
                let ready_plot_id = self
                    .plots
                    .iter()
                    .take(tend_cap)
                    .find(|p| p.ready_count > 0)
                    .map(|p| p.plot_id);
                if let Some(pid) = ready_plot_id {
                    self.farm_auto_harvest_accum_secs -= secs_per_plot;
                    let _ = self.harvest_plots_internal(Some(pid), &format!("自动收割#{pid}"), false);
                } else {
                    self.farm_auto_harvest_accum_secs =
                        self.farm_auto_harvest_accum_secs.min(secs_per_plot);
                    break;
                }
            }
        } else {
            self.farm_auto_harvest_accum_secs = 0.0;
        }

        if let Some(mut reclaim) = self.reclaim_queue.active.take() {
            let workers = self.workforce.allocated_on("reclaim");
            if workers > 0 {
                let focus_boost = if self.focus_energy >= 70.0 { 2.0 } else { 1.0 };
                let step_dt = dt_secs * WorkforcePool::coop_speed_multiplier(workers) * focus_boost;
                reclaim.elapsed_secs += step_dt;
            }
            if reclaim.elapsed_secs >= reclaim.duration_secs {
                self.complete_reclaim_plot(reclaim.target_plot_id);
            } else {
                self.reclaim_queue.active = Some(reclaim);
            }
        }

        self.tools.advance_sharpness(self.focus_energy, dt_secs);
        if let Some(mut forge) = self.tools.active_forge.take() {
            let workers = self.workforce.allocated_on("forging");
            if workers > 0 {
                forge.elapsed_secs += dt_secs * WorkforcePool::coop_speed_multiplier(workers);
            }
            if forge.elapsed_secs >= forge.duration_secs {
                if let Some(prog) = self.tools.tools.iter_mut().find(|t| t.id == forge.tool_id) {
                    prog.tier = forge.target_tier;
                }
                let _ = self.workforce.allocations.remove("forging");
                let tool_name = self
                    .tool_defs
                    .iter()
                    .find(|d| d.id == forge.tool_id)
                    .map(|d| d.name.as_str())
                    .unwrap_or(&forge.tool_id);
                self.push_event(
                    format!(
                        "{} 锻造完成，晋升为「{}」!",
                        tool_name,
                        tool_tier_label(forge.target_tier)
                    ),
                    Some("fx_unlock"),
                );
            } else {
                self.tools.active_forge = Some(forge);
            }
        }

        let refill_ids = advance_tea(&mut self.tea, dt_secs);
        for tid in refill_ids {
            let used_dried = if let Some(cnt) = self.tea.dried_stock.get_mut(&tid) {
                if *cnt > 0 {
                    *cnt -= 1;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if used_dried {
                if let Some(def) = self.tea_defs.iter().find(|t| t.id == tid).cloned() {
                    if self.tea.active_tea_id.is_none() {
                        self.tea.active_tea_id = Some(def.id.clone());
                        self.tea.remaining_secs = def.duration_secs;
                    } else if self.tea.second_tea_id.is_none() {
                        self.tea.second_tea_id = Some(def.id.clone());
                        self.tea.second_remaining_secs = def.duration_secs;
                    }
                    self.tea.total_brewed += 1;
                }
            } else if let Some(def) = self.tea_defs.iter().find(|t| t.id == tid).cloned() {
                let cost = BigNumber::from_f64(def.cost as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    if self.tea.active_tea_id.is_none() {
                        self.tea.active_tea_id = Some(def.id.clone());
                        self.tea.remaining_secs = def.duration_secs;
                    } else if self.tea.second_tea_id.is_none() {
                        self.tea.second_tea_id = Some(def.id.clone());
                        self.tea.second_remaining_secs = def.duration_secs;
                    }
                    self.tea.total_brewed += 1;
                }
            }
        }

        if self.ecology.trap_lamp_built {
            self.ecology.trap_progress_secs += dt_secs;
            while self.ecology.trap_progress_secs >= INSECT_TRAP_INTERVAL_SECS {
                self.ecology.trap_progress_secs -= INSECT_TRAP_INTERVAL_SECS;
                if let Some((ins, newly)) = try_discover_insect(
                    &mut self.ecology,
                    &self.insects,
                    term.name == "惊蛰",
                    true,
                    &mut self.rng,
                ) {
                    if newly {
                        self.push_event(
                            format!("诱虫灯捕获新昆虫: {}", ins.name),
                            Some("fx_insect"),
                        );
                    }
                }
            }
        }
        let totem_bonus = evaluate_grid(&self.totem_grid, &self.totem_defs);
        let (_, tea_fish_mult, tea_forage_mult, _) =
            active_tea_multipliers(&self.tea, &self.tea_defs);

        let fish_workers = self.workforce.allocated_on("fishing");
        if fish_workers > 0 || self.endgame.farm_manager_enabled {
            let fish_coop = if fish_workers > 0 {
                WorkforcePool::coop_speed_multiplier(fish_workers)
            } else {
                1.0
            };
            let fish_speed = self.stats.evaluate("fishing", 1.0)
                * self.companions_state.fishing_multiplier()
                * self.tools.fishing_multiplier(&self.affixes)
                * totem_bonus.fishing_mult
                * tea_fish_mult
                * fish_coop;
            let spot_env_mult = match self.fishing.active_spot_id.as_str() {
                "storm_rapids" if self.weather.current == WeatherKind::Rainstorm => 1.8,
                "foggy_river"
                    if self.weather.current == WeatherKind::DenseFog || term.season == "冬" =>
                {
                    1.6
                }
                "underground_river" if term.name == "大雪" => 1.4,
                _ => 1.0,
            };
            let catches = advance_fishing(
                &mut self.fishing,
                &self.spots,
                &self.fish,
                &self.baits,
                fish_speed,
                spot_env_mult,
                self.focus_energy,
                dt_secs,
                &mut self.rng,
            );
            if !catches.is_empty() {
                let mastery_mult = self.mastery.global_multiplier();
                let mut overflow_coins = 0.0;
                for c in &catches {
                    self.mastery.add_xp(&c.fish_id, 15.0);
                    if !c.is_bottle {
                        let (_stored, overflow) = self.inventory.add_item(&c.fish_id, 1);
                        if overflow > 0 {
                            overflow_coins += (overflow as f64) * c.value * mastery_mult;
                        }
                    } else {
                        overflow_coins += c.value * mastery_mult;
                    }
                    if c.newly_discovered {
                        self.push_event(format!("垂钓解锁新图鉴: {}", c.fish_name), Some("fx_fish"));
                    }
                }
                if overflow_coins > 0.0 {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(overflow_coins));
                }
                self.advance_task_progress(MiniTaskKind::FishCount, catches.len() as u32);
            }
        }

        let forage_workers = self.workforce.allocated_on("foraging");
        if forage_workers > 0 || self.endgame.farm_manager_enabled {
            let forage_coop = if forage_workers > 0 {
                WorkforcePool::coop_speed_multiplier(forage_workers)
            } else {
                1.0
            };
            let forage_speed = self.companions_state.foraging_multiplier()
                * self.tools.foraging_multiplier(&self.affixes)
                * totem_bonus.foraging_mult
                * tea_forage_mult
                * forage_coop
                * (1.0 + 0.35 * (self.focus_energy / 100.0));
            let post_rain = self.weather.post_rain_mushroom_secs > 0.0;
            let forage_drops = advance_foraging(
                &mut self.foraging,
                &self.forage_zones,
                &self.forage_items,
                forage_speed,
                post_rain,
                dt_secs,
                &mut self.rng,
            );
            if !forage_drops.is_empty() {
                let mastery_mult = self.mastery.global_multiplier();
                let mut overflow_coins = 0.0;
                for d in &forage_drops {
                    self.mastery.add_xp(&d.item_id, 10.0);
                    let (_stored, overflow) = self.inventory.add_item(&d.item_id, d.qty);
                    if overflow > 0 {
                        overflow_coins += (overflow as f64) * d.value * mastery_mult;
                    }
                    if d.newly_discovered {
                        self.push_event(format!("荒野采集发现: {}", d.item_name), Some("fx_forage"));
                    }
                }
                if (self.rng.next_u32() % 100) < 15 {
                    self.compendium_state.add_clue("clue_forage", 1);
                }
                if overflow_coins > 0.0 {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(overflow_coins));
                }
            }
        }

        let comp_fetches = advance_companions(
            &mut self.companions_state,
            &self.companion_defs,
            self.focus_energy,
            dt_secs,
            &mut self.rng,
        );
        if !comp_fetches.is_empty() {
            let mut total_comp_coins = 0.0;
            for f in &comp_fetches {
                let (_stored, overflow) = self.inventory.add_item(&f.item_id, 1);
                total_comp_coins += f.coins_bonus + if overflow > 0 { 25.0 } else { 0.0 };
                if f.grants_seed && !self.crops.is_empty() {
                    let s_idx = (self.rng.next_u32() as usize) % self.crops.len();
                    let seed_id = self.crops[s_idx].id.clone();
                    self.inventory.add_seed(&seed_id, 1);
                }
                if f.catches_insect {
                    let _ = try_discover_insect(
                        &mut self.ecology,
                        &self.insects,
                        term.name == "惊蛰",
                        true,
                        &mut self.rng,
                    );
                }
                self.push_event(
                    format!("{} 衔回 {} (+{:.0}铜钱)", f.companion_name, f.item_name, f.coins_bonus),
                    Some("fx_companion"),
                );
            }
            if total_comp_coins > 0.0 {
                let coin = self
                    .resources
                    .entry("coin".to_string())
                    .or_insert_with(BigNumber::zero);
                *coin = coin.add(BigNumber::from_f64(total_comp_coins));
            }
        }

        let breeding_workers = self.workforce.allocated_on("breeding");
        if breeding_workers > 0 || self.endgame.farm_manager_enabled {
            let breed_coop = if breeding_workers > 0 {
                WorkforcePool::coop_speed_multiplier(breeding_workers)
            } else {
                1.0
            };
            advance_genetics(&mut self.genetics, self.focus_energy, dt_secs * breed_coop);
        }
        if advance_bonsai(&mut self.bonsai, dt_secs, self.focus_energy, term.season == "冬")
            && self.is_era1_tab_unlocked("wonder")
        {
            self.push_event(
                format!("案头盆景晋升至 Lv.{}!", self.bonsai.stage),
                Some("fx_bonsai"),
            );
        }
        if self.is_era1_tab_unlocked("tasks") {
            let traveler_dt = if self.companions_state.is_pigeon_unlocked() {
                dt_secs * 1.35
            } else {
                dt_secs
            };
            if let Some(tr_ev) =
                advance_events(&mut self.events_state, &self.travelers, traveler_dt, &mut self.rng)
            {
                self.push_event(tr_ev, Some("fx_traveler"));
            }
        }

        if self.endgame.farm_manager_unlocked && self.endgame.farm_manager_enabled {
            self.endgame.auto_manage_accum_secs += dt_secs;
            if self.endgame.auto_manage_accum_secs >= 30.0 {
                self.endgame.auto_manage_accum_secs = 0.0;
                for plot in &mut self.plots {
                    if plot.moisture < 70.0 {
                        plot.moisture = 100.0;
                    }
                }
                let has_ready = self.plots.iter().any(|p| p.ready_count > 0);
                if has_ready {
                    let mastery_mult = self.mastery.global_multiplier();
                    let sat_active = self.market_saturation_active();
                    for plot in &mut self.plots {
                        if plot.ready_count > 0 {
                            if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                                let qty = ((plot.ready_count as f64) * crop.base_yield).round().max(1.0) as u64;
                                let (_stored, overflow) = self.inventory.add_item(&crop.id, qty);
                                if overflow > 0 {
                                    let sat_mult = self.inventory.saturation_multiplier(&crop.id, sat_active);
                                    let gain = (overflow as f64) * crop.base_price * sat_mult * mastery_mult;
                                    let coin = self
                                        .resources
                                        .entry("coin".to_string())
                                        .or_insert_with(BigNumber::zero);
                                    *coin = coin.add(BigNumber::from_f64(gain));
                                }
                            }
                            plot.ready_count = 0;
                        }
                    }
                    self.total_harvests += 1;
                }
                if self.inventory.used_count() * 100 >= self.inventory.capacity.max(1) * 85 {
                    let _ = self.apply_command(GameCommand::SellAll { category: None });
                }
            }
        }

        if self.era6.unlocked {
            let orchard_units = self.era1_orchard_carbon_units();
            let era5_wonders = self.era5.wonders.completed_wonders_count();
            let total_compendium = self.total_game_compendium_count();
            let peak_rate = self
                .era5
                .last_pounds_rate_per_sec
                .max(self.era6.last_credits_rate_per_sec)
                .max(1.0);
            self.era6.advance_era6_with_cross_era(
                dt_secs,
                self.focus_energy,
                orchard_units,
                era5_wonders,
                total_compendium,
                peak_rate,
            );
        }
        self.era6
            .prestige_timelines
            .advance_speedrun_clock(dt_secs, self.era4.unlocked);
        if self.era6.prestige_timelines.has_active_rule("morale_cap_80") {
            self.era3.civic.morale_pct = self.era3.civic.morale_pct.min(80.0);
        }

        if self.era5.unlocked {
            let counts = self.era5_museum_counts();
            self.era5
                .advance_era5_with_museum(dt_secs, self.focus_energy, counts);
        }

        if self.era4.unlocked {
            if self.focus_energy >= 80.0 {
                self.era4.add_overclock_energy((4.0 / 60.0) * dt_secs);
            }
            let focus_mult_e4 = if self.focus_energy >= 70.0 {
                3.0
            } else if self.focus_energy >= 30.0 {
                1.5
            } else {
                1.0
            };
            let is_winter_e4 =
                current_solar_term(self.world_time_secs, &self.solar_terms).season == "冬";
            self.era4
                .step_era4(dt_secs, focus_mult_e4, self.focus_energy, is_winter_e4);
        }

        if self.era3.unlocked {
            if self.focus_energy >= 80.0 {
                self.era3.add_collective_flow((3.0 / 60.0) * dt_secs);
            }
            if self.era3.village_overdrive_secs > 0.0 {
                self.era3.village_overdrive_secs =
                    (self.era3.village_overdrive_secs - dt_secs).max(0.0);
            }
            if self.era3.militia_inspire_secs > 0.0 {
                self.era3.militia_inspire_secs =
                    (self.era3.militia_inspire_secs - dt_secs).max(0.0);
            }
            let focus_mult_e3 = if self.focus_energy >= 70.0 {
                2.5
            } else if self.focus_energy >= 30.0 {
                1.5
            } else {
                1.0
            };
            let season_e3 = match current_solar_term(self.world_time_secs, &self.solar_terms)
                .season
                .as_str()
            {
                "春" => "spring",
                "夏" => "summer",
                "秋" => "autumn",
                "冬" => "winter",
                other => other,
            };
            let era2_dish_variety = self.era2.kitchen.discovered_dishes.len();
            let ceramic_jars =
                self.era3
                    .step_era3(dt_secs, focus_mult_e3, season_e3, era2_dish_variety);
            if ceramic_jars > 0 && self.era2.unlocked {
                *self
                    .era2
                    .goods
                    .entry("ceramic_aging_jar".to_string())
                    .or_insert(0) += ceramic_jars;
                self.era2.trusteeship.raw_craft_supply_pool += (ceramic_jars as f64) * 2.0;
            }
        }

        self.check_inspirations();
        if self.era2.unlocked {
            if self.focus_energy >= 80.0 {
                let craft_rate_mult = if self.era2.manor.has_style_set("style_04") {
                    1.12
                } else {
                    1.0
                };
                self.era2.craftsmanship_energy = (self.era2.craftsmanship_energy
                    + (2.0 / 60.0) * craft_rate_mult * dt_secs)
                    .min(MAX_CRAFTSMANSHIP_ENERGY);
            }
            if self.era2.workshop_overdrive_secs > 0.0 {
                self.era2.workshop_overdrive_secs =
                    (self.era2.workshop_overdrive_secs - dt_secs).max(0.0);
            }
            let item_meta: HashMap<String, (ItemCategory, f64)> = self
                .era2
                .unlocked
                .then(|| {
                    self.inventory
                        .items
                        .keys()
                        .filter_map(|k| self.resolve_item_meta(k).map(|(_, c, p)| (k.clone(), (c, p))))
                        .collect()
                })
                .unwrap_or_default();
            let (silver_from_trusteeship, manure_triggered) = advance_trusteeship(
                &mut self.era2.trusteeship,
                &mut self.inventory,
                |k| item_meta.get(k).copied(),
                self.era2.livestock.barns.len(),
                dt_secs,
            );
            if silver_from_trusteeship > 0.0 {
                self.era2.add_silver(silver_from_trusteeship);
            }
            if manure_triggered {
                self.push_event(
                    "牧场厩肥回流农田，肥力永久锁定 100% 且时代 1 基础产率 +30%".to_string(),
                    Some("fx_era2"),
                );
            }
            if self.era2.trusteeship.manure_buff_active {
                for plot in &mut self.plots {
                    plot.fertility = MANURE_FERTILITY_LOCK;
                }
            }
            let pasture_workers = self.era2.workforce.allocated_on("pasture");
            let breeding_workers = self.era2.workforce.allocated_on("livestock_breeding");
            let (kitchen_speed_mult, _, _, _) =
                kitchen_active_multipliers(&self.era2.kitchen, self.tea.remaining_secs > 0.0);
            let era2_trial_speed = if self
                .era2
                .progression
                .completed_trials
                .iter()
                .any(|t| t == "trial_winter")
            {
                1.25
            } else {
                1.0
            };
            let trial_noble_mult = if self
                .era2
                .progression
                .completed_trials
                .iter()
                .any(|t| t == "trial_noble")
            {
                1.20
            } else {
                1.0
            };
            let trial_pureblood_mult = if self
                .era2
                .progression
                .completed_trials
                .iter()
                .any(|t| t == "trial_pureblood")
            {
                1.30
            } else {
                1.0
            };
            let has_aura_10 = self.era2.greenhouse.has_aura("aura_10");
            let active_synergy_count = self.era2_active_synergies_count();
            let era2_focus_mult = self.focus_tier_multiplier()
                * if self.era2.workshop_overdrive_secs > 0.0 {
                    2.0
                } else {
                    1.0
                }
                * kitchen_speed_mult
                * self.era2.greenhouse.logistics_speed_multiplier()
                * self.era2.manor.comfort_worker_multiplier_with_aura(has_aura_10)
                * ManorState::synergy_efficiency_multiplier(active_synergy_count)
                * self.era2.progression.tech_multiplier()
                * self.era2.progression.inspiration_multiplier()
                * era2_trial_speed;
            let feed_cost_mult = if self.era2.greenhouse.has_aura("aura_06") {
                0.75
            } else {
                1.0
            };
            let livestock_yield_mult = (if self.era2.manor.has_style_set("style_01") {
                1.12
            } else {
                1.0
            }) * trial_pureblood_mult;
            let mut silver_f64 = self.era2.silver_coins.to_f64_clamped();
            let (_harvested, ls_events) = advance_livestock_with_bonus(
                &mut self.era2.livestock,
                &mut self.era2.goods,
                &mut self.era2.trusteeship.raw_feed_supply_pool,
                &mut silver_f64,
                pasture_workers,
                breeding_workers,
                era2_focus_mult,
                feed_cost_mult,
                livestock_yield_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(silver_f64.max(0.0));
            for ev in ls_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let workshops_workers = self.era2.workforce.allocated_on("workshops");
            let mut ws_silver = self.era2.silver_coins.to_f64_clamped();
            let ws_focus_mult = era2_focus_mult
                * if self.era2.manor.has_style_set("style_08") {
                    1.12
                } else {
                    1.0
                };
            let ws_events = advance_workshops(
                &mut self.era2.workshops,
                &mut self.era2.goods,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut self.era2.trusteeship.raw_feed_supply_pool,
                &mut ws_silver,
                workshops_workers,
                self.focus_energy,
                ws_focus_mult,
                dt_secs,
                &mut self.rng,
            );
            self.era2.silver_coins = BigNumber::from_f64(ws_silver.max(0.0));
            for ev in ws_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let cellar_workers = self.era2.workforce.allocated_on("cellar");
            let mut cl_silver = self.era2.silver_coins.to_f64_clamped();
            let cellar_dt = if self.era2.greenhouse.has_aura("aura_03") {
                dt_secs * 1.20
            } else {
                dt_secs
            };
            let (cellar_earned, cl_events) = advance_cellar(
                &mut self.era2.cellar,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut cl_silver,
                &mut self.era2.reputation,
                cellar_workers,
                cellar_dt,
                &mut self.rng,
            );
            self.era2.silver_coins = BigNumber::from_f64(cl_silver.max(0.0));
            if cellar_earned > 0.0 {
                let style_02_mult = if self.era2.manor.has_style_set("style_02") {
                    1.12
                } else {
                    1.0
                };
                let e6_crop_mult = self.era6.farm_university.era2_culinary_cellar_multiplier();
                self.era2.add_silver(cellar_earned * style_02_mult * e6_crop_mult);
            }
            for ev in cl_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let kitchen_workers = self.era2.workforce.allocated_on("kitchen");
            let mut kt_silver = self.era2.silver_coins.to_f64_clamped();
            let e6_kitchen_mult = self.era6.farm_university.era2_culinary_cellar_multiplier();
            let kt_events = advance_kitchen(
                &mut self.era2.kitchen,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut kt_silver,
                kitchen_workers,
                era2_focus_mult * e6_kitchen_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(kt_silver.max(0.0));
            for ev in kt_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let crafts_workers = self.era2.workforce.allocated_on("crafts");
            let mut cr_silver = self.era2.silver_coins.to_f64_clamped();
            advance_crafts(
                &mut self.era2.crafts,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut cr_silver,
                crafts_workers,
                era2_focus_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(cr_silver.max(0.0));

            let gh_workers = self.era2.workforce.allocated_on("greenhouse");
            let mut gh_silver = self.era2.silver_coins.to_f64_clamped();
            let gh_focus_mult = era2_focus_mult
                * if self.era2.manor.has_style_set("style_06") {
                    1.12
                } else {
                    1.0
                };
            let gh_events = advance_greenhouse(
                &mut self.era2.greenhouse,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut gh_silver,
                gh_workers,
                gh_focus_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(gh_silver.max(0.0));
            for ev in gh_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let mut cm_silver = self.era2.silver_coins.to_f64_clamped();
            advance_commerce_with_mult(
                &mut self.era2.commerce,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut cm_silver,
                &mut self.era2.reputation,
                dt_secs,
                &mut self.rng,
                trial_noble_mult,
            );
            self.era2.silver_coins = BigNumber::from_f64(cm_silver.max(0.0));
            if (self.rng.next_u32() % 100) < 8 {
                let clues = default_era2_clues();
                let pick = &clues[(self.rng.next_u32() as usize) % clues.len()];
                self.era2.progression.add_clue(pick.0, 1);
            }
            self.check_era2_inspirations();
        }
        if self.focus_energy >= 80.0 {
            self.workflow_energy =
                (self.workflow_energy + (2.0 / 60.0) * dt_secs).min(MAX_WORKFLOW_ENERGY);
        }
        if self.focus_buffer_secs > 0.0 {
            self.focus_buffer_secs = (self.focus_buffer_secs - dt_secs).max(0.0);
        } else {
            // Decays 15% per minute once the 1-minute buffer window expires.
            self.focus_energy = (self.focus_energy - FOCUS_DECAY_PER_SEC * dt_secs).max(0.0);
        }
        if self.overdrive_secs > 0.0 {
            self.overdrive_secs = (self.overdrive_secs - dt_secs).max(0.0);
        }
        if self.tool_enchant_secs > 0.0 {
            self.tool_enchant_secs = (self.tool_enchant_secs - dt_secs).max(0.0);
        }
        self.revision += 1;
    }

    fn resolve_item_meta(&self, item_id: &str) -> Option<(String, ItemCategory, f64)> {
        if let Some(crop) = find_crop(&self.crops, item_id) {
            let term = current_solar_term(self.world_time_secs, &self.solar_terms);
            let mut price_mult: f64 = if term.name == "霜降" && crop.category == CropCategory::Root {
                2.0
            } else {
                1.0
            };
            if self.weather.current == WeatherKind::Frost && crop.category == CropCategory::Root {
                price_mult = price_mult.max(2.5);
            }
            if self.weather.current == WeatherKind::Drought
                && (crop.id == "sunflower" || crop.id == "sweet_potato")
            {
                price_mult *= 2.0;
            }
            return Some((
                crop.name.clone(),
                ItemCategory::Crop,
                crop.base_price * price_mult,
            ));
        }
        if let Some(fish) = self.fish.iter().find(|f| f.id == item_id) {
            let cat = if fish.asset_key.contains("curio_") {
                ItemCategory::Curio
            } else {
                ItemCategory::Fish
            };
            return Some((fish.name.clone(), cat, fish.value));
        }
        if let Some(forage) = self.forage_items.iter().find(|f| f.id == item_id) {
            return Some((forage.name.clone(), ItemCategory::Forage, forage.value));
        }
        match item_id {
            "ore_shard" => Some(("矿屑".to_string(), ItemCategory::Curio, 18.0)),
            "odd_stone" => Some(("奇石".to_string(), ItemCategory::Curio, 45.0)),
            "wild_mushroom" => Some(("野生菌菇".to_string(), ItemCategory::Curio, 28.0)),
            "matsutake" => Some(("松茸".to_string(), ItemCategory::Curio, 95.0)),
            "pure_ice_crystal" => Some(("纯净冰晶".to_string(), ItemCategory::Curio, 80.0)),
            "rare_bird_nest" => Some(("珍奇鸟巢".to_string(), ItemCategory::Curio, 120.0)),
            _ => None,
        }
    }

    fn warehouse_total_value(&self) -> (u64, f64) {
        let mastery_mult = self.mastery.global_multiplier();
        let mut sellable_count = 0u64;
        let mut total_val = 0.0f64;
        for (item_id, entry) in &self.inventory.items {
            if entry.quantity == 0 {
                continue;
            }
            if let Some((_, _, unit_price)) = self.resolve_item_meta(item_id) {
                total_val += (entry.quantity as f64) * unit_price * mastery_mult;
                if !entry.locked {
                    sellable_count += entry.quantity;
                }
            }
        }
        (sellable_count, total_val)
    }

    fn push_event(&mut self, text: String, fx_event: Option<&str>) {
        if self.events.len() >= MAX_EVENT_LOG_LEN {
            self.events.pop_back();
        }
        let level = match fx_event {
            Some("fx_unlock") | Some("fx_bottle") | Some("fx_rare") | Some("fx_auction")
            | Some("fx_breeding") => "gold",
            Some("fx_harvest") | Some("fx_sell") | Some("fx_task") | Some("fx_forage")
            | Some("fx_fish") => "sage",
            Some("fx_weather") | Some("fx_guess") | Some("fx_tech") | Some("fx_tea") => "blue",
            _ => {
                if text.contains("传世")
                    || text.contains("异色")
                    || text.contains("纯血")
                    || text.contains("解锁")
                    || text.contains("拍卖")
                    || text.contains("沙龙")
                    || text.contains("博览会")
                {
                    "gold"
                } else if text.contains("售出")
                    || text.contains("收获")
                    || text.contains("出窖")
                    || text.contains("任务")
                {
                    "sage"
                } else if text.contains("节气") || text.contains("自动") || text.contains("离线") {
                    "blue"
                } else {
                    "muted"
                }
            }
        };
        let target_tab = if text.contains("酒窖") || text.contains("陈酿") || text.contains("出窖")
        {
            "cellar"
        } else if text.contains("拍卖") || text.contains("沙龙") || text.contains("订单") {
            "commerce"
        } else if text.contains("牧场") || text.contains("血统") || text.contains("幼崽") {
            "livestock"
        } else if text.contains("加工") || text.contains("石磨") || text.contains("榨油") {
            "workshops"
        } else if text.contains("料理") || text.contains("灶台") {
            "kitchen"
        } else if text.contains("工艺") || text.contains("铭刻") {
            "crafts"
        } else if text.contains("温室") || text.contains("香氛") || text.contains("蜂") {
            "greenhouse"
        } else if text.contains("宅院") || text.contains("家具") {
            "manor"
        } else if text.contains("总仓") || text.contains("溢出品") {
            "warehouse"
        } else if text.contains("垂钓") || text.contains("漂流瓶") || text.contains("钓") {
            "fishing"
        } else if text.contains("采集") || text.contains("伴侣") {
            "foraging"
        } else if text.contains("任务") || text.contains("旅人") || text.contains("竞猜") {
            "tasks"
        } else if text.contains("图鉴") || text.contains("线索") {
            "compendium"
        } else if text.contains("科技") {
            "tech"
        } else if text.contains("集市") || text.contains("售出") || text.contains("仓库") {
            if self.era2.unlocked && !text.contains("铜钱") {
                "warehouse"
            } else {
                "inventory"
            }
        } else {
            "farming"
        };
        self.events.push_front(EventLogItem {
            ts_ms: self.last_tick_ms,
            text,
            fx_event: fx_event.map(ToString::to_string),
            level: Some(level.to_string()),
            target_tab: Some(target_tab.to_string()),
        });
    }

    fn plots_per_farm_worker(&self) -> usize {
        if self.unlocked_techs.len() >= 4 {
            4
        } else {
            2
        }
    }

    fn farm_tend_capacity(&self) -> usize {
        if self.endgame.farm_manager_enabled {
            MAX_PLOTS
        } else {
            (self.workforce.allocated_on("farming") as usize) * self.plots_per_farm_worker()
        }
    }

    fn sickle_harvest_secs(&self) -> f64 {
        let tier = self
            .tools
            .tools
            .iter()
            .find(|t| t.id == "sickle")
            .map(|t| t.tier)
            .unwrap_or(0);
        match tier {
            0 => 3.0,
            1 => 2.2,
            2 => 1.5,
            3 => 1.0,
            _ => 0.5,
        }
    }

    fn auto_harvest_secs_per_plot(&self) -> f64 {
        let workers = self.workforce.allocated_on("farming");
        let coop = if workers > 0 {
            WorkforcePool::coop_speed_multiplier(workers)
        } else {
            1.0
        };
        (self.sickle_harvest_secs() / coop).max(0.25)
    }

    fn harvest_plots(&mut self, only_plot_id: Option<u32>, node_group: &str) -> (bool, String) {
        self.harvest_plots_internal(only_plot_id, node_group, true)
    }

    fn harvest_plots_internal(
        &mut self,
        only_plot_id: Option<u32>,
        node_group: &str,
        emit_event: bool,
    ) -> (bool, String) {
        if let Some(pid) = only_plot_id {
            if !self.plots.iter().any(|p| p.plot_id == pid) {
                return (false, format!("未找到地块 #{pid}"));
            }
        }
        let term = current_solar_term(self.world_time_secs, &self.solar_terms).clone();
        let mastery_mult = self.mastery.global_multiplier();
        let weather_now = self.weather.current;
        let frost_shed_built = self.weather.defenses.frost_shed_built;
        let post_rain_mushroom = self.weather.post_rain_mushroom_secs > 0.0;
        let mut overflow_coins = 0.0f64;
        let mut total_units = 0u32;
        let mut stored_qty = 0u64;
        let mut bonus_items: Vec<(String, u64, f64)> = Vec::new();
        let mut has_firefly_plot = false;

        let sat_active = self.market_saturation_active();
        for plot in &mut self.plots {
            if only_plot_id.is_some_and(|pid| plot.plot_id != pid) {
                continue;
            }
            if plot.intercrop == IntercropKind::FireflyAura {
                has_firefly_plot = true;
            }
            if plot.ready_count > 0 {
                if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                    if !self.discovered_crops.contains(&crop.id) {
                        self.discovered_crops.push(crop.id.clone());
                    }
                    let units = plot.ready_count;
                    total_units += units;
                    let mut price_mult: f64 =
                        if term.name == "霜降" && crop.category == CropCategory::Root {
                            2.0
                        } else {
                            1.0
                        };
                    if weather_now == WeatherKind::Frost && crop.category == CropCategory::Root {
                        price_mult = price_mult.max(2.5);
                    }
                    if weather_now == WeatherKind::Drought
                        && (crop.id == "sunflower" || crop.id == "sweet_potato")
                    {
                        price_mult *= 2.0;
                    }
                    let fog_yield_mult = if weather_now == WeatherKind::DenseFog
                        && crop.category == CropCategory::FiberHerb
                    {
                        1.35
                    } else {
                        1.0
                    };
                    let moisture_yield_mult = if plot.moisture >= 70.0 { 1.10 } else { 1.0 };
                    let yield_val =
                        (units as f64) * crop.base_yield * fog_yield_mult * moisture_yield_mult;
                    let qty = yield_val.round().max(1.0) as u64;
                    let res = self
                        .resources
                        .entry(crop.id.clone())
                        .or_insert_with(BigNumber::zero);
                    *res = res.add(BigNumber::from_f64(yield_val));
                    self.mastery.add_xp(&crop.id, (units as f64) * 12.0);
                    let seed_rate =
                        (0.35 + 0.02 * (self.mastery.global_level() as f64)).min(1.10);
                    let roll = ((self.rng.next_u32() % 100) as f64) / 100.0;
                    if roll < seed_rate {
                        self.inventory.add_seed(&crop.id, 1);
                    }
                    let (stored, overflow) = self.inventory.add_item(&crop.id, qty);
                    stored_qty += stored;
                    if overflow > 0 {
                        let sat_mult = self
                            .inventory
                            .saturation_multiplier(&crop.id, sat_active);
                        overflow_coins += (overflow as f64)
                            * crop.base_price
                            * price_mult
                            * sat_mult
                            * mastery_mult;
                    }

                    if plot.terrain == MicroTerrain::GravelBank {
                        bonus_items.push(("ore_shard".to_string(), 1, 18.0));
                        if (self.rng.next_u32() % 4) == 0 {
                            bonus_items.push(("odd_stone".to_string(), 1, 45.0));
                        }
                    }
                    match plot.intercrop {
                        IntercropKind::RiceFish => {
                            plot.fertility = (plot.fertility + 8.0).min(100.0);
                            bonus_items.push(("crucian".to_string(), 1, 3.0));
                            self.ecology.rice_fish_harvests += 1;
                        }
                        IntercropKind::UnderstoryMushroom => {
                            let mult = if post_rain_mushroom { 3 } else { 1 };
                            bonus_items.push(("wild_mushroom".to_string(), mult, 28.0));
                            if (self.rng.next_u32() % 5) == 0 {
                                bonus_items.push(("matsutake".to_string(), mult, 95.0));
                            }
                            self.ecology.understory_mushroom_harvests += 1;
                        }
                        _ => {}
                    }
                    if weather_now == WeatherKind::Hail && frost_shed_built {
                        bonus_items.push(("pure_ice_crystal".to_string(), 1, 80.0));
                    }
                    if weather_now == WeatherKind::Gale && (self.rng.next_u32() % 4) == 0 {
                        bonus_items.push(("rare_bird_nest".to_string(), 1, 120.0));
                    }
                }
                plot.ready_count = 0;
            }
        }

        if only_plot_id.is_some() && total_units == 0 {
            return (false, format!("{node_group} 暂无待收作物"));
        }

        for (item_id, qty, unit_val) in bonus_items {
            let (stored, overflow) = self.inventory.add_item(&item_id, qty);
            stored_qty += stored;
            if overflow > 0 {
                overflow_coins += (overflow as f64) * unit_val * mastery_mult;
            }
        }

        if total_units > 0 {
            if let Some((ins, newly)) = try_discover_insect(
                &mut self.ecology,
                &self.insects,
                term.name == "惊蛰",
                has_firefly_plot,
                &mut self.rng,
            ) {
                if newly {
                    self.push_event(
                        format!("发现新田间昆虫: {}（{}）", ins.name, ins.rarity.label()),
                        Some("fx_insect"),
                    );
                }
            }
        }

        if total_units == 0 {
            overflow_coins = (8.0 + (self.rng.next_u32() % 5) as f64) * mastery_mult;
        }
        if overflow_coins > 0.0 {
            let bonus = BigNumber::from_f64(overflow_coins);
            let coin = self
                .resources
                .entry("coin".to_string())
                .or_insert_with(BigNumber::zero);
            *coin = coin.add(bonus);
        }
        self.total_harvests += 1;
        self.advance_task_progress(MiniTaskKind::HarvestCount, 1);
        let msg = if overflow_coins > 0.0 && stored_qty > 0 {
            format!(
                "收获 {node_group} ({total_units}轮): 入库 {stored_qty}，溢出直卖 +{} 铜钱",
                BigNumber::from_f64(overflow_coins).format_short()
            )
        } else if stored_qty > 0 {
            format!("收获 {node_group} ({total_units}轮): 已入库 {stored_qty} 件物品")
        } else {
            format!(
                "手勤采收 {node_group} ({total_units}轮): +{} 铜钱",
                BigNumber::from_f64(overflow_coins).format_short()
            )
        };
        if emit_event {
            self.push_event(msg.clone(), Some("fx_harvest"));
        }
        (true, msg)
    }

    pub fn apply_command(&mut self, cmd: GameCommand) -> CommandResult {
        let before = self.coin_f64();
        let res = self.apply_command_inner(cmd);
        let after = self.coin_f64();
        if after > before {
            self.lifetime_coins_earned += after - before;
        }
        res
    }

    fn apply_command_inner(&mut self, cmd: GameCommand) -> CommandResult {
        let mut ok = true;
        let message = match cmd {
            GameCommand::HarvestAll { node_group } => {
                let (h_ok, msg) = self.harvest_plots(None, &node_group);
                ok = h_ok;
                msg
            }
            GameCommand::HarvestPlot { plot_id } => {
                let (h_ok, msg) = self.harvest_plots(Some(plot_id), &format!("地块#{plot_id}"));
                ok = h_ok;
                msg
            }
            GameCommand::PlantCrop { plot_id, crop_id } => {
                if let Some(crop) = find_crop(&self.crops, &crop_id).cloned() {
                    let has_plot = self.plots.iter().any(|p| p.plot_id == plot_id);
                    if !has_plot {
                        ok = false;
                        format!("未找到地块 #{plot_id}")
                    } else {
                        let mut can_plant = self.inventory.consume_seed(&crop.id);
                        if !can_plant {
                            let seed_price = (crop.base_price * 2.0).max(5.0);
                            let coin = self
                                .resources
                                .get("coin")
                                .copied()
                                .unwrap_or_else(BigNumber::zero);
                            if coin.gte(BigNumber::from_f64(seed_price)) {
                                self.resources.insert(
                                    "coin".to_string(),
                                    coin.sub_clamped(BigNumber::from_f64(seed_price)),
                                );
                                can_plant = true;
                            } else {
                                ok = false;
                                return CommandResult {
                                    ok,
                                    message: format!(
                                        "{} 种子不足（直购需 {:.0} 铜钱，或改种免费小萝卜）",
                                        crop.name, seed_price
                                    ),
                                    hud: self.hud_summary(),
                                };
                            }
                        }
                        if can_plant {
                            if !self.discovered_crops.contains(&crop.id) {
                                self.discovered_crops.push(crop.id.clone());
                            }
                            if let Some(plot) = self.plots.iter_mut().find(|p| p.plot_id == plot_id) {
                                switch_plot_crop(plot, &crop);
                                let msg = format!(
                                    "地块 #{plot_id} 改种 {} (轮作连击 x{})",
                                    crop.name, plot.rotation_streak
                                );
                                self.push_event(msg.clone(), None);
                                msg
                            } else {
                                ok = false;
                                format!("未找到地块 #{plot_id}")
                            }
                        } else {
                            ok = false;
                            "种子不足".to_string()
                        }
                    }
                } else {
                    ok = false;
                    format!("未知作物 {crop_id}")
                }
            }
            GameCommand::IrrigateAll => {
                for plot in &mut self.plots {
                    plot.moisture = (plot.moisture + 40.0).min(100.0);
                }
                self.advance_task_progress(MiniTaskKind::IrrigateCount, 1);
                let msg = "手动提水灌溉：全地块湿度 +40%".to_string();
                self.push_event(msg.clone(), Some("fx_irrigate"));
                msg
            }
            GameCommand::UpgradeIrrigation => {
                if let Some((cost_u64, min_plots, desc)) =
                    irrigation_upgrade_spec(self.irrigation_tier)
                {
                    if self.plots.len() < min_plots {
                        ok = false;
                        format!("升级灌溉设施需先拥有至少 {min_plots} 块农田")
                    } else {
                        let cost = BigNumber::from_f64(cost_u64 as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.irrigation_tier += 1;
                            for p in &mut self.plots {
                                apply_irrigation_tier_to_plot(p, self.irrigation_tier);
                            }
                            let msg = format!("水利升级：{desc}");
                            self.push_event(msg.clone(), Some("fx_irrigate"));
                            msg
                        } else {
                            ok = false;
                            format!("升级灌溉需要 {cost_u64} 铜钱")
                        }
                    }
                } else {
                    ok = false;
                    "已达最高阶灌溉设施（木制水车）".to_string()
                }
            }
            GameCommand::UnlockPlot => {
                if self.plots.len() >= MAX_PLOTS {
                    ok = false;
                    format!("已达到时代 1 最大地块数 ({MAX_PLOTS} 块)")
                } else if self.reclaim_queue.active.is_some() {
                    ok = false;
                    "当前已有地块正在开垦中".to_string()
                } else {
                    let target_plot_id = (self.plots.len() + 1) as u32;
                    let gate = self.reclaim_gate_for(target_plot_id);
                    if !self.is_gate_met(&gate) {
                        ok = false;
                        format!("开垦地块 #{target_plot_id} 未满足条件：{}", gate.describe())
                    } else {
                        let (cost_u64, duration_secs, _) = reclaim_plot_spec(target_plot_id);
                        let cost = BigNumber::from_f64(cost_u64 as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.reclaim_queue.active = Some(ActiveReclaim {
                                target_plot_id,
                                elapsed_secs: 0.0,
                                duration_secs,
                            });
                            if self.workforce.allocated_on("reclaim") == 0
                                && self.workforce.idle_count() > 0
                            {
                                let _ = self.workforce.allocate_delta("reclaim", 1, 2);
                            }
                            let workers = self.workforce.allocated_on("reclaim");
                            let msg = if workers > 0 {
                                format!(
                                    "开启开垦地块 #{target_plot_id}（{workers} 人作业，基础耗时 {:.0}s）",
                                    duration_secs
                                )
                            } else {
                                format!(
                                    "已立项开垦地块 #{target_plot_id}，请先在「土地开垦」分配至少 1 名人力以推进进度"
                                )
                            };
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("铜钱不足，需要 {}", cost.format_short())
                        }
                    }
                }
            }
            GameCommand::BuySeed { crop_id, qty } => {
                let buy_qty = qty.max(1);
                if let Some(crop) = find_crop(&self.crops, &crop_id).cloned() {
                    if crop.id == "radish" {
                        self.inventory.add_seed("radish", buy_qty);
                        format!("免费领取小萝卜种子 x{buy_qty}")
                    } else if crop.category == CropCategory::Perennial
                        && (self.inventory.sapling_stock as u64) < buy_qty
                    {
                        ok = false;
                        format!(
                            "稀有果苗当前补货余量仅剩 {} 株（每 30m 补货）",
                            self.inventory.sapling_stock
                        )
                    } else {
                        let unit = (crop.base_price * 2.0).max(5.0);
                        let total = unit * (buy_qty as f64);
                        let cost = BigNumber::from_f64(total);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            if crop.category == CropCategory::Perennial {
                                self.inventory.sapling_stock =
                                    self.inventory.sapling_stock.saturating_sub(buy_qty as u32);
                            }
                            self.inventory.add_seed(&crop.id, buy_qty);
                            format!("集市购入 {} 种子 x{buy_qty} (-{:.0} 铜钱)", crop.name, total)
                        } else {
                            ok = false;
                            format!("购买 {} 种子 x{buy_qty} 需要 {:.0} 铜钱", crop.name, total)
                        }
                    }
                } else {
                    ok = false;
                    format!("未知作物 {crop_id}")
                }
            }
            GameCommand::SelectFishingSpot { spot_id } => {
                if let Some(spot) = self.spots.iter().find(|s| s.id == spot_id).cloned() {
                    if self.fishing.unlocked_spots.contains(&spot.id) {
                        self.fishing.active_spot_id = spot.id.clone();
                        self.fishing.cast_progress_secs = 0.0;
                        let msg = format!("已切换钓点至 {}", spot.name);
                        self.push_event(msg.clone(), None);
                        msg
                    } else {
                        let cost = BigNumber::from_f64(spot.unlock_cost as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.fishing.unlocked_spots.push(spot.id.clone());
                            self.fishing.active_spot_id = spot.id.clone();
                            self.fishing.cast_progress_secs = 0.0;
                            let msg = format!("解锁并切换钓点: {}", spot.name);
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("解锁 {} 需要 {} 铜钱", spot.name, spot.unlock_cost)
                        }
                    }
                } else {
                    ok = false;
                    format!("未知钓点 {spot_id}")
                }
            }
            GameCommand::OpenBottle => {
                if self.fishing.bottle_count == 0 {
                    ok = false;
                    "暂无待拆漂流瓶".to_string()
                } else {
                    self.fishing.bottle_count -= 1;
                    let coin_bonus = 60.0 + (self.rng.next_u32() % 60) as f64;
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(coin_bonus));
                    self.offline_flux_secs =
                        (self.offline_flux_secs + 120.0).min(MAX_OFFLINE_FLUX_SECS);
                    self.advance_task_progress(MiniTaskKind::OpenBottleCount, 1);
                    let mut frag_note = String::new();
                    if self.fishing.journal_fragments < JOURNAL_TOTAL_FRAGMENTS {
                        self.fishing.journal_fragments += 1;
                        let frags = self.fishing.journal_fragments;
                        if frags % 4 == 0 {
                            frag_note = format!(
                                "，拼齐《荒野手记》第{}章 (全局+8%)",
                                frags / 4
                            );
                        } else {
                            frag_note = format!("，得《荒野手记》残片 ({frags}/{JOURNAL_TOTAL_FRAGMENTS})");
                        }
                    }
                    if (self.rng.next_u32() % 100) < 35 {
                        self.compendium_state.add_clue("clue_fish", 1);
                    }
                    let msg = format!("拆开漂流瓶: +{coin_bonus:.0} 铜钱, +120s 沙漏{frag_note}");
                    self.push_event(msg.clone(), Some("fx_bottle"));
                    msg
                }
            }
            GameCommand::UnlockTech { tech_id } => {
                if self.unlocked_techs.contains(&tech_id) {
                    ok = false;
                    "该科技已解锁".to_string()
                } else if let Some(tech) = self.techs.iter().find(|t| t.id == tech_id).cloned() {
                    if let Some(ref pre_id) = tech.prereq_id {
                        if !self.unlocked_techs.contains(pre_id) {
                            let pre_name = self
                                .techs
                                .iter()
                                .find(|t| &t.id == pre_id)
                                .map(|t| t.name.as_str())
                                .unwrap_or(pre_id.as_str());
                            ok = false;
                            return CommandResult {
                                ok,
                                message: format!("需先研发前置科技「{pre_name}」"),
                                hud: self.hud_summary(),
                            };
                        }
                    }
                    let cost = BigNumber::from_f64(tech.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.unlocked_techs.push(tech.id.clone());
                        self.stats.upsert_modifier(tech_to_modifier(&tech));
                        self.advance_task_progress(MiniTaskKind::UnlockTechCount, 1);
                        let msg = format!("研发成功: {} ({})", tech.name, tech.desc);
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    } else {
                        ok = false;
                        format!("研发 {} 需要 {} 铜钱", tech.name, tech.cost)
                    }
                } else {
                    ok = false;
                    format!("未知科技 {tech_id}")
                }
            }
            GameCommand::ClaimTask { task_id } => {
                if let Some(pos) = self
                    .active_tasks
                    .iter()
                    .position(|t| t.task_id == task_id && t.progress >= t.target)
                {
                    let claimed = self.active_tasks.remove(pos);
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(claimed.reward_coins as f64));
                    self.mastery.add_xp("tasks", claimed.reward_xp);
                    self.completed_tasks += 1;
                    let can_fish = self.is_era1_tab_unlocked("fishing");
                    let can_tech = self.is_era1_tab_unlocked("tech");
                    let next = roll_task_filtered(self.task_seq, can_fish, can_tech, &mut self.rng);
                    self.task_seq += 1;
                    self.active_tasks.push(next);
                    let msg = format!(
                        "完成任务 [{}]: +{} 铜钱",
                        claimed.title, claimed.reward_coins
                    );
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                } else {
                    ok = false;
                    "任务未达成或不存在".to_string()
                }
            }
            GameCommand::ClaimAllTasks => {
                let mut claimed_count = 0u32;
                let mut total_coins = 0u64;
                let mut idx = 0;
                while idx < self.active_tasks.len() {
                    if self.active_tasks[idx].progress >= self.active_tasks[idx].target {
                        let claimed = self.active_tasks.remove(idx);
                        total_coins += claimed.reward_coins;
                        self.mastery.add_xp("tasks", claimed.reward_xp);
                        claimed_count += 1;
                        self.completed_tasks += 1;
                    } else {
                        idx += 1;
                    }
                }
                let can_fish = self.is_era1_tab_unlocked("fishing");
                let can_tech = self.is_era1_tab_unlocked("tech");
                while self.active_tasks.len() < 3 {
                    let next = roll_task_filtered(self.task_seq, can_fish, can_tech, &mut self.rng);
                    self.task_seq += 1;
                    self.active_tasks.push(next);
                }
                if claimed_count == 0 {
                    ok = false;
                    "暂无可领取的任务".to_string()
                } else {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(total_coins as f64));
                    let msg = format!("一键领取 {claimed_count} 个任务: +{total_coins} 铜钱");
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                }
            }
            GameCommand::SellItem { item_id, amount } => {
                let Some((name, _, unit_price)) = self.resolve_item_meta(&item_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知物品 {item_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let mastery_mult = self.mastery.global_multiplier();
                let (sold_qty, locked) = match self.inventory.items.get_mut(&item_id) {
                    Some(entry) if entry.locked => (0, true),
                    Some(entry) if entry.quantity > 0 => {
                        let q = if amount == 0 {
                            entry.quantity
                        } else {
                            amount.min(entry.quantity)
                        };
                        entry.quantity -= q;
                        (q, false)
                    }
                    _ => (0, false),
                };
                if locked {
                    ok = false;
                    format!("{name} 已锁定，请先解锁后再出售")
                } else if sold_qty == 0 {
                    ok = false;
                    format!("仓库中暂无可出售的 {name}")
                } else {
                    if self
                        .inventory
                        .items
                        .get(&item_id)
                        .is_some_and(|e| e.quantity == 0 && !e.locked)
                    {
                        self.inventory.items.remove(&item_id);
                    }
                    self.inventory.total_sold_count += sold_qty;
                    let sat_active = self.market_saturation_active();
                    let sat_mult = self.inventory.saturation_multiplier(&item_id, sat_active);
                    self.inventory.record_sale(&item_id, sold_qty, sat_active);
                    let gain = (sold_qty as f64) * unit_price * sat_mult * mastery_mult;
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(gain));
                    let msg = format!(
                        "出售 {name} x{sold_qty}: +{} 铜钱",
                        BigNumber::from_f64(gain).format_short()
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::SellAll { category } => {
                let filter = category.as_deref().unwrap_or("all");
                let mastery_mult = self.mastery.global_multiplier();
                let sat_active = self.market_saturation_active();
                let is_auto = self.inventory.auto_sell && category.is_none();
                let mut total_gain = 0.0f64;
                let mut total_qty = 0u64;
                let mut sold_records: Vec<(String, u64)> = Vec::new();
                let keys: Vec<String> = self.inventory.items.keys().cloned().collect();
                for k in keys {
                    let Some((_, cat, unit_price)) = self.resolve_item_meta(&k) else {
                        continue;
                    };
                    if !cat.matches_filter(filter) {
                        continue;
                    }
                    let sat_mult = self.inventory.saturation_multiplier(&k, sat_active);
                    if is_auto && sat_mult < 0.50 {
                        continue;
                    }
                    if let Some(entry) = self.inventory.items.get_mut(&k) {
                        if !entry.locked && entry.quantity > 0 {
                            let q = entry.quantity;
                            entry.quantity = 0;
                            total_qty += q;
                            total_gain += (q as f64) * unit_price * sat_mult * mastery_mult;
                            sold_records.push((k.clone(), q));
                        }
                    }
                    if self
                        .inventory
                        .items
                        .get(&k)
                        .is_some_and(|e| e.quantity == 0 && !e.locked)
                    {
                        self.inventory.items.remove(&k);
                    }
                }
                for (k, q) in sold_records {
                    self.inventory.record_sale(&k, q, sat_active);
                }
                if total_qty == 0 {
                    ok = false;
                    "仓库暂无可出售的非锁定物品".to_string()
                } else {
                    self.inventory.total_sold_count += total_qty;
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(total_gain));
                    let msg = format!(
                        "仓库出售 {total_qty} 件物品: +{} 铜钱",
                        BigNumber::from_f64(total_gain).format_short()
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::ToggleItemLock { item_id } => {
                if let Some(entry) = self.inventory.items.get_mut(&item_id) {
                    entry.locked = !entry.locked;
                    let label = if entry.locked { "已锁定" } else { "已解锁" };
                    format!("{item_id} {label}")
                } else {
                    ok = false;
                    "仓库中未找到该物品".to_string()
                }
            }
            GameCommand::UpgradeWarehouse => {
                let cost_u64 = self.inventory.upgrade_cost();
                let cost = BigNumber::from_f64(cost_u64 as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    self.inventory.upgrade_level += 1;
                    self.inventory.capacity += WAREHOUSE_UPGRADE_STEP;
                    let msg = format!(
                        "仓库扩容成功 (Lv.{}): 容量提升至 {}",
                        self.inventory.upgrade_level, self.inventory.capacity
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("仓库扩容需要 {} 铜钱", cost.format_short())
                }
            }
            GameCommand::ToggleAutoSell => {
                self.inventory.auto_sell = !self.inventory.auto_sell;
                let msg = format!(
                    "入库自动直卖: {}",
                    if self.inventory.auto_sell { "开启" } else { "关闭" }
                );
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::UpgradePlotTier { plot_id } => {
                let Some(idx) = self.plots.iter().position(|p| p.plot_id == plot_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未找到地块 #{plot_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let cur_tier = self.plots[idx].land_tier;
                let Some(cost_u64) = land_tier_upgrade_cost(cur_tier) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: "该地块已达最高品阶（贡田）".to_string(),
                        hud: self.hud_summary(),
                    };
                };
                let cost = BigNumber::from_f64(cost_u64 as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    self.plots[idx].land_tier += 1;
                    let next_label = land_tier_label(self.plots[idx].land_tier);
                    let msg = format!("地块 #{plot_id} 改造为「{next_label}」");
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("改造需要 {} 铜钱", cost.format_short())
                }
            }
            GameCommand::ApplyGreenManure { plot_id } => {
                if let Some(plot) = self.plots.iter_mut().find(|p| p.plot_id == plot_id) {
                    apply_green_manure(plot);
                    let msg = format!(
                        "地块 #{plot_id} 绿肥翻压完成（pH {:.1} / 微生物 {:.0}%）",
                        plot.ph, plot.microbe
                    );
                    self.push_event(msg.clone(), Some("fx_irrigate"));
                    msg
                } else {
                    ok = false;
                    format!("未找到地块 #{plot_id}")
                }
            }
            GameCommand::SetIntercrop { plot_id, intercrop } => {
                let Some(kind) = IntercropKind::from_str_id(&intercrop) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知套种类型 {intercrop}"),
                        hud: self.hud_summary(),
                    };
                };
                let Some(plot) = self.plots.iter_mut().find(|p| p.plot_id == plot_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未找到地块 #{plot_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let req_tier = match kind {
                    IntercropKind::None => 0,
                    IntercropKind::RiceFish | IntercropKind::UnderstoryMushroom => 1,
                    IntercropKind::FireflyAura => 2,
                };
                if plot.land_tier < req_tier {
                    ok = false;
                    format!("「{}」需将地块改造至「{}」以上", kind.label(), land_tier_label(req_tier))
                } else {
                    plot.intercrop = kind;
                    let msg = format!("地块 #{plot_id} 套种切换为「{}」", kind.label());
                    self.push_event(msg.clone(), None);
                    msg
                }
            }
            GameCommand::BuildWeatherDefense { defense_id } => {
                let (cost_u64, label, already) = match defense_id.as_str() {
                    "reservoir" => (
                        RESERVOIR_COST,
                        "蓄水池",
                        self.weather.defenses.reservoir_built,
                    ),
                    "frost_shed" => (
                        FROST_SHED_COST,
                        "防寒草棚",
                        self.weather.defenses.frost_shed_built,
                    ),
                    "windbreak" => (
                        WINDBREAK_COST,
                        "防风林带",
                        self.weather.defenses.windbreak_built,
                    ),
                    _ => {
                        ok = false;
                        return CommandResult {
                            ok,
                            message: format!("未知防灾设施 {defense_id}"),
                            hud: self.hud_summary(),
                        };
                    }
                };
                if already {
                    ok = false;
                    format!("{label} 已建成")
                } else {
                    let cost = BigNumber::from_f64(cost_u64 as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        match defense_id.as_str() {
                            "reservoir" => self.weather.defenses.reservoir_built = true,
                            "frost_shed" => self.weather.defenses.frost_shed_built = true,
                            "windbreak" => self.weather.defenses.windbreak_built = true,
                            _ => {}
                        }
                        let msg = format!("防灾设施「{label}」建成！");
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("建造 {label} 需要 {cost_u64} 铜钱")
                    }
                }
            }
            GameCommand::ApplyBait { bait_id } => {
                if let Some(bait) = self.baits.iter().find(|b| b.id == bait_id).cloned() {
                    let cost = BigNumber::from_f64(bait.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.fishing.active_bait_id = Some(bait.id.clone());
                        self.fishing.bait_remaining_secs = BAIT_DURATION_SECS;
                        let msg = format!("投放窝料「{}」（持续 30 分钟）", bait.name);
                        self.push_event(msg.clone(), Some("fx_fish"));
                        msg
                    } else {
                        ok = false;
                        format!("投放 {} 需要 {} 铜钱", bait.name, bait.cost)
                    }
                } else {
                    ok = false;
                    format!("未知窝料 {bait_id}")
                }
            }
            GameCommand::SelectForageZone { zone_id } => {
                if let Some(zone) = self.forage_zones.iter().find(|z| z.id == zone_id).cloned() {
                    if self.foraging.unlocked_zones.contains(&zone.id) {
                        self.foraging.active_zone_id = zone.id.clone();
                        self.foraging.progress_secs = 0.0;
                        let msg = format!("切换采集区至「{}」", zone.name);
                        self.push_event(msg.clone(), None);
                        msg
                    } else {
                        let cost = BigNumber::from_f64(zone.unlock_cost as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.foraging.unlocked_zones.push(zone.id.clone());
                            self.foraging.active_zone_id = zone.id.clone();
                            self.foraging.progress_secs = 0.0;
                            let msg = format!("解锁并前往采集区「{}」", zone.name);
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("解锁 {} 需要 {} 铜钱", zone.name, zone.unlock_cost)
                        }
                    }
                } else {
                    ok = false;
                    format!("未知采集区 {zone_id}")
                }
            }
            GameCommand::UnlockCompanion { companion_id } => {
                let norm_id = if companion_id == "crane" {
                    "pigeon_heiyu".to_string()
                } else {
                    companion_id
                };
                let Some(def) = self
                    .companion_defs
                    .iter()
                    .find(|d| d.id == norm_id)
                    .cloned()
                else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知伴侣 {norm_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let already = self
                    .companions_state
                    .companions
                    .iter()
                    .any(|c| c.id == norm_id && c.unlocked);
                if already {
                    ok = false;
                    format!("{} 已入驻", def.name)
                } else {
                    let cost = BigNumber::from_f64(def.unlock_cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        if let Some(prog) = self
                            .companions_state
                            .companions
                            .iter_mut()
                            .find(|c| c.id == norm_id)
                        {
                            prog.unlocked = true;
                        }
                        let msg = format!("结识田园伴侣「{}」!", def.name);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("结识 {} 需要 {} 铜钱", def.name, def.unlock_cost)
                    }
                }
            }
            GameCommand::FeedCompanion { companion_id } => {
                let Some(def) = self
                    .companion_defs
                    .iter()
                    .find(|d| d.id == companion_id)
                    .cloned()
                else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知伴侣 {companion_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let Some((unlocked, level)) = self
                    .companions_state
                    .companions
                    .iter()
                    .find(|c| c.id == companion_id)
                    .map(|c| (c.unlocked, c.level))
                else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: "伴侣状态异常".to_string(),
                        hud: self.hud_summary(),
                    };
                };
                if !unlocked {
                    ok = false;
                    format!("请先结识 {}", def.name)
                } else if level >= MAX_COMPANION_LEVEL {
                    ok = false;
                    format!("{} 已达最高好感 Lv.{}", def.name, MAX_COMPANION_LEVEL)
                } else {
                    let cost_u64 = companion_feed_cost(level);
                    let cost = BigNumber::from_f64(cost_u64 as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        if let Some(prog) = self
                            .companions_state
                            .companions
                            .iter_mut()
                            .find(|c| c.id == companion_id)
                        {
                            prog.level += 1;
                        }
                        let msg = format!("喂养 {} 升至 Lv.{}", def.name, level + 1);
                        self.push_event(msg.clone(), Some("fx_companion"));
                        msg
                    } else {
                        ok = false;
                        format!("喂养升级需要 {cost_u64} 铜钱")
                    }
                }
            }
            GameCommand::UpgradeTool { tool_id } => {
                let Some(def) = self.tool_defs.iter().find(|t| t.id == tool_id).cloned() else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知农具 {tool_id}"),
                        hud: self.hud_summary(),
                    };
                };
                if self.tools.active_forge.is_some() {
                    ok = false;
                    "当前已有农具正在锻造中".to_string()
                } else {
                    let cur_tier = self
                        .tools
                        .tools
                        .iter()
                        .find(|t| t.id == tool_id)
                        .map(|t| t.tier)
                        .unwrap_or(0);
                    let Some(cost_u64) = tool_upgrade_cost(cur_tier) else {
                        ok = false;
                        return CommandResult {
                            ok,
                            message: format!("{} 已达精钢满阶", def.name),
                            hud: self.hud_summary(),
                        };
                    };
                    let cost = BigNumber::from_f64(cost_u64 as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        let duration_secs = tool_forge_duration_secs(cur_tier);
                        self.tools.active_forge = Some(ActiveForge {
                            tool_id: tool_id.clone(),
                            target_tier: cur_tier + 1,
                            elapsed_secs: 0.0,
                            duration_secs,
                        });
                        if self.workforce.allocated_on("forging") == 0
                            && self.workforce.idle_count() > 0
                        {
                            let _ = self.workforce.allocate_delta("forging", 1, 2);
                        }
                        let workers = self.workforce.allocated_on("forging");
                        let msg = if workers > 0 {
                            format!(
                                "开始锻造 {} → {}（{}人作业，基础 {:.0}s）",
                                def.name,
                                tool_tier_label(cur_tier + 1),
                                workers,
                                duration_secs
                            )
                        } else {
                            format!(
                                "已立项锻造 {}，请在工坊「锻造人力」分配至少 1 人以推进",
                                def.name
                            )
                        };
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("升阶 {} 需要 {cost_u64} 铜钱", def.name)
                    }
                }
            }
            GameCommand::ToggleLockAffix { tool_id, affix_id } => {
                match self.tools.toggle_lock_affix(&tool_id, &affix_id) {
                    Ok(locked) => {
                        if locked {
                            "已锁定该词条，洗练时将保留".to_string()
                        } else {
                            "已解锁该词条".to_string()
                        }
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::ReforgeTool { tool_id } => {
                let Some(def) = self.tool_defs.iter().find(|t| t.id == tool_id).cloned() else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知农具 {tool_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let cur_tier = self
                    .tools
                    .tools
                    .iter()
                    .find(|t| t.id == tool_id)
                    .map(|t| t.tier)
                    .unwrap_or(0);
                let cost_u64 = tool_reforge_cost(cur_tier);
                let cost = BigNumber::from_f64(cost_u64 as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    if let Some(names) =
                        self.tools.reforge_tool(&tool_id, &self.affixes, &mut self.rng)
                    {
                        let msg = format!("{} 洗练词条: [{}]", def.name, names.join(" / "));
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    } else {
                        ok = false;
                        "洗练失败".to_string()
                    }
                } else {
                    ok = false;
                    format!("洗练 {} 需要 {cost_u64} 铜钱", def.name)
                }
            }
            GameCommand::UnlockTotem { totem_id } => {
                if self.totem_grid.unlocked_totems.contains(&totem_id) {
                    ok = false;
                    "该图腾已解锁".to_string()
                } else if let Some(def) = self.totem_defs.iter().find(|d| d.id == totem_id).cloned()
                {
                    let cost = BigNumber::from_f64(def.unlock_cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.totem_grid.unlocked_totems.push(def.id.clone());
                        let msg = format!("解锁田间图腾「{}」", def.name);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("解锁 {} 需要 {} 铜钱", def.name, def.unlock_cost)
                    }
                } else {
                    ok = false;
                    format!("未知图腾 {totem_id}")
                }
            }
            GameCommand::PlaceTotem { slot, totem_id } => {
                if (slot as usize) >= 9 {
                    ok = false;
                    "九宫格槽位超出范围 (0..8)".to_string()
                } else if let Some(tid) = totem_id {
                    if !self.totem_grid.unlocked_totems.contains(&tid) {
                        ok = false;
                        "请先解锁该图腾".to_string()
                    } else {
                        for s in &mut self.totem_grid.grid {
                            if s.as_deref() == Some(tid.as_str()) {
                                *s = None;
                            }
                        }
                        self.totem_grid.grid[slot as usize] = Some(tid);
                        let bonus = evaluate_grid(&self.totem_grid, &self.totem_defs);
                        let msg = if bonus.bagua_resonance {
                            "图腾落位成功，触发《九宫八卦田》共鸣 (+25%)!".to_string()
                        } else {
                            format!("图腾已落位于 #{}（相邻共鸣 {} 对）", slot + 1, bonus.synergy_pairs)
                        };
                        self.push_event(msg.clone(), None);
                        msg
                    }
                } else {
                    self.totem_grid.grid[slot as usize] = None;
                    format!("已清空九宫格槽位 #{}", slot + 1)
                }
            }
            GameCommand::BrewTea { tea_id } => {
                let target_id = if tea_id.is_empty() {
                    self.tea
                        .last_brewed_tea_id
                        .clone()
                        .unwrap_or_else(|| "green_tea".to_string())
                } else {
                    tea_id
                };
                let Some(def) = self.tea_defs.iter().find(|t| t.id == target_id).cloned() else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知茶饮 {target_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let used_dried = if let Some(cnt) = self.tea.dried_stock.get_mut(&def.id) {
                    if *cnt > 0 {
                        *cnt -= 1;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                let paid = if used_dried {
                    true
                } else {
                    let cost = BigNumber::from_f64(def.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        true
                    } else {
                        false
                    }
                };
                if paid {
                    if self.tea.active_tea_id.is_none() || self.tea.remaining_secs <= 0.0 {
                        self.tea.active_tea_id = Some(def.id.clone());
                        self.tea.remaining_secs = def.duration_secs;
                    } else {
                        self.tea.second_tea_id = Some(def.id.clone());
                        self.tea.second_remaining_secs = def.duration_secs;
                    }
                    self.tea.last_brewed_tea_id = Some(def.id.clone());
                    self.tea.total_brewed += 1;
                    if !self.tea.discovered_teas.contains(&def.id) {
                        self.tea.discovered_teas.push(def.id.clone());
                    }
                    let src = if used_dried { "（消耗晒茶库存）" } else { "" };
                    let msg = format!("冲泡「{}」{src}: {}", def.name, def.desc);
                    self.push_event(msg.clone(), Some("fx_tea"));
                    msg
                } else {
                    ok = false;
                    format!("冲泡 {} 需要 {} 铜钱", def.name, def.cost)
                }
            }
            GameCommand::DryTea { tea_id } => {
                if self.tea.drying.is_some() {
                    ok = false;
                    "晒架当前已有茶饮正在晾晒中".to_string()
                } else if let Some(def) = self.tea_defs.iter().find(|t| t.id == tea_id).cloned() {
                    let dry_cost = (def.cost / 2).max(20);
                    let cost = BigNumber::from_f64(dry_cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.tea.drying = Some(ActiveTeaDrying {
                            tea_id: def.id.clone(),
                            elapsed_secs: 0.0,
                            duration_secs: TEA_DRY_DURATION_SECS,
                        });
                        let msg = format!("田边晒架开始晾晒「{}」（5m，成本减半）", def.name);
                        self.push_event(msg.clone(), Some("fx_tea"));
                        msg
                    } else {
                        ok = false;
                        format!("晾晒 {} 需要 {dry_cost} 铜钱", def.name)
                    }
                } else {
                    ok = false;
                    format!("未知茶饮 {tea_id}")
                }
            }
            GameCommand::ToggleTeaAutoRefill => {
                self.tea.auto_refill = !self.tea.auto_refill;
                let msg = format!(
                    "茶饮自动续杯: {}",
                    if self.tea.auto_refill { "开启" } else { "关闭" }
                );
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::BuildInsectTrap => {
                if self.ecology.trap_lamp_built {
                    ok = false;
                    "诱虫灯与虫屋已建成".to_string()
                } else {
                    let cost = BigNumber::from_f64(INSECT_TRAP_COST as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.ecology.trap_lamp_built = true;
                        let msg = "建成田间诱虫灯/虫屋（每 2m 自动挂机捕虫）".to_string();
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("建造诱虫灯需要 {INSECT_TRAP_COST} 铜钱")
                    }
                }
            }
            GameCommand::EquipInsectAura { slot, insect_id } => {
                if (slot as usize) >= 4 {
                    ok = false;
                    "光环槽位编号必须为 0~3".to_string()
                } else if let Some(iid) = insect_id {
                    if !self.ecology.discovered_insects.contains(&iid) {
                        ok = false;
                        "尚未捕获该昆虫，无法装配".to_string()
                    } else {
                        for s in &mut self.ecology.aura_slots {
                            if s.as_deref() == Some(iid.as_str()) {
                                *s = None;
                            }
                        }
                        self.ecology.aura_slots[slot as usize] = Some(iid.clone());
                        format!("昆虫光环槽 #{} 已装配 {iid}", slot + 1)
                    }
                } else {
                    self.ecology.aura_slots[slot as usize] = None;
                    format!("已清空昆虫光环槽 #{}", slot + 1)
                }
            }
            GameCommand::StartBreeding { parent_a, parent_b } => {
                if self.genetics.active.is_some() {
                    ok = false;
                    "当前已有正在进行的杂交队列".to_string()
                } else {
                    self.genetics.active = Some(ActiveBreeding {
                        parent_a: parent_a.clone(),
                        parent_b: parent_b.clone(),
                        progress_secs: 0.0,
                        duration_secs: BREEDING_DURATION_SECS,
                    });
                    let msg = format!("开启双亲杂交授粉: {parent_a} × {parent_b}");
                    self.push_event(msg.clone(), Some("fx_genetics"));
                    msg
                }
            }
            GameCommand::ClaimBreeding => {
                if let Some((mut gene, mut newly)) =
                    claim_breeding(&mut self.genetics, &self.genes, &mut self.rng)
                {
                    let was_catalyzed = self.breeding_catalyst_active;
                    self.breeding_catalyst_active = false;
                    if was_catalyzed && !newly {
                        if let Some(unowned) = self
                            .genes
                            .iter()
                            .find(|g| !self.genetics.unlocked_genes.contains(&g.id))
                            .cloned()
                        {
                            self.genetics.unlocked_genes.push(unowned.id.clone());
                            gene = unowned;
                            newly = true;
                        }
                    }
                    let msg = if was_catalyzed && newly {
                        format!("催化杂交培育出新基因「{}」({}): {}", gene.name, gene.id, gene.desc)
                    } else if newly {
                        format!("杂交培育出新基因「{}」({}): {}", gene.name, gene.id, gene.desc)
                    } else {
                        format!("杂交收获稳态良种「{}」", gene.name)
                    };
                    self.push_event(msg.clone(), Some("fx_genetics"));
                    msg
                } else {
                    ok = false;
                    "暂无可收获的杂交队列".to_string()
                }
            }
            GameCommand::GraftTrees { tree_a, tree_b } => {
                if self.genetics.grafts.len() >= MAX_GRAFTS {
                    ok = false;
                    format!("最多同时培育 {MAX_GRAFTS} 株双树嫁接果树")
                } else if tree_a == tree_b {
                    ok = false;
                    "请选择两种不同的多年生果树进行嫁接".to_string()
                } else {
                    let a_def = find_crop(&self.crops, &tree_a)
                        .filter(|c| c.category == CropCategory::Perennial)
                        .cloned();
                    let b_def = find_crop(&self.crops, &tree_b)
                        .filter(|c| c.category == CropCategory::Perennial)
                        .cloned();
                    match (a_def, b_def) {
                        (Some(a), Some(b)) => {
                            let cost = BigNumber::from_f64(GRAFT_COST as f64);
                            let coin = self
                                .resources
                                .get("coin")
                                .copied()
                                .unwrap_or_else(BigNumber::zero);
                            if coin.gte(cost) {
                                self.resources
                                    .insert("coin".to_string(), coin.sub_clamped(cost));
                                let g_id = format!("graft_{}_{}", a.id, b.id);
                                let name = format!("{}×{}嫁接株", a.name, b.name);
                                self.genetics.grafts.push(GraftedTree {
                                    id: g_id,
                                    tree_a: a.id,
                                    tree_b: b.id,
                                    name: name.clone(),
                                    bonus_pct: 12,
                                });
                                let msg = format!("双树嫁接成功：「{name}」（全产率 +12%）");
                                self.push_event(msg.clone(), Some("fx_genetics"));
                                msg
                            } else {
                                ok = false;
                                format!("双树嫁接需要 {GRAFT_COST} 铜钱")
                            }
                        }
                        _ => {
                            ok = false;
                            "嫁接仅支持多年生果树品种".to_string()
                        }
                    }
                }
            }
            GameCommand::NurtureBonsai => {
                if self.bonsai.stage >= MAX_BONSAI_STAGE {
                    ok = false;
                    "案头盆景已达最高境界（传世古盆）".to_string()
                } else {
                    let term = current_solar_term(self.world_time_secs, &self.solar_terms);
                    let up = nurture_bonsai(&mut self.bonsai, term.season == "冬");
                    let msg = if up {
                        format!("拂尘赏景，案头盆景自然晋升至 Lv.{}!", self.bonsai.stage)
                    } else {
                        "已免费拂尘赏景，三槽盆景随真实挂机与专注持续成长".to_string()
                    };
                    self.push_event(msg.clone(), Some("fx_bonsai"));
                    msg
                }
            }
            GameCommand::UseClue { clue_id } => {
                let candidates = self.compendium_candidates();
                let discovered = self.compendium_discovered_set();
                match self
                    .compendium_state
                    .use_clue_reveal(&clue_id, &candidates, &discovered)
                {
                    Ok(ClueRevealOutcome::Revealed {
                        entry_name,
                        hint_text,
                        ..
                    }) => {
                        let msg = format!("线索揭示「{entry_name}」：{hint_text}");
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    }
                    Ok(ClueRevealOutcome::OverflowConverted { coins }) => {
                        let coin = self
                            .resources
                            .entry("coin".to_string())
                            .or_insert_with(BigNumber::zero);
                        *coin = coin.add(BigNumber::from_f64(coins as f64));
                        self.mastery.add_xp("compendium", 50.0);
                        let msg = format!("图鉴提示已全揭示，线索自动转化为 +{coins} 铜钱与精通经验");
                        self.push_event(msg.clone(), Some("fx_sell"));
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::ResolveTraveler { choice } => {
                if let Some(tr) = self.events_state.pending_traveler.take() {
                    self.events_state.travelers_hosted += 1;
                    if (self.rng.next_u32() % 100) < 40 {
                        self.compendium_state.add_clue("clue_traveler", 1);
                    }
                    let msg = if choice == 0 {
                        let coin = self
                            .resources
                            .entry("coin".to_string())
                            .or_insert_with(BigNumber::zero);
                        *coin = coin.add(BigNumber::from_f64(160.0));
                        format!("接待 {}（{}）: +160 铜钱", tr.name, tr.choice_a_label)
                    } else {
                        self.offline_flux_secs =
                            (self.offline_flux_secs + 160.0).min(MAX_OFFLINE_FLUX_SECS);
                        format!("接待 {}（{}）: +160s 沙漏", tr.name, tr.choice_b_label)
                    };
                    self.push_event(msg.clone(), Some("fx_traveler"));
                    msg
                } else {
                    ok = false;
                    "当前暂无过路旅人来访".to_string()
                }
            }
            GameCommand::PlaceWeatherGuess { weather_kind } => {
                let target = if weather_kind == "hint" {
                    Some(self.events_state.guess.hint_weather)
                } else {
                    weather_from_str(&weather_kind)
                };
                if let Some(w) = target {
                    self.events_state.guess.guessed_weather = Some(w);
                    let msg = format!("已下注农谚气象竞猜: {}", w.name());
                    self.push_event(msg.clone(), None);
                    msg
                } else {
                    ok = false;
                    format!("未知气象类型 {weather_kind}")
                }
            }
            GameCommand::ClaimMilestone { milestone_id } => {
                if self.claimed_milestones.contains(&milestone_id) {
                    ok = false;
                    "该里程碑奖励已领取".to_string()
                } else if let Some(m) = self.milestones.iter().find(|m| m.id == milestone_id).cloned() {
                    let prog = self.milestone_progress(m.metric);
                    if prog >= m.target {
                        self.claimed_milestones.push(m.id.clone());
                        let coin = self
                            .resources
                            .entry("coin".to_string())
                            .or_insert_with(BigNumber::zero);
                        *coin = coin.add(BigNumber::from_f64(m.reward_coins as f64));
                        self.mastery.add_xp("milestones", m.reward_xp);
                        let msg = format!("达成里程碑 [{}]: +{} 铜钱", m.title, m.reward_coins);
                        self.push_event(msg.clone(), Some("fx_task"));
                        msg
                    } else {
                        ok = false;
                        format!("尚未达成 {} ({prog}/{})", m.title, m.target)
                    }
                } else {
                    ok = false;
                    format!("未知里程碑 {milestone_id}")
                }
            }
            GameCommand::ClaimAllMilestones => {
                let mut count = 0u32;
                let mut total_coins = 0u64;
                let to_claim: Vec<MilestoneDef> = self
                    .milestones
                    .iter()
                    .filter(|m| {
                        !self.claimed_milestones.contains(&m.id)
                            && self.milestone_progress(m.metric) >= m.target
                    })
                    .cloned()
                    .collect();
                for m in to_claim {
                    self.claimed_milestones.push(m.id);
                    total_coins += m.reward_coins;
                    self.mastery.add_xp("milestones", m.reward_xp);
                    count += 1;
                }
                if count == 0 {
                    ok = false;
                    "暂无可领取的里程碑奖励".to_string()
                } else {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(total_coins as f64));
                    let msg = format!("一键领取 {count} 项里程碑: +{total_coins} 铜钱");
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                }
            }
            GameCommand::CompleteHarvestFestival => {
                if self.endgame.festival_completed {
                    ok = false;
                    "【十里丰收祭】已举办完成".to_string()
                } else {
                    let reqs_met = self.plots.len() >= FESTIVAL_REQUIRED_PLOTS
                        && self.unlocked_techs.len() >= FESTIVAL_REQUIRED_TECHS
                        && self.compendium_discovered_total() >= FESTIVAL_REQUIRED_COMPENDIUM;
                    let cost = BigNumber::from_f64(FESTIVAL_COIN_COST as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if !reqs_met {
                        ok = false;
                        format!(
                            "尚未满足【十里丰收祭】前置条件（{FESTIVAL_REQUIRED_PLOTS}块地 / {FESTIVAL_REQUIRED_TECHS}项科技 / {FESTIVAL_REQUIRED_COMPENDIUM}项手账）"
                        )
                    } else if !coin.gte(cost) {
                        ok = false;
                        format!("举办【十里丰收祭】需要 {} 铜钱", cost.format_short())
                    } else {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.endgame.festival_completed = true;
                        self.endgame.farm_manager_unlocked = true;
                        self.endgame.farm_manager_enabled = true;
                        self.endgame.era2_ready = true;
                        let msg = "🎉 举办【十里丰收祭】成功! 解锁「农田管家」全托管与时代 2 跃迁资格 (+30% 永久产率)";
                        self.push_event(msg.to_string(), Some("fx_festival"));
                        push_chronicle(
                            &mut self.chronicles,
                            ChronicleEntry {
                                ts_ms: self.last_tick_ms,
                                era: 1,
                                tag: "endgame".to_string(),
                                text: "时代 1·荒野农耕：圆满举办【十里丰收祭】，农田管家正式接管旧产线。".to_string(),
                            },
                        );
                        msg.to_string()
                    }
                }
            }
            GameCommand::ToggleFarmManager => {
                if !self.endgame.farm_manager_unlocked {
                    ok = false;
                    "需先完成 Day 14【十里丰收祭】解锁农田管家".to_string()
                } else {
                    self.endgame.farm_manager_enabled = !self.endgame.farm_manager_enabled;
                    let msg = format!(
                        "农田管家全托管: {}",
                        if self.endgame.farm_manager_enabled { "开启" } else { "暂停" }
                    );
                    self.push_event(msg.clone(), None);
                    msg
                }
            }
            GameCommand::AllocateWorkforce { node_id, delta } => {
                let cap = default_workforce_nodes()
                    .into_iter()
                    .find(|n| n.node_id == node_id)
                    .map(|n| n.default_cap)
                    .unwrap_or(16);
                match self.workforce.allocate_delta(&node_id, delta, cap) {
                    Ok(count) => format!("岗位「{node_id}」当前分配 {count} 人"),
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::FillWorkforce { node_id } => {
                let cap = default_workforce_nodes()
                    .into_iter()
                    .find(|n| n.node_id == node_id)
                    .map(|n| n.default_cap)
                    .unwrap_or(16);
                let count = self.workforce.fill_node(&node_id, cap);
                format!("已将「{node_id}」补满至 {count} 人")
            }
            GameCommand::ReclaimIdleWorkforce => {
                let released = self.workforce.reclaim_all();
                let msg = format!("已一键召回全部在岗人力 ({released} 人)");
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::UpgradeHousing => {
                if let Some(next_tier) = self.workforce.next_housing_tier() {
                    let cost = BigNumber::from_f64(next_tier.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.workforce.apply_housing_upgrade(&next_tier);
                        let msg = format!(
                            "居所扩建为「{}」，人口上限提升至 {} 人!",
                            next_tier.name, self.workforce.total_capacity
                        );
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("扩建「{}」需要 {} 铜钱", next_tier.name, next_tier.cost)
                    }
                } else {
                    ok = false;
                    "居所已达时代 1 最高阶（12 人满编）".to_string()
                }
            }
            GameCommand::ToggleMoraleRation => {
                self.workforce.morale_ration_enabled = !self.workforce.morale_ration_enabled;
                let active = self.workforce.morale_ration_enabled && self.has_morale_supply();
                let msg = if self.workforce.morale_ration_enabled {
                    if active {
                        "已开启口粮/茶饮补给，全员【干劲十足 +25%】生效中".to_string()
                    } else {
                        "已开启口粮/茶饮补给（待泡茶或仓库备主粮后生效 +25%）".to_string()
                    }
                } else {
                    "已关闭口粮/茶饮补给".to_string()
                };
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::FocusReforgeTool { tool_id } => {
                let Some(def) = self.tool_defs.iter().find(|t| t.id == tool_id).cloned() else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知工具 {tool_id}"),
                        hud: self.hud_summary(),
                    };
                };
                if self.workflow_energy < 10.0 {
                    ok = false;
                    "专注磨刀石免费洗练需要 10 点农忙精力".to_string()
                } else if let Some(names) =
                    self.tools.reforge_tool(&tool_id, &self.affixes, &mut self.rng)
                {
                    self.workflow_energy -= 10.0;
                    let msg = format!("【农忙精力 -10】{} 免费洗练词条: [{}]", def.name, names.join(" / "));
                    self.push_event(msg.clone(), Some("fx_tech"));
                    msg
                } else {
                    ok = false;
                    "洗练失败".to_string()
                }
            }
            GameCommand::FocusEnchantTools => {
                if self.workflow_energy < 15.0 {
                    ok = false;
                    "全套工具锋利附魔需要 15 点农忙精力".to_string()
                } else {
                    self.workflow_energy -= 15.0;
                    self.tool_enchant_secs = TOOL_ENCHANT_DURATION_SECS;
                    for t in &mut self.tools.tools {
                        t.sharpness = 100.0;
                    }
                    let msg = "【农忙精力 -15】全套 6 件农具已附魔（1h 锋利度 +25%）".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::CatalyzeBreeding => {
                if self.genetics.active.is_none() {
                    ok = false;
                    "当前暂无进行中的杂交队列".to_string()
                } else if self.breeding_catalyst_active {
                    ok = false;
                    "本轮杂交已注入过农忙精力催化".to_string()
                } else if self.workflow_energy < 30.0 {
                    ok = false;
                    "育种变异催化需要 30 点农忙精力".to_string()
                } else {
                    self.workflow_energy -= 30.0;
                    self.breeding_catalyst_active = true;
                    let msg = "【农忙精力 -30】已注入育种变异催化，本轮稀有基因概率大幅提升!".to_string();
                    self.push_event(msg.clone(), Some("fx_genetics"));
                    msg
                }
            }
            GameCommand::PulseFocus { active_secs } => {
                self.focus_energy =
                    (self.focus_energy + active_secs.max(0.0) * FOCUS_GAIN_PER_ACTIVE_SEC)
                        .min(100.0);
                self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                "专注能量已充能（1m 缓冲已刷新）".to_string()
            }
            GameCommand::ConsumeOfflineFlux { secs } => {
                let used = secs.clamp(0.0, self.offline_flux_secs);
                if used <= 0.0 {
                    ok = false;
                    "离线时间沙漏不足".to_string()
                } else {
                    self.offline_flux_secs -= used;
                    let steps = (used / MACRO_STEP_SECS).floor() as u64;
                    let rem = used - (steps as f64 * MACRO_STEP_SECS);
                    for _ in 0..steps {
                        self.step(MACRO_STEP_SECS);
                    }
                    if rem > 0.0 {
                        self.step(rem);
                    }
                    let msg = format!("已消耗沙漏加速 {:.0} 秒", used);
                    self.push_event(msg.clone(), Some("fx_flux"));
                    msg
                }
            }
            GameCommand::ToggleAutoReplant => {
                self.auto_replant = !self.auto_replant;
                let msg = format!(
                    "自动补种队列: {}",
                    if self.auto_replant { "开启" } else { "暂停" }
                );
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::ActivateFocusOverdrive => {
                self.focus_energy = 100.0;
                self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                if self.workflow_energy >= 20.0 {
                    self.workflow_energy -= 20.0;
                    self.overdrive_secs = OVERDRIVE_DURATION_SECS;
                    if let Some(mut reclaim) = self.reclaim_queue.active.take() {
                        reclaim.elapsed_secs += 900.0;
                        if reclaim.elapsed_secs >= reclaim.duration_secs {
                            self.complete_reclaim_plot(reclaim.target_plot_id);
                        } else {
                            self.reclaim_queue.active = Some(reclaim);
                        }
                    }
                    if let Some(forge) = &mut self.tools.active_forge {
                        forge.elapsed_secs =
                            (forge.elapsed_secs + 900.0).min(forge.duration_secs);
                    }
                    if let Some(active) = &mut self.genetics.active {
                        active.progress_secs =
                            (active.progress_secs + 900.0).min(active.duration_secs);
                    }
                    let msg = "【农忙精力 -20】开启 10m 农忙狂风（全产速 x2，开垦/锻造/育种推进 15m）".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                } else {
                    let msg = "已拉满专注能量 (100%)，凝结 ≥20 点农忙精力可开启农忙狂风".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::ToggleDisguiseSkin { skin_id } => {
                self.skin_id = skin_id;
                let msg = format!("已切换伪装皮肤: {}", self.skin_id);
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::SetBossHidden { hidden } => {
                self.boss_hidden = hidden;
                if hidden {
                    "已进入老板键隐身态".to_string()
                } else {
                    "已恢复浮条显示".to_string()
                }
            }
            GameCommand::EnterEra2 => {
                if self.era2.unlocked {
                    ok = false;
                    "已进入时代 2：自给家园".to_string()
                } else if !self.endgame.festival_completed {
                    ok = false;
                    "需先通关【十里丰收祭】才可迈入时代 2".to_string()
                } else {
                    let copper = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero)
                        .to_f64_clamped();
                    let converted = (copper / 1000.0).min(ERA2_STARTING_SILVER_CAP).max(100.0);
                    self.era2.unlocked = true;
                    // 启动银币不计入时代 2 新增累计赚取银币（total_silver_earned），避免污染后续板块解锁门槛
                    self.era2.silver_coins = BigNumber::from_f64(
                        self.era2.silver_coins.to_f64_clamped() + converted,
                    );
                    let released = self.workforce.total_capacity.clamp(4, 12);
                    self.era2.workforce.total_capacity = released;
                    self.era2.workforce.enforce_invariant();
                    self.endgame.farm_manager_unlocked = true;
                    self.endgame.farm_manager_enabled = true;
                    let msg = format!(
                        "正式迈入时代 2【自给家园】！兑换启动银币 {:.0}，农田管家 0 占用接管旧产线，释放 {released} 名庄园雇工！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 2,
                            tag: "era_start".to_string(),
                            text: "时代 2·自给家园：迈入庄园时代，开启畜牧、加工坊与地下陈酿酒窖。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        2,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra2Workforce { node_id, delta } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let cap = era2_workforce_nodes()
                        .into_iter()
                        .find(|n| n.node_id == node_id)
                        .map(|n| n.default_cap)
                        .unwrap_or(12);
                    match self.era2.workforce.allocate_delta(&node_id, delta, cap) {
                        Ok(cnt) => format!("时代 2 岗位「{node_id}」当前分配 {cnt} 名雇工"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra2Workforce { node_id } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let cap = era2_workforce_nodes()
                        .into_iter()
                        .find(|n| n.node_id == node_id)
                        .map(|n| n.default_cap)
                        .unwrap_or(12);
                    let cnt = self.era2.workforce.fill_node(&node_id, cap);
                    format!("已将时代 2「{node_id}」补满至 {cnt} 名雇工")
                }
            }
            GameCommand::ReclaimEra2IdleWorkforce => {
                let released = self.era2.workforce.reclaim_all();
                let msg = format!("已召回全部时代 2 在岗雇工 ({released} 人)");
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::UpgradeEra2Dorm => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let tiers = era2_dorm_tiers();
                    if let Some(next) = tiers
                        .into_iter()
                        .find(|t| t.level == self.era2.workforce.housing_level + 1)
                    {
                        if self.era2.spend_silver(next.cost as f64) {
                            self.era2.workforce.housing_level = next.level;
                            self.era2.workforce.total_capacity =
                                self.era2.workforce.total_capacity.max(next.capacity);
                            let msg = format!(
                                "雇工宿舍扩建为「{}」，庄园雇工上限提升至 {} 人！",
                                next.name, self.era2.workforce.total_capacity
                            );
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("扩建「{}」需要 {} 银币", next.name, next.cost)
                        }
                    } else {
                        ok = false;
                        "雇工宿舍已达时代 2 最高阶（36 人满编）".to_string()
                    }
                }
            }
            GameCommand::SetTrusteeshipRatios {
                feed_pct,
                cellar_pct,
                market_pct,
            } => match self
                .era2
                .trusteeship
                .set_ratios(feed_pct, cellar_pct, market_pct)
            {
                Ok(()) => format!(
                    "托管流向已调整：饲料 {feed_pct}% / 酒窖灶台 {cellar_pct}% / 集市 {market_pct}%"
                ),
                Err(err) => {
                    ok = false;
                    err
                }
            },
            GameCommand::SetTrusteeshipSafetyFloor { floor } => {
                self.era2.trusteeship.set_safety_floor(floor);
                format!(
                    "时代 1 原料安全库存底线已设为 {}",
                    self.era2.trusteeship.safety_stock_floor
                )
            }
            GameCommand::BuildOrUpgradeBarn {
                barn_id,
                target_tier,
            } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let mut silver_f64 = self.era2.silver_coins.to_f64_clamped();
                    match build_or_upgrade_barn(
                        &mut self.era2.livestock,
                        &mut silver_f64,
                        self.era2.reputation,
                        barn_id,
                        target_tier,
                    ) {
                        Ok(msg) => {
                            self.era2.silver_coins = BigNumber::from_f64(silver_f64.max(0.0));
                            self.push_event(msg.clone(), Some("fx_era2"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AssignBarnSpecies {
                barn_id,
                species_id,
            } => {
                let Some(sp) = find_species(&species_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知家畜物种 {species_id}"),
                        hud: self.hud_summary(),
                    };
                };
                if let Some(barn) = self
                    .era2
                    .livestock
                    .barns
                    .iter_mut()
                    .find(|b| b.barn_id == barn_id)
                {
                    if barn.tier < sp.tier {
                        ok = false;
                        format!("{} 需 {} 阶及以上牧舍才可饲养", sp.name, sp.tier)
                    } else {
                        barn.species_id = sp.id;
                        barn.progress_secs = 0.0;
                        barn.ready_count = 0;
                        format!("牧舍 #{barn_id} 已改养「{}」", sp.name)
                    }
                } else {
                    ok = false;
                    format!("未找到牧舍 #{barn_id}")
                }
            }
            GameCommand::AssignBarnFeed { barn_id, feed_id } => {
                let feed = find_feed(&feed_id);
                if let Some(barn) = self
                    .era2
                    .livestock
                    .barns
                    .iter_mut()
                    .find(|b| b.barn_id == barn_id)
                {
                    barn.feed_id = feed.id;
                    format!("牧舍 #{barn_id} 已挂载精饲料「{}」", feed.name)
                } else {
                    ok = false;
                    format!("未找到牧舍 #{barn_id}")
                }
            }
            GameCommand::HarvestBarn { barn_id } => {
                if let Some(barn) = self
                    .era2
                    .livestock
                    .barns
                    .iter_mut()
                    .find(|b| b.barn_id == barn_id)
                {
                    if barn.ready_count == 0 {
                        ok = false;
                        format!("牧舍 #{barn_id} 暂无待收产出")
                    } else if let Some(sp) = find_species(&barn.species_id) {
                        let qty = barn.ready_count.saturating_mul(sp.base_yield);
                        barn.ready_count = 0;
                        *self.era2.goods.entry(sp.product_id).or_insert(0) += qty;
                        let entry = self
                            .era2
                            .livestock
                            .species_mastery
                            .entry(sp.id)
                            .or_insert(0);
                        *entry = (*entry).saturating_add(1);
                        self.era2.livestock.total_animal_harvests += qty;
                        format!("手动收取牧舍 #{barn_id}：{} ×{qty}", sp.product_name)
                    } else {
                        ok = false;
                        "未知物种".to_string()
                    }
                } else {
                    ok = false;
                    format!("未找到牧舍 #{barn_id}")
                }
            }
            GameCommand::HarvestAllBarns => {
                let mut total_qty = 0_u64;
                let mut barns_cnt = 0_u32;
                let trial_pure = self
                    .era2
                    .progression
                    .completed_trials
                    .iter()
                    .any(|t| t == "trial_pureblood");
                for barn in &mut self.era2.livestock.barns {
                    if barn.ready_count == 0 {
                        continue;
                    }
                    if let Some(sp) = find_species(&barn.species_id) {
                        let pure_mult = if self
                            .era2
                            .livestock
                            .pureblood_certified
                            .contains(&barn.species_id)
                        {
                            2
                        } else {
                            1
                        };
                        let trial_mult = if trial_pure { 1.3 } else { 1.0 };
                        let qty = ((barn.ready_count.saturating_mul(sp.base_yield) * pure_mult)
                            as f64
                            * trial_mult)
                            .round() as u64;
                        barn.ready_count = 0;
                        *self.era2.goods.entry(sp.product_id).or_insert(0) += qty.max(1);
                        self.era2.livestock.total_animal_harvests += 1;
                        let cur_xp = self
                            .era2
                            .livestock
                            .species_mastery
                            .get(&barn.species_id)
                            .copied()
                            .unwrap_or(0);
                        self.era2
                            .livestock
                            .species_mastery
                            .insert(barn.species_id.clone(), (cur_xp + 1).min(99));
                        total_qty += qty.max(1);
                        barns_cnt += 1;
                    }
                }
                if barns_cnt == 0 {
                    ok = false;
                    "暂无可收获的牧舍产出".to_string()
                } else {
                    let msg = format!("一键收牧 {barns_cnt} 座牧舍，获得 {total_qty} 件牧场物产");
                    self.push_event(msg.clone(), Some("fx_harvest"));
                    msg
                }
            }
            GameCommand::SellEra2Good { good_id, amount } => {
                let owned = self.era2.goods.get(&good_id).copied().unwrap_or(0);
                let qty = amount.min(owned);
                if qty == 0 {
                    ok = false;
                    "可出售库存不足".to_string()
                } else {
                    let price = default_livestock_species()
                        .into_iter()
                        .find(|s| s.product_id == good_id)
                        .map(|s| s.base_silver_price)
                        .or_else(|| find_workshop_recipe(&good_id).map(|r| r.base_silver_price))
                        .unwrap_or(10);
                    let sold_prev = self.era2.market_sales_count.get(&good_id).copied().unwrap_or(0);
                    let sat = market_saturation_multiplier(sold_prev);
                    let is_dairy = good_id.starts_with("ws_dairy_")
                        || matches!(
                            good_id.as_str(),
                            "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                        );
                    let aura_09_mult = if is_dairy && self.era2.greenhouse.has_aura("aura_09") {
                        1.25
                    } else {
                        1.0
                    };
                    let silver = (qty as f64) * (price as f64) * sat * aura_09_mult;
                    *self.era2.goods.entry(good_id.clone()).or_insert(0) -= qty;
                    let cur_sold = self.era2.market_sales_count.entry(good_id).or_insert(0);
                    *cur_sold = cur_sold.saturating_add(qty.min(u32::MAX as u64) as u32);
                    self.era2.add_silver(silver);
                    format!("集市售出 ×{qty}，获得 {silver:.0} 银币（市场系数 {:.0}%）", sat * 100.0)
                }
            }
            GameCommand::SellAllEra2Goods => {
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;
                let species = default_livestock_species();
                let ws_recipes = default_workshop_recipes();
                let has_aura_09 = self.era2.greenhouse.has_aura("aura_09");
                let keys: Vec<String> = self.era2.goods.keys().cloned().collect();
                for gid in keys {
                    let qty = self.era2.goods.get(&gid).copied().unwrap_or(0);
                    if qty == 0 {
                        continue;
                    }
                    let price = species
                        .iter()
                        .find(|s| s.product_id == gid)
                        .map(|s| s.base_silver_price)
                        .or_else(|| {
                            ws_recipes
                                .iter()
                                .find(|r| r.id == gid)
                                .map(|r| r.base_silver_price)
                        })
                        .unwrap_or(10);
                    let sold_prev = self.era2.market_sales_count.get(&gid).copied().unwrap_or(0);
                    let sat = market_saturation_multiplier(sold_prev);
                    let is_dairy = gid.starts_with("ws_dairy_")
                        || matches!(
                            gid.as_str(),
                            "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                        );
                    let aura_09_mult = if is_dairy && has_aura_09 { 1.25 } else { 1.0 };
                    total_silver += (qty as f64) * (price as f64) * sat * aura_09_mult;
                    total_qty += qty;
                    self.era2.goods.insert(gid.clone(), 0);
                    let cur_sold = self.era2.market_sales_count.entry(gid).or_insert(0);
                    *cur_sold = cur_sold.saturating_add(qty.min(u32::MAX as u64) as u32);
                }
                if total_qty == 0 {
                    ok = false;
                    "时代 2 暂无可出售的牧场产出".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!("集市一键售出 {total_qty} 件产出，获得 {total_silver:.0} 银币");
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::StartAnimalBreeding {
                species_id,
                use_catalyst,
            } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.livestock.active_breeding.is_some() {
                    ok = false;
                    "《百兽血统谱》已有配种队列进行中".to_string()
                } else if find_species(&species_id).is_none() {
                    ok = false;
                    "未知物种".to_string()
                } else {
                    let lv = self
                        .era2
                        .livestock
                        .species_mastery
                        .get(&species_id)
                        .copied()
                        .unwrap_or(0);
                    if lv < 10 {
                        ok = false;
                        format!("双亲育种需该物种熟练度达到 Lv.10（当前 Lv.{lv}）")
                    } else if use_catalyst && self.era2.craftsmanship_energy < 30.0 {
                        ok = false;
                        "注入异色催化需要 30 点匠心催化".to_string()
                    } else if !self.era2.spend_silver(ANIMAL_BREEDING_SILVER_COST as f64) {
                        ok = false;
                        format!("育种需要 {} 银币", ANIMAL_BREEDING_SILVER_COST)
                    } else {
                        if use_catalyst {
                            self.era2.craftsmanship_energy -= 30.0;
                        }
                        self.era2.livestock.active_breeding = Some(ActiveAnimalBreeding {
                            species_id: species_id.clone(),
                            progress_secs: 0.0,
                            duration_secs: ANIMAL_BREEDING_DURATION_SECS,
                            catalyst_used: use_catalyst,
                        });
                        format!(
                            "已开启【{species_id}】双亲育种{}",
                            if use_catalyst { "（已注异色催化）" } else { "" }
                        )
                    }
                }
            }
            GameCommand::ClaimAnimalBreeding => {
                let aura_02 = if self.era2.greenhouse.has_aura("aura_02") {
                    1.25
                } else {
                    1.0
                };
                let trial_03 = if self
                    .era2
                    .progression
                    .completed_trials
                    .iter()
                    .any(|t| t == "trial_pureblood")
                {
                    1.30
                } else {
                    1.0
                };
                let style_07 = if self.era2.manor.has_style_set("style_07") {
                    1.12
                } else {
                    1.0
                };
                match claim_animal_breeding_with_bonus(
                    &mut self.era2.livestock,
                    &mut self.rng,
                    aura_02 * trial_03 * style_07,
                ) {
                    Ok(msg) => {
                        self.era2.reputation += 25;
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UnlockMasterAniu => {
                if self.era2.livestock.master_aniu_unlocked {
                    ok = false;
                    "大师【牧童阿牛】已驻扎牧场".to_string()
                } else if self.era2.livestock.barns.len() < 2 {
                    ok = false;
                    format!("聘请【牧童阿牛】需拥有牧舍 ≥ 2 座（当前 {}/2）", self.era2.livestock.barns.len())
                } else if self.era2.spend_silver(MASTER_ANIU_UNLOCK_COST as f64) {
                    self.era2.livestock.master_aniu_unlocked = true;
                    self.era2.livestock.master_aniu_enabled = true;
                    let msg = "已聘请大师帮工【牧童阿牛】驻扎牧场（0 雇工占用，全牧舍托管）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【牧童阿牛】需要 {} 银币", MASTER_ANIU_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterAniu => {
                if !self.era2.livestock.master_aniu_unlocked {
                    ok = false;
                    "尚未聘请【牧童阿牛】".to_string()
                } else {
                    self.era2.livestock.master_aniu_enabled = !self.era2.livestock.master_aniu_enabled;
                    format!(
                        "【牧童阿牛】牧场托管：{}",
                        if self.era2.livestock.master_aniu_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::Era2FocusOverdrive => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 25.0 {
                    ok = false;
                    "工坊超频爆发需要 25 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 25.0;
                    self.era2.workshop_overdrive_secs = ERA2_OVERDRIVE_DURATION_SECS;
                    self.era2.workshops.overdrive_crit_ready = true;
                    let msg = "【匠心催化 -25】开启 15 分钟全庄园匠心超频（牧场/工坊产速 x2，工坊必触发 1 次完美 ×3 暴击）".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::Era2FocusCellarWarp => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 30.0 {
                    ok = false;
                    "酒窖时间折跃需要 30 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 30.0;
                    self.era2.cellar_warp_count += 1;
                    let warped = warp_all_barrels(&mut self.era2.cellar, CELLAR_WARP_SECS);
                    if let Some(b) = &mut self.era2.livestock.active_build {
                        b.progress_secs = (b.progress_secs + 1800.0).min(b.duration_secs);
                    }
                    if let Some(br) = &mut self.era2.livestock.active_breeding {
                        br.progress_secs = (br.progress_secs + 1800.0).min(br.duration_secs);
                    }
                    let msg = format!("【匠心催化 -30】酒窖时间折跃：{warped} 个在窖酒桶真实陈酿进度向前推进 3 小时！");
                    self.push_event(msg.clone(), Some("fx_flux"));
                    msg
                }
            }
            GameCommand::Era2FocusShinyCatalyst => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 30.0 {
                    ok = false;
                    "血统异色催化需要 30 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 30.0;
                    self.era2.breeding_shiny_catalyst_active = true;
                    if let Some(br) = &mut self.era2.livestock.active_breeding {
                        br.catalyst_used = true;
                    }
                    let msg = "【匠心催化 -30】血统异色催化已激活，紫/金词条与闪光亚种概率翻倍".to_string();
                    self.push_event(msg.clone(), Some("fx_era2"));
                    msg
                }
            }
            GameCommand::Era2FocusCraftEngrave => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 20.0 {
                    ok = false;
                    "手工艺双词条铭刻需要 20 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 20.0;
                    self.era2.craft_engrave_charges += 1;
                    let msg = "【匠心催化 -20】已储备 1 次手工艺稀有词条铭刻次数".to_string();
                    self.push_event(msg.clone(), Some("fx_tech"));
                    msg
                }
            }
            GameCommand::SetWorkshopRecipe {
                workshop_id,
                queue_idx,
                recipe_id,
            } => {
                let Some(kind) = WorkshopKind::parse(&workshop_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知作坊 {workshop_id}"),
                        hud: self.hud_summary(),
                    };
                };
                let Some(recipe) = find_workshop_recipe(&recipe_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知配方 {recipe_id}"),
                        hud: self.hud_summary(),
                    };
                };
                if recipe.workshop != kind {
                    ok = false;
                    "配方与作坊类型不匹配".to_string()
                } else {
                    self.era2.workshops.ensure_buildings();
                    if let Some(b) = self
                        .era2
                        .workshops
                        .buildings
                        .iter_mut()
                        .find(|b| b.kind == kind)
                    {
                        if let Some(q) = b.queues.iter_mut().find(|q| q.queue_idx == queue_idx) {
                            q.recipe_id = recipe.id;
                            q.progress_secs = 0.0;
                            format!("{} 队列 #{} 已切换为【{}】", kind.label(), queue_idx, recipe.name)
                        } else {
                            ok = false;
                            format!("未找到队列 #{queue_idx}")
                        }
                    } else {
                        ok = false;
                        "作坊未初始化".to_string()
                    }
                }
            }
            GameCommand::UpgradeWorkshopQueues { workshop_id } => {
                let Some(kind) = WorkshopKind::parse(&workshop_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知作坊 {workshop_id}"),
                        hud: self.hud_summary(),
                    };
                };
                self.era2.workshops.ensure_buildings();
                let cur_q = self
                    .era2
                    .workshops
                    .buildings
                    .iter()
                    .find(|b| b.kind == kind)
                    .map(|b| b.unlocked_queues)
                    .unwrap_or(1);
                if let Some(cost) = workshop_queue_upgrade_cost(cur_q) {
                    if self.era2.spend_silver(cost as f64) {
                        if let Some(b) = self
                            .era2
                            .workshops
                            .buildings
                            .iter_mut()
                            .find(|b| b.kind == kind)
                        {
                            b.unlocked_queues = (b.unlocked_queues + 1).min(MAX_QUEUES_PER_WORKSHOP);
                            let next_idx = b.unlocked_queues;
                            let default_rid = default_workshop_recipes()
                                .into_iter()
                                .find(|r| r.workshop == kind)
                                .map(|r| r.id)
                                .unwrap_or_default();
                            b.queues.push(WorkshopQueueState {
                                queue_idx: next_idx,
                                recipe_id: default_rid,
                                progress_secs: 0.0,
                                loop_enabled: true,
                            });
                            let msg = format!("{} 已扩建至 {} 条并行队列！", kind.label(), next_idx);
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            "作坊不存在".to_string()
                        }
                    } else {
                        ok = false;
                        format!("扩建并行队列需要 {} 银币", cost)
                    }
                } else {
                    ok = false;
                    format!("{} 已达最大并行队列 (3 条)", kind.label())
                }
            }
            GameCommand::ToggleWorkshopLoop {
                workshop_id,
                queue_idx,
            } => {
                let Some(kind) = WorkshopKind::parse(&workshop_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知作坊 {workshop_id}"),
                        hud: self.hud_summary(),
                    };
                };
                self.era2.workshops.ensure_buildings();
                if let Some(q) = self
                    .era2
                    .workshops
                    .buildings
                    .iter_mut()
                    .find(|b| b.kind == kind)
                    .and_then(|b| b.queues.iter_mut().find(|q| q.queue_idx == queue_idx))
                {
                    q.loop_enabled = !q.loop_enabled;
                    format!(
                        "{} 队列 #{queue_idx} 循环加工：{}",
                        kind.label(),
                        if q.loop_enabled { "开启" } else { "暂停" }
                    )
                } else {
                    ok = false;
                    "队列不存在".to_string()
                }
            }
            GameCommand::LoadCellarSlot {
                slot_id,
                recipe_id,
                barrel_id,
                target_tier,
            } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if let Some(recipe) = find_cellar_recipe(&recipe_id) {
                    self.era2.cellar.ensure_slots();
                    let chosen_barrel = barrel_id.unwrap_or_else(|| "oak".to_string());
                    if !self.era2.cellar.unlocked_barrels.contains(&chosen_barrel) {
                        ok = false;
                        format!("尚未购置容器桶型 {chosen_barrel}")
                    } else {
                        let used_pool = if self.era2.trusteeship.raw_craft_supply_pool
                            >= recipe.raw_craft_cost
                        {
                            self.era2.trusteeship.raw_craft_supply_pool -= recipe.raw_craft_cost;
                            true
                        } else {
                            self.era2.spend_silver(recipe.raw_craft_cost * 3.0)
                        };
                        if !used_pool {
                            ok = false;
                            format!("装桶需要原料 {:.0} 或 {:.0} 银币", recipe.raw_craft_cost, recipe.raw_craft_cost * 3.0)
                        } else if let Some(slot) = self
                            .era2
                            .cellar
                            .slots
                            .iter_mut()
                            .find(|s| s.slot_id == slot_id)
                        {
                            slot.recipe_id = Some(recipe.id);
                            slot.barrel_id = chosen_barrel;
                            slot.elapsed_secs = 0.0;
                            if let Some(tt) = target_tier {
                                slot.target_tier = tt.clamp(1, 7);
                            }
                            format!("槽位 #{slot_id} 已装桶陈酿【{}】", recipe.name)
                        } else {
                            ok = false;
                            format!("未找到槽位 #{slot_id}")
                        }
                    }
                } else {
                    ok = false;
                    format!("未知酒窖配方 {recipe_id}")
                }
            }
            GameCommand::UncorkCellarSlot { slot_id } => {
                let prev_leg = self.era2.cellar.legendary_uncorked;
                match uncork_cellar_slot(&mut self.era2.cellar, slot_id, &mut self.rng) {
                    Ok((sv, rep, msg, _)) => {
                        self.era2.add_silver(sv);
                        self.era2.reputation += rep;
                        self.push_event(msg.clone(), Some("fx_era2"));
                        if prev_leg == 0 && self.era2.cellar.legendary_uncorked >= 1 {
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 2,
                                    tag: "cellar".to_string(),
                                    text: format!("时代 2·自给家园：地下酒窖首次出窖 7 阶传世孤品（{msg}）。"),
                                },
                            );
                        }
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UncorkAllReadyCellar => {
                self.era2.cellar.ensure_slots();
                let ready_ids: Vec<u32> = self
                    .era2
                    .cellar
                    .slots
                    .iter()
                    .filter(|s| {
                        s.recipe_id.is_some()
                            && aging_tier_for_secs(s.elapsed_secs).0 >= s.target_tier
                    })
                    .map(|s| s.slot_id)
                    .collect();
                if ready_ids.is_empty() {
                    ok = false;
                    "当前暂无达到目标阶位的可出窖陈酿".to_string()
                } else {
                    let mut total_sv = 0.0;
                    let mut total_rep = 0_u64;
                    let mut count = 0_usize;
                    for sid in ready_ids {
                        if let Ok((sv, rep, _, _)) =
                            uncork_cellar_slot(&mut self.era2.cellar, sid, &mut self.rng)
                        {
                            total_sv += sv;
                            total_rep += rep;
                            count += 1;
                        }
                    }
                    self.era2.add_silver(total_sv);
                    self.era2.reputation += total_rep;
                    let msg = format!("批量出窖 {count} 桶陈酿 → +{total_sv:.0} 银币，口碑 +{total_rep}");
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::ExpandCellarSlots => {
                self.era2.cellar.ensure_slots();
                if let Some((next_cap, cost, req_rep)) =
                    cellar_expand_spec(self.era2.cellar.slot_capacity)
                {
                    if self.era2.reputation < req_rep {
                        ok = false;
                        format!("扩建至 {next_cap} 槽需要庄园口碑达到 {req_rep}")
                    } else if self.era2.spend_silver(cost as f64) {
                        self.era2.cellar.slot_capacity = next_cap.min(MAX_CELLAR_SLOTS);
                        self.era2.cellar.ensure_slots();
                        let msg = format!("地下酒窖已扩建至 {} 槽！", self.era2.cellar.slot_capacity);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("扩建酒窖需要 {cost} 银币")
                    }
                } else {
                    ok = false;
                    "酒窖已达最大容量 (36 槽)".to_string()
                }
            }
            GameCommand::UnlockBarrelType { barrel_id } => {
                let barrel = find_barrel(&barrel_id);
                if self.era2.cellar.unlocked_barrels.contains(&barrel.id) {
                    ok = false;
                    format!("{} 已解锁", barrel.name)
                } else if self.era2.spend_silver(barrel.silver_cost as f64) {
                    self.era2.cellar.unlocked_barrels.push(barrel.id.clone());
                    let msg = format!("永久购置酒桶材质【{}】（{}）", barrel.name, barrel.desc);
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("购置【{}】需要 {} 银币", barrel.name, barrel.silver_cost)
                }
            }
            GameCommand::UnlockMasterBrewer => {
                if self.era2.cellar.master_brewer_unlocked {
                    ok = false;
                    "大师【老酿酒师】已驻扎酒窖".to_string()
                } else if self.era2.cellar.total_uncorked < 5 {
                    ok = false;
                    format!("聘请【老酿酒师】需累计出窖 ≥ 5 桶（当前 {}/5）", self.era2.cellar.total_uncorked)
                } else if self.era2.spend_silver(MASTER_BREWER_UNLOCK_COST as f64) {
                    self.era2.cellar.master_brewer_unlocked = true;
                    self.era2.cellar.master_brewer_enabled = true;
                    let msg = "已聘请大师帮工【老酿酒师】驻扎酒窖（0 雇工占用，按目标阶位自动出窖续酿）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【老酿酒师】需要 {} 银币", MASTER_BREWER_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterBrewer => {
                if !self.era2.cellar.master_brewer_unlocked {
                    ok = false;
                    "尚未聘请【老酿酒师】".to_string()
                } else {
                    self.era2.cellar.master_brewer_enabled = !self.era2.cellar.master_brewer_enabled;
                    format!(
                        "【老酿酒师】自动分轨出窖：{}",
                        if self.era2.cellar.master_brewer_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::SetMasterBrewerTargetTier { target_tier } => {
                self.era2.cellar.master_brewer_target_tier = target_tier.clamp(1, 7);
                format!(
                    "老酿酒师默认自动出窖目标阶位已设为 {} 阶",
                    self.era2.cellar.master_brewer_target_tier
                )
            }
            GameCommand::SelectKitchenDish { dish_id } => {
                if let Some(d) = find_dish(&dish_id) {
                    self.era2.kitchen.selected_recipe_id = d.id;
                    self.era2.kitchen.cook_progress_secs = 0.0;
                    format!("灶台已切换烹饪【{}】", d.name)
                } else {
                    ok = false;
                    format!("未知料理 {dish_id}")
                }
            }
            GameCommand::ToggleKitchenLoop => {
                self.era2.kitchen.loop_cook = !self.era2.kitchen.loop_cook;
                format!(
                    "灶台自动烹饪：{}",
                    if self.era2.kitchen.loop_cook { "开启" } else { "暂停" }
                )
            }
            GameCommand::EatKitchenDish { slot, dish_id } => {
                let aura_05 = if self.era2.greenhouse.has_aura("aura_05") {
                    1.30
                } else {
                    1.0
                };
                let style_03 = if self.era2.manor.has_style_set("style_03") {
                    1.12
                } else {
                    1.0
                };
                match eat_dish_with_duration_mult(
                    &mut self.era2.kitchen,
                    slot,
                    &dish_id,
                    aura_05 * style_03,
                ) {
                    Ok(msg) => {
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UnlockMasterChef => {
                if self.era2.kitchen.master_chef_unlocked {
                    ok = false;
                    "大师【灶台大厨】已驻扎厨房".to_string()
                } else if self.era2.kitchen.total_cooked < 15 {
                    ok = false;
                    format!("聘请【灶台大厨】需累计烹饪 ≥ 15 道（当前 {}/15）", self.era2.kitchen.total_cooked)
                } else if self.era2.spend_silver(MASTER_CHEF_UNLOCK_COST as f64) {
                    self.era2.kitchen.master_chef_unlocked = true;
                    self.era2.kitchen.master_chef_enabled = true;
                    let msg = "已聘请大师帮工【灶台大厨】（0 雇工占用，自动烹饪与续餐）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【灶台大厨】需要 {} 银币", MASTER_CHEF_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterChef => {
                if !self.era2.kitchen.master_chef_unlocked {
                    ok = false;
                    "尚未聘请【灶台大厨】".to_string()
                } else {
                    self.era2.kitchen.master_chef_enabled = !self.era2.kitchen.master_chef_enabled;
                    format!(
                        "【灶台大厨】托管：{}",
                        if self.era2.kitchen.master_chef_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::SetCraftRecipe { line, recipe_id } => {
                let Some(cl) = CraftLine::parse(&line) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知工艺线 {line}"),
                        hud: self.hud_summary(),
                    };
                };
                let Some(recipe) = find_craft_recipe(&recipe_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知工艺配方 {recipe_id}"),
                        hud: self.hud_summary(),
                    };
                };
                if recipe.line != cl {
                    ok = false;
                    "配方与工艺线不匹配".to_string()
                } else {
                    self.era2.crafts.ensure_queues();
                    if let Some(q) = self.era2.crafts.queues.iter_mut().find(|q| q.line == cl) {
                        q.recipe_id = recipe.id;
                        q.progress_secs = 0.0;
                    }
                    format!("{} 已切换制作【{}】", cl.label(), recipe.name)
                }
            }
            GameCommand::ToggleCraftLoop { line } => {
                let Some(cl) = CraftLine::parse(&line) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知工艺线 {line}"),
                        hud: self.hud_summary(),
                    };
                };
                self.era2.crafts.ensure_queues();
                if let Some(q) = self.era2.crafts.queues.iter_mut().find(|q| q.line == cl) {
                    q.loop_enabled = !q.loop_enabled;
                    format!(
                        "{} 循环制作：{}",
                        cl.label(),
                        if q.loop_enabled { "开启" } else { "暂停" }
                    )
                } else {
                    ok = false;
                    "队列不存在".to_string()
                }
            }
            GameCommand::UnlockNaturalDye { dye_id } => {
                if self.era2.crafts.unlocked_dyes.contains(&dye_id) {
                    ok = false;
                    "该天然染料已解锁".to_string()
                } else if let Some(dye) = default_natural_dyes().into_iter().find(|d| d.id == dye_id)
                {
                    if self.era2.spend_silver(dye.silver_cost as f64) {
                        self.era2.crafts.unlocked_dyes.push(dye.id);
                        let msg = format!("解锁天然染料【{}】（纺织品售价 +{}%）", dye.name, dye.textile_bonus_pct);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("解锁【{}】需要 {} 银币", dye.name, dye.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知染料 {dye_id}")
                }
            }
            GameCommand::EngraveCraftGood { item_id } => {
                if self.era2.craft_engrave_charges == 0 {
                    ok = false;
                    "匠心铭刻次数不足，请先点击「工艺铭刻 (-20)」储备".to_string()
                } else {
                    let owned = self.era2.crafts.craft_stock.get(&item_id).copied().unwrap_or(0);
                    if owned == 0 {
                        ok = false;
                        "暂无可铭刻的普通工艺品".to_string()
                    } else {
                        *self.era2.crafts.craft_stock.entry(item_id.clone()).or_insert(0) -= 1;
                        *self.era2.crafts.engraved_stock.entry(item_id.clone()).or_insert(0) += 1;
                        self.era2.craft_engrave_charges -= 1;
                        self.era2.crafts.total_engraved += 1;
                        let name = find_craft_recipe(&item_id).map(|r| r.name).unwrap_or(item_id);
                        let msg = format!("【双词条铭刻】{} 升级为传世铭刻品（售价 ×1.8）！", name);
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    }
                }
            }
            GameCommand::SellCraftGood { item_id, amount } => {
                let norm = self.era2.crafts.craft_stock.get(&item_id).copied().unwrap_or(0);
                let eng = self.era2.crafts.engraved_stock.get(&item_id).copied().unwrap_or(0);
                if norm + eng == 0 {
                    ok = false;
                    "暂无该工艺品库存".to_string()
                } else {
                    let recipe = find_craft_recipe(&item_id);
                    let base = recipe.as_ref().map(|r| r.base_silver_price).unwrap_or(100) as f64;
                    let dye_bonus = if recipe.as_ref().is_some_and(|r| r.line == CraftLine::Textile) {
                        1.0 + (self.era2.crafts.unlocked_dyes.len() as f64) * 0.08
                    } else {
                        1.0
                    };
                    let aura_08_mult = if self.era2.greenhouse.has_aura("aura_08") {
                        1.20
                    } else {
                        1.0
                    };
                    let sell_eng = amount.min(eng);
                    let sell_norm = (amount.saturating_sub(sell_eng)).min(norm);
                    *self.era2.crafts.engraved_stock.entry(item_id.clone()).or_insert(0) -= sell_eng;
                    *self.era2.crafts.craft_stock.entry(item_id).or_insert(0) -= sell_norm;
                    let silver = ((sell_norm as f64) + (sell_eng as f64) * ENGRAVE_SILVER_MULTIPLIER)
                        * base
                        * dye_bonus
                        * aura_08_mult;
                    self.era2.add_silver(silver);
                    format!("非食品工艺品售出 ×{}（含铭刻 {}），获得 {silver:.0} 银币", sell_norm + sell_eng, sell_eng)
                }
            }
            GameCommand::SellAllCraftGoods => {
                let recipes = default_craft_recipes();
                let dye_bonus_textile = 1.0 + (self.era2.crafts.unlocked_dyes.len() as f64) * 0.08;
                let aura_08_mult = if self.era2.greenhouse.has_aura("aura_08") {
                    1.20
                } else {
                    1.0
                };
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;
                for r in &recipes {
                    let norm = self.era2.crafts.craft_stock.remove(&r.id).unwrap_or(0);
                    let eng = self.era2.crafts.engraved_stock.remove(&r.id).unwrap_or(0);
                    if norm + eng > 0 {
                        let mult = if r.line == CraftLine::Textile { dye_bonus_textile } else { 1.0 };
                        total_silver += ((norm as f64) + (eng as f64) * ENGRAVE_SILVER_MULTIPLIER)
                            * (r.base_silver_price as f64)
                            * mult
                            * aura_08_mult;
                        total_qty += norm + eng;
                    }
                }
                if total_qty == 0 {
                    ok = false;
                    "暂无可出售的工艺品".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!("售出全部 {total_qty} 件工艺品（免受食品市场降价），获得 {total_silver:.0} 银币");
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::UnlockMasterEmbroiderer => {
                if self.era2.crafts.master_embroiderer_unlocked {
                    ok = false;
                    "大师【巧手绣娘】已驻扎工坊".to_string()
                } else if self.era2.crafts.total_crafted < 12 {
                    ok = false;
                    format!("聘请【巧手绣娘】需制作工艺品 ≥ 12 件（当前 {}/12）", self.era2.crafts.total_crafted)
                } else if self.era2.spend_silver(MASTER_EMBROIDERER_UNLOCK_COST as f64) {
                    self.era2.crafts.master_embroiderer_unlocked = true;
                    self.era2.crafts.master_embroiderer_enabled = true;
                    let msg = "已聘请大师帮工【巧手绣娘】（0 雇工占用，托管全部 3 条工艺产线）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【巧手绣娘】需要 {} 银币", MASTER_EMBROIDERER_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterEmbroiderer => {
                if !self.era2.crafts.master_embroiderer_unlocked {
                    ok = false;
                    "尚未聘请【巧手绣娘】".to_string()
                } else {
                    self.era2.crafts.master_embroiderer_enabled =
                        !self.era2.crafts.master_embroiderer_enabled;
                    format!(
                        "【巧手绣娘】托管：{}",
                        if self.era2.crafts.master_embroiderer_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::UnlockGreenhouseZone { zone_id } => {
                self.era2.greenhouse.ensure_zones();
                let zone_info = self
                    .era2
                    .greenhouse
                    .zones
                    .iter()
                    .find(|z| z.zone.id() == zone_id)
                    .map(|z| (z.unlocked, z.zone));
                if let Some((unlocked, zone)) = zone_info {
                    if unlocked {
                        ok = false;
                        format!("{} 已解锁", zone.label())
                    } else {
                        let (cost, req_rep) = zone.unlock_cost();
                        if self.era2.reputation < req_rep {
                            ok = false;
                            format!("解锁{}需要庄园口碑达到 {req_rep}", zone.label())
                        } else if self.era2.spend_silver(cost as f64) {
                            if let Some(z) = self
                                .era2
                                .greenhouse
                                .zones
                                .iter_mut()
                                .find(|z| z.zone.id() == zone_id)
                            {
                                z.unlocked = true;
                            }
                            let msg = format!("已建成恒温温室【{}】！", zone.label());
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("建造{}需要 {cost} 银币", zone.label())
                        }
                    }
                } else {
                    ok = false;
                    format!("未知温室分区 {zone_id}")
                }
            }
            GameCommand::SelectGreenhouseCrop { zone_id, crop_id } => {
                let crops = default_greenhouse_crops();
                let Some(crop) = crops.into_iter().find(|c| c.id == crop_id) else {
                    ok = false;
                    return CommandResult {
                        ok,
                        message: format!("未知温室珍品 {crop_id}"),
                        hud: self.hud_summary(),
                    };
                };
                self.era2.greenhouse.ensure_zones();
                if let Some(z) = self
                    .era2
                    .greenhouse
                    .zones
                    .iter_mut()
                    .find(|z| z.zone.id() == zone_id)
                {
                    if z.zone != crop.zone {
                        ok = false;
                        format!("{} 需在{}种植", crop.name, crop.zone.label())
                    } else {
                        z.crop_id = crop.id;
                        z.progress_secs = 0.0;
                        format!("{} 已改种【{}】", z.zone.label(), crop.name)
                    }
                } else {
                    ok = false;
                    format!("未知温室分区 {zone_id}")
                }
            }
            GameCommand::SelectFragranceRecipe { recipe_id } => {
                if let Some(f) = default_fragrances().into_iter().find(|f| f.id == recipe_id) {
                    self.era2.greenhouse.distill_recipe_id = f.id;
                    self.era2.greenhouse.distill_progress_secs = 0.0;
                    format!("香氛蒸馏坊已切换为【{}】", f.name)
                } else {
                    ok = false;
                    format!("未知香氛配方 {recipe_id}")
                }
            }
            GameCommand::ToggleFragranceLoop => {
                self.era2.greenhouse.distill_loop = !self.era2.greenhouse.distill_loop;
                format!(
                    "香氛循环蒸馏：{}",
                    if self.era2.greenhouse.distill_loop { "开启" } else { "暂停" }
                )
            }
            GameCommand::ToggleManorAura { aura_id } => {
                if let Some(pos) = self
                    .era2
                    .greenhouse
                    .active_auras
                    .iter()
                    .position(|a| a == &aura_id)
                {
                    self.era2.greenhouse.active_auras.remove(pos);
                    format!("已关闭庄园相邻光环 {aura_id}")
                } else if self.era2.greenhouse.active_auras.len() >= MAX_ACTIVE_AURAS {
                    ok = false;
                    format!("同时最多激活 {MAX_ACTIVE_AURAS} 个庄园相邻光环")
                } else if let Some(def) = default_manor_auras().into_iter().find(|a| a.id == aura_id)
                {
                    self.era2.greenhouse.active_auras.push(def.id);
                    format!("已激活光环【{}】（{}）", def.name, def.desc)
                } else {
                    ok = false;
                    format!("未知光环 {aura_id}")
                }
            }
            GameCommand::UpgradeColdStorage => {
                let next_tier = self.era2.greenhouse.cold_storage_tier + 1;
                let nob_lv = nobility_level_for_rep(self.era2.reputation);
                let tech_cnt = self.era2.progression.unlocked_techs.len();
                let gh_unlocked = self
                    .era2
                    .unlocked_tabs_with_compendium(self.era2_compendium_counts().0)
                    .iter()
                    .any(|t| t == "greenhouse");
                if next_tier == 2 && !gh_unlocked && !self.era2.greenhouse.zones.iter().any(|z| z.unlocked) {
                    ok = false;
                    "升级【恒温冰窖】需先解锁「温室蜂场与内部物流」".to_string()
                } else if next_tier == 3 && (nob_lv < 6 || tech_cnt < 50) {
                    ok = false;
                    format!("升级【真空珍品库】需爵位 ≥ 6 级（当前 {nob_lv}）且时代 2 科技 ≥ 50 项（当前 {tech_cnt}）")
                } else if let Some(t) = cold_storage_tiers().into_iter().find(|t| t.tier == next_tier) {
                    if self.era2.spend_silver(t.silver_cost as f64) {
                        self.era2.greenhouse.cold_storage_tier = t.tier;
                        let msg = format!(
                            "仓储冷链升级为【{}】（生鲜珍品溢价 {:.0}%）",
                            t.name,
                            t.price_mult * 100.0
                        );
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("升级【{}】需要 {} 银币", t.name, t.silver_cost)
                    }
                } else {
                    ok = false;
                    "仓储冷链已达最高阶（真空珍品库）".to_string()
                }
            }
            GameCommand::BuildLogisticsFacility { facility_id } => {
                if self
                    .era2
                    .greenhouse
                    .unlocked_logistics
                    .contains(&facility_id)
                {
                    ok = false;
                    "该内部物流设施已建成".to_string()
                } else if let Some(fac) = default_logistics_facilities()
                    .into_iter()
                    .find(|f| f.id == facility_id)
                {
                    if self.era2.spend_silver(fac.silver_cost as f64) {
                        self.era2.greenhouse.unlocked_logistics.push(fac.id);
                        let msg = format!("建成内部物流【{}】（全庄园产速 +{}%）", fac.name, fac.speed_bonus_pct);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("建造【{}】需要 {} 银币", fac.name, fac.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知物流设施 {facility_id}")
                }
            }
            GameCommand::SellAllGreenhouseGoods => {
                let mult = self.era2.greenhouse.cold_storage_price_multiplier();
                let crops = default_greenhouse_crops();
                let honeys = default_honey_products();
                let frags = default_fragrances();
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;

                for (id, qty) in self.era2.greenhouse.greenhouse_stock.drain() {
                    if qty > 0 {
                        let p = crops
                            .iter()
                            .find(|c| c.id == id)
                            .map(|c| c.base_silver_price)
                            .unwrap_or(100);
                        total_silver += (qty as f64) * (p as f64) * mult;
                        total_qty += qty;
                    }
                }
                for (id, qty) in self.era2.greenhouse.apiary_stock.drain() {
                    if qty > 0 {
                        let p = honeys
                            .iter()
                            .find(|h| h.id == id)
                            .map(|h| h.base_silver_price)
                            .unwrap_or(80);
                        total_silver += (qty as f64) * (p as f64) * mult;
                        total_qty += qty;
                    }
                }
                for (id, qty) in self.era2.greenhouse.fragrance_stock.drain() {
                    if qty > 0 {
                        let p = frags
                            .iter()
                            .find(|f| f.id == id)
                            .map(|f| f.base_silver_price)
                            .unwrap_or(200);
                        total_silver += (qty as f64) * (p as f64) * mult;
                        total_qty += qty;
                    }
                }

                if total_qty == 0 {
                    ok = false;
                    "温室、蜂场与香氛暂无可出售库存".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!(
                        "冷链直售 {total_qty} 件珍品/蜂品/香氛（冷链倍率 {:.0}%），获得 {total_silver:.0} 银币",
                        mult * 100.0
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::DrinkGreenhouseCoffee => {
                let day = ((self.world_time_secs / 86_400.0).floor() as u64) + 1;
                let coffee_qty = self
                    .era2
                    .greenhouse
                    .greenhouse_stock
                    .get("gh_coffee")
                    .copied()
                    .unwrap_or(0);
                if coffee_qty == 0 {
                    ok = false;
                    "阿拉比卡咖啡豆库存不足".to_string()
                } else if self.era2.greenhouse.last_coffee_day >= day {
                    ok = false;
                    "今日已饮用过手冲咖啡（每日限 1 次）".to_string()
                } else {
                    *self
                        .era2
                        .greenhouse
                        .greenhouse_stock
                        .entry("gh_coffee".to_string())
                        .or_insert(0) -= 1;
                    self.era2.greenhouse.last_coffee_day = day;
                    self.focus_energy = 100.0;
                    self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                    let msg = "【打工人续命水】饮用温室手冲咖啡，专注槽瞬间回满 100%！".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::UnlockMasterFlorist => {
                let unlocked_zones = self.era2.greenhouse.zones.iter().filter(|z| z.unlocked).count();
                if self.era2.greenhouse.master_florist_unlocked {
                    ok = false;
                    "大师【温室花匠】已驻扎温室".to_string()
                } else if unlocked_zones < 2 {
                    ok = false;
                    format!("聘请【温室花匠】需解锁温室分区 ≥ 2 个（当前 {unlocked_zones}/2）")
                } else if self.era2.spend_silver(MASTER_FLORIST_UNLOCK_COST as f64) {
                    self.era2.greenhouse.master_florist_unlocked = true;
                    self.era2.greenhouse.master_florist_enabled = true;
                    let msg = "已聘请大师帮工【温室花匠】（0 雇工占用，托管 3 大温控区与香氛坊）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【温室花匠】需要 {} 银币", MASTER_FLORIST_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterFlorist => {
                if !self.era2.greenhouse.master_florist_unlocked {
                    ok = false;
                    "尚未聘请【温室花匠】".to_string()
                } else {
                    self.era2.greenhouse.master_florist_enabled =
                        !self.era2.greenhouse.master_florist_enabled;
                    format!(
                        "【温室花匠】托管：{}",
                        if self.era2.greenhouse.master_florist_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::CompleteEra2Order { order_id } => {
                if let Some(pos) = self
                    .era2
                    .commerce
                    .active_orders
                    .iter()
                    .position(|o| o.order_id == order_id)
                {
                    let ord = self.era2.commerce.active_orders[pos].clone();
                    if self.era2.trusteeship.raw_craft_supply_pool >= ord.req_qty as f64
                        || self.era2.goods.values().sum::<u64>() >= ord.req_qty
                    {
                        if self.era2.trusteeship.raw_craft_supply_pool >= ord.req_qty as f64 {
                            self.era2.trusteeship.raw_craft_supply_pool -= ord.req_qty as f64;
                        } else {
                            let mut rem = ord.req_qty;
                            for qty in self.era2.goods.values_mut() {
                                let take = (*qty).min(rem);
                                *qty -= take;
                                rem -= take;
                                if rem == 0 {
                                    break;
                                }
                            }
                        }
                        self.era2.commerce.active_orders.remove(pos);
                        let fame_mult = if self.era2.commerce.fame_buff_secs > 0.0 {
                            2.0
                        } else {
                            1.0
                        };
                        let trial_02_mult = if self
                            .era2
                            .progression
                            .completed_trials
                            .iter()
                            .any(|t| t == "trial_noble")
                        {
                            1.20
                        } else {
                            1.0
                        };
                        let silver = (ord.silver_reward as f64) * fame_mult * trial_02_mult;
                        self.era2.add_silver(silver);
                        self.era2.reputation += ord.rep_reward;
                        self.era2.commerce.total_orders_completed += 1;
                        let msg = format!(
                            "交付【{}】→ +{silver:.0} 银币，口碑 +{}",
                            ord.title, ord.rep_reward
                        );
                        self.push_event(msg.clone(), Some("fx_sell"));
                        msg
                    } else {
                        ok = false;
                        format!("交付【{}】需原料或牧场物产共 {} 份", ord.title, ord.req_qty)
                    }
                } else {
                    ok = false;
                    "订单不存在或已过期".to_string()
                }
            }
            GameCommand::CompleteNobleOrder { order_id } => {
                if let Some(pos) = self
                    .era2
                    .commerce
                    .active_noble_orders
                    .iter()
                    .position(|o| o.order_id == order_id)
                {
                    let ord = self.era2.commerce.active_noble_orders.remove(pos);
                    let aff = self
                        .era2
                        .commerce
                        .vip_affinity
                        .entry(ord.vip_id.clone())
                        .or_insert(0);
                    *aff = (*aff + 1).min(10);
                    let aff_lv = *aff;
                    let vip_mult = if aff_lv >= 10 { 1.5 } else { 1.0 + (aff_lv as f64) * 0.03 };
                    let fame_mult = if self.era2.commerce.fame_buff_secs > 0.0 {
                        2.0
                    } else {
                        1.0
                    };
                    let trial_02_mult = if self
                        .era2
                        .progression
                        .completed_trials
                        .iter()
                        .any(|t| t == "trial_noble")
                    {
                        1.20
                    } else {
                        1.0
                    };
                    let style_05_mult = if self.era2.manor.has_style_set("style_05") {
                        1.12
                    } else {
                        1.0
                    };
                    let silver = (ord.silver_reward as f64)
                        * vip_mult
                        * fame_mult
                        * trial_02_mult
                        * style_05_mult;
                    self.era2.add_silver(silver);
                    self.era2.reputation += ord.rep_reward;
                    self.era2.commerce.total_noble_orders_completed += 1;
                    let msg = format!(
                        "交付贵族大单【{}】→ +{silver:.0} 银币，口碑 +{}，VIP 好感 Lv.{}",
                        ord.title, ord.rep_reward, aff_lv
                    );
                    self.push_event(msg.clone(), Some("fx_era2"));
                    msg
                } else {
                    ok = false;
                    "贵族大单不存在".to_string()
                }
            }
            GameCommand::StartTastingSalon => {
                if self.era2.commerce.salons_completed == 0
                    && (self.era2.commerce.total_orders_completed < 6 || self.era2.reputation < 40)
                {
                    ok = false;
                    format!(
                        "开启品鉴沙龙需完成日常订单 ≥ 6 单（当前 {}/6）且口碑 ≥ 40（当前 {}）",
                        self.era2.commerce.total_orders_completed, self.era2.reputation
                    )
                } else {
                    match run_tasting_salon(
                        &mut self.era2.commerce,
                        &mut self.era2.reputation,
                        &mut self.rng,
                    ) {
                        Ok((sv, msg)) => {
                            self.era2.add_silver(sv);
                            self.push_event(msg.clone(), Some("fx_era2"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartPrivateAuction => {
                if self.era2.commerce.auctions_completed == 0
                    && self.era2.commerce.total_noble_orders_completed < 1
                {
                    ok = false;
                    "开启私密拍卖需先交付至少 1 套贵族定制大单".to_string()
                } else {
                    let style_05_mult = if self.era2.manor.has_style_set("style_05") {
                        1.12
                    } else {
                        1.0
                    };
                    match run_private_auction_with_mult(
                        &mut self.era2.commerce,
                        &mut self.era2.reputation,
                        &mut self.rng,
                        style_05_mult,
                    ) {
                        Ok((sv, msg)) => {
                            self.era2.add_silver(sv);
                            self.push_event(msg.clone(), Some("fx_era2"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockMasterAccountant => {
                if self.era2.commerce.master_accountant_unlocked {
                    ok = false;
                    "大师【账房先生】已驻扎账房".to_string()
                } else if self.era2.commerce.total_noble_orders_completed < 5 {
                    ok = false;
                    format!(
                        "聘请【账房先生】需交付贵族大单 ≥ 5 套（当前 {}/5）",
                        self.era2.commerce.total_noble_orders_completed
                    )
                } else if self.era2.spend_silver(MASTER_ACCOUNTANT_UNLOCK_COST as f64) {
                    self.era2.commerce.master_accountant_unlocked = true;
                    self.era2.commerce.master_accountant_enabled = true;
                    let msg = "已聘请大师帮工【账房先生】（0 雇工占用，自动核算并交付日常订单）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【账房先生】需要 {} 银币", MASTER_ACCOUNTANT_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterAccountant => {
                if !self.era2.commerce.master_accountant_unlocked {
                    ok = false;
                    "尚未聘请【账房先生】".to_string()
                } else {
                    self.era2.commerce.master_accountant_enabled =
                        !self.era2.commerce.master_accountant_enabled;
                    format!(
                        "【账房先生】托管：{}",
                        if self.era2.commerce.master_accountant_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::UnlockManorRoom { room_id } => {
                if self.era2.manor.unlocked_rooms.contains(&room_id) {
                    ok = false;
                    "该房间已解锁".to_string()
                } else if let Some(room) = default_rooms().into_iter().find(|r| r.id == room_id) {
                    if self.era2.spend_silver(room.silver_cost as f64) {
                        self.era2.manor.unlocked_rooms.push(room.id);
                        let msg = format!("已解锁宅院房间【{}】", room.name);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("解锁【{}】需要 {} 银币", room.name, room.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知房间 {room_id}")
                }
            }
            GameCommand::BuyFurniture { furniture_id } => {
                if self.era2.manor.owned_furniture.contains(&furniture_id) {
                    ok = false;
                    "该家具已拥有".to_string()
                } else if let Some(f) = default_furniture().into_iter().find(|f| f.id == furniture_id)
                {
                    if !self.era2.manor.unlocked_rooms.contains(&f.room_id) {
                        ok = false;
                        "需先解锁该家具所属房间".to_string()
                    } else if self.era2.spend_silver(f.silver_cost as f64) {
                        self.era2.manor.owned_furniture.push(f.id);
                        let msg = format!("购置【{}】（居家舒适度 +{}）", f.name, f.comfort_points);
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    } else {
                        ok = false;
                        format!("购置【{}】需要 {} 银币", f.name, f.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知家具 {furniture_id}")
                }
            }
            GameCommand::PromoteMaster { master_id } => {
                let rank = self.era2.manor.master_rank(&master_id);
                if let Some(cost) = master_promote_cost(rank) {
                    if self.era2.spend_silver(cost as f64) {
                        let next_rank = rank + 1;
                        self.era2.manor.master_ranks.insert(master_id.clone(), next_rank);
                        let msg = format!(
                            "大师【{master_id}】晋升为「{}」！",
                            master_rank_label(next_rank)
                        );
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("晋升需要 {cost} 银币")
                    }
                } else {
                    ok = false;
                    "该大师已达最高阶「大师总管」".to_string()
                }
            }
            GameCommand::ToggleMasterRule { rule_id } => {
                if let Some(pos) = self
                    .era2
                    .manor
                    .enabled_rules
                    .iter()
                    .position(|r| r == &rule_id)
                {
                    self.era2.manor.enabled_rules.remove(pos);
                    format!("已停用自动化规则 {rule_id}")
                } else {
                    self.era2.manor.enabled_rules.push(rule_id.clone());
                    format!("已启用自动化规则 {rule_id}")
                }
            }
            GameCommand::UnlockEra2Tech { tech_id } => {
                let all_techs = default_era2_techs();
                if self.era2.progression.unlocked_techs.contains(&tech_id) {
                    ok = false;
                    "该工艺科技已研发".to_string()
                } else if let Some(idx) = all_techs.iter().position(|t| t.id == tech_id) {
                    let t = &all_techs[idx];
                    if let Some(prev) = all_techs[..idx].iter().rfind(|p| p.branch == t.branch) {
                        if !self.era2.progression.unlocked_techs.contains(&prev.id) {
                            ok = false;
                            return CommandResult {
                                ok,
                                message: format!("需先研发前置科技「{}」", prev.name),
                                hud: self.hud_summary(),
                            };
                        }
                    }
                    if self.era2.spend_silver(t.silver_cost as f64) {
                        self.era2.progression.unlocked_techs.push(t.id.clone());
                        self.era2.reputation += 15;
                        let msg = format!("研发工艺科技【{}】（全庄园效率 +{}%）", t.name, t.speed_bonus_pct);
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    } else {
                        ok = false;
                        format!("研发【{}】需要 {} 银币", t.name, t.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知工艺科技 {tech_id}")
                }
            }
            GameCommand::ClaimEra2Milestone { milestone_id } => {
                if self
                    .era2
                    .progression
                    .claimed_milestones
                    .contains(&milestone_id)
                {
                    ok = false;
                    "该时代 2 里程碑已领取".to_string()
                } else if let Some(m) = default_era2_milestones()
                    .into_iter()
                    .find(|m| m.id == milestone_id)
                {
                    let prog = self.era2_milestone_progress(&m.metric);
                    if prog >= m.target {
                        self.era2.progression.claimed_milestones.push(m.id);
                        self.era2.add_silver(m.reward_silver as f64);
                        self.era2.reputation += m.reward_rep;
                        format!(
                            "达成【{}】→ +{} 银币，口碑 +{}",
                            m.title, m.reward_silver, m.reward_rep
                        )
                    } else {
                        ok = false;
                        format!("尚未达成【{}】({prog}/{})", m.title, m.target)
                    }
                } else {
                    ok = false;
                    format!("未知里程碑 {milestone_id}")
                }
            }
            GameCommand::ClaimAllEra2Milestones => {
                let mut cnt = 0_u32;
                let mut total_sv = 0_u64;
                let mut total_rep = 0_u64;
                let all = default_era2_milestones();
                for m in all {
                    if !self.era2.progression.claimed_milestones.contains(&m.id)
                        && self.era2_milestone_progress(&m.metric) >= m.target
                    {
                        self.era2.progression.claimed_milestones.push(m.id);
                        total_sv += m.reward_silver;
                        total_rep += m.reward_rep;
                        cnt += 1;
                    }
                }
                if cnt == 0 {
                    ok = false;
                    "暂无可领取的时代 2 里程碑".to_string()
                } else {
                    self.era2.add_silver(total_sv as f64);
                    self.era2.reputation += total_rep;
                    let msg = format!("一键领取 {cnt} 项里程碑 → +{total_sv} 银币，口碑 +{total_rep}");
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                }
            }
            GameCommand::UseEra2Clue { clue_id } => {
                let cnt = self
                    .era2
                    .progression
                    .clue_counts
                    .get(&clue_id)
                    .copied()
                    .unwrap_or(0);
                if cnt == 0 {
                    ok = false;
                    "该线索道具数量不足".to_string()
                } else {
                    *self
                        .era2
                        .progression
                        .clue_counts
                        .entry(clue_id.clone())
                        .or_insert(0) -= 1;
                    let (disc, total) = self.era2_compendium_counts();
                    let hinted = self.era2.progression.hinted_entries.len();
                    if disc + hinted < total {
                        let key = format!("e2_hint_{}", hinted + 1);
                        self.era2.progression.hinted_entries.push(key.clone());
                        format!("线索揭示未知图鉴条目【{key}】（提示态）！")
                    } else {
                        self.era2.add_silver(250.0);
                        self.era2.reputation += 15;
                        "时代 2 图鉴已全揭示，线索转化为 +250 银币与 +15 口碑".to_string()
                    }
                }
            }
            GameCommand::CompleteEra2Trial { trial_id } => {
                if self.era2.progression.completed_trials.contains(&trial_id) {
                    ok = false;
                    "该时代试炼已通关".to_string()
                } else if let Some(tr) = self.era2_trials().into_iter().find(|t| t.id == trial_id)
                {
                    if tr.can_complete {
                        self.era2.progression.completed_trials.push(tr.id);
                        self.era2.reputation += 500;
                        let msg = format!("通关时代试炼【{}】！（{}）", tr.name, tr.reward_desc);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("尚未满足试炼条件：{}", tr.desc)
                    }
                } else {
                    ok = false;
                    format!("未知试炼 {trial_id}")
                }
            }
            GameCommand::CompleteManorExpo => {
                let panel = self.era2_compendium_panel();
                if panel.expo_completed {
                    ok = false;
                    "【金秋庄园博览会】已圆满收官".to_string()
                } else if !panel.can_complete_expo {
                    ok = false;
                    "尚未满足【金秋庄园博览会】全部考核条件或银币不足".to_string()
                } else if self.era2.spend_silver(EXPO_SILVER_COST as f64) {
                    self.era2.progression.expo_completed = true;
                    self.era2.progression.era3_ready = true;
                    let msg = "🎉 通关时代 2 终局大考【金秋庄园博览会】！获颁「大领主」头衔与【百年橡木酒桶】，时代 3【繁荣村庄】已就绪！".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 2,
                            tag: "endgame".to_string(),
                            text: "时代 2·自给家园：通关【金秋庄园博览会】，获颁大领主头衔与百年橡木酒桶。".to_string(),
                        },
                    );
                    msg
                } else {
                    ok = false;
                    format!("博览会筹备需 {} 银币", EXPO_SILVER_COST)
                }
            }
            GameCommand::SetEra2WarehouseAutoLock { enabled } => {
                self.era2.warehouse_auto_lock = enabled;
                if enabled {
                    "已开启：自动锁留订单与队列所需原料".to_string()
                } else {
                    "已关闭：允许出售全部非滞销库存".to_string()
                }
            }
            GameCommand::SellAllEra2Overflow => {
                let panel = self.era2_warehouse_panel();
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;
                let cold_mult = self.era2.greenhouse.cold_storage_price_multiplier();
                let has_aura_09 = self.era2.greenhouse.has_aura("aura_09");
                for item in &panel.items {
                    if item.quantity == 0
                        || item.locked_for_orders
                        || item.saturation_pct <= 50
                        || item.sell_kind == "craft_engraved"
                        || item.sell_kind == "readonly_pool"
                    {
                        continue;
                    }
                    match item.sell_kind.as_str() {
                        "era2_good" => {
                            if let Some(q) = self.era2.goods.get_mut(&item.item_id) {
                                let qty = *q;
                                if qty > 0 {
                                    let is_dairy = item.item_id.starts_with("ws_dairy_")
                                        || matches!(
                                            item.item_id.as_str(),
                                            "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                                        );
                                    let aura_09_mult =
                                        if is_dairy && has_aura_09 { 1.25 } else { 1.0 };
                                    let cold_factor = if item.cold_chain_applied {
                                        cold_mult
                                    } else {
                                        1.0
                                    };
                                    let sat = item.saturation_pct as f64 / 100.0;
                                    total_silver += (qty as f64)
                                        * (item.unit_silver_price as f64)
                                        * sat
                                        * aura_09_mult
                                        * cold_factor;
                                    total_qty += qty;
                                    *q = 0;
                                    let cur_sold = self
                                        .era2
                                        .market_sales_count
                                        .entry(item.item_id.clone())
                                        .or_insert(0);
                                    *cur_sold =
                                        cur_sold.saturating_add(qty.min(u32::MAX as u64) as u32);
                                }
                            }
                        }
                        "craft_normal" => {
                            if let Some(q) = self.era2.crafts.craft_stock.get_mut(&item.item_id) {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64);
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        "greenhouse_crop" => {
                            if let Some(q) =
                                self.era2.greenhouse.greenhouse_stock.get_mut(&item.item_id)
                            {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64) * cold_mult;
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        "greenhouse_apiary" => {
                            if let Some(q) =
                                self.era2.greenhouse.apiary_stock.get_mut(&item.item_id)
                            {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64) * cold_mult;
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        "greenhouse_fragrance" => {
                            if let Some(q) =
                                self.era2.greenhouse.fragrance_stock.get_mut(&item.item_id)
                            {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64) * cold_mult;
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if total_qty == 0 {
                    ok = false;
                    "暂无可出售的非滞销溢出品（已自动跳过滞销品与锁留原料）".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!(
                        "庄园总仓一键售出 {total_qty} 件溢出品，结算 +{total_silver:.0} 银币"
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::EnterEra3 => {
                if self.era3.unlocked {
                    ok = false;
                    "已进入时代 3：繁荣村庄".to_string()
                } else if !self.era2.progression.expo_completed {
                    ok = false;
                    "需先通关时代 2【金秋庄园博览会】才可迈入时代 3".to_string()
                } else {
                    let silver = self.era2.silver_coins.to_f64_clamped();
                    let converted = (silver / 1000.0)
                        .min(ERA3_STARTING_TOWN_COINS_CAP)
                        .max(50.0);
                    self.era3.unlocked = true;
                    // 启动通宝绝不计入 era3_total_town_coins_earned 解锁门槛
                    self.era3.add_starting_town_coins(converted);
                    self.era3.workforce.total_capacity = 30;
                    self.era3.workforce.enforce_invariant();
                    self.era3.wilderness.ensure_starter_maps();
                    self.era3.metallurgy.ensure_default_workshops();
                    let msg = format!(
                        "正式迈入时代 3【繁荣村庄】！兑换启动村镇通宝 {:.0}，初始 30 名定居村民就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 3,
                            tag: "era_start".to_string(),
                            text: "时代 3·繁荣村庄：30 名定居村民集结完毕，水力电网与内河航运启航。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        3,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra3Workforce { node_id, delta } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.allocate_profession(&node_id, delta) {
                        Ok(cnt) => format!("时代 3 职业「{node_id}」当前分配 {cnt} 名村民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra3Workforce { node_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.fill_profession(&node_id) {
                        Ok(cnt) => format!("时代 3 职业「{node_id}」已满编至 {cnt} 名村民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra3IdleWorkforce => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let cleared = self.era3.reclaim_idle_villagers();
                    format!("已回收时代 3 全村 {cleared} 名村民至空闲池")
                }
            }
            GameCommand::ApplyEra3WorkforcePreset { preset_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.apply_profession_preset(&preset_id) {
                        Ok(name) => format!("已切换时代 3 职业配比预设「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra3Housing => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_housing() {
                        Ok((name, cap)) => {
                            let msg = format!("民居升级至「{name}」，村民上限提升至 {cap} 人");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StationEra3Elder { elder_id, stationed } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.station_elder(&elder_id, stationed) {
                        Ok(name) => {
                            if stationed {
                                format!("乡贤「{name}」已就地驻扎（0 普通村民占用）")
                            } else {
                                format!("乡贤「{name}」已暂时离岗")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::PromoteEra3Elder { elder_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.promote_elder(&elder_id) {
                        Ok((name, rank)) => format!("乡贤「{name}」晋升至 {rank} 阶！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusOverdrive => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.activate_overdrive() {
                        Ok(()) => "集体干劲注入：开启 15 分钟【全村大干快上】！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusScienceBurst => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.trigger_science_burst() {
                        Ok(burst) => format!("格物灵感暴击：立即结算 +{burst:.0} 科研点数！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusRelicAccelerate => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.accelerate_relic_repair() {
                        Ok(()) => "集体干劲注入考古修复室，已储备 1 次圣物加速修复！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusMilitiaInspire => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.activate_militia_inspire() {
                        Ok(()) => "战前鼓舞激活：全军民兵 20 分钟攻防 +40%！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusGoldForge => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.charge_gold_forge() {
                        Ok(()) => "百炼暴击就绪：下次铁匠铺锻造必定产出金色词条装备！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::OpenEra3Map { map_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.open_map(&map_id) {
                        Ok(cost) => {
                            let msg = format!("已开启野外地图「{map_id}」（-{cost:.0} 通宝）");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra3AllOutputs => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let total = self.era3.collect_all_outputs();
                    if total == 0 {
                        ok = false;
                        "暂无可收取的矿木、作坊或渔获产出".to_string()
                    } else {
                        let msg = format!("一键收矿/作坊/渔获共 {total} 件入村落大仓");
                        self.push_event(msg.clone(), Some("fx_harvest"));
                        msg
                    }
                }
            }
            GameCommand::SetEra3WorkshopRecipe {
                workshop_id,
                queue_idx,
                recipe_id,
            } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.metallurgy.set_recipe(&workshop_id, queue_idx, &recipe_id) {
                        Ok(()) => format!("重作坊「{workshop_id}」队列 #{} 已排产「{recipe_id}」", queue_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra3WorkshopQueues { workshop_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_workshop_queues(&workshop_id) {
                        Ok(q) => format!("重作坊「{workshop_id}」已扩建至 {q} 条并行队列"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra3WorkshopLoop {
                workshop_id,
                queue_idx,
            } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.metallurgy.toggle_loop(&workshop_id, queue_idx) {
                        Ok(looping) => format!(
                            "重作坊「{workshop_id}」队列 #{} 自动循环：{}",
                            queue_idx + 1,
                            if looping { "开启" } else { "关闭" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra3Ship { ship_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.build_ship(&ship_id) {
                        Ok(cost) => {
                            let msg = format!("内河船只「{ship_id}」下水（-{cost:.0} 通宝）");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra3Route { route_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.toggle_route(&route_id) {
                        Ok(active) => format!(
                            "内河航线「{route_id}」{}",
                            if active { "已开通（跨图损耗 -70%）" } else { "已停航" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra3WarehouseAutoLock { enabled } => {
                self.era3.market.warehouse_auto_lock = enabled;
                if enabled {
                    "村落大仓已开启「自动锁留原料」".to_string()
                } else {
                    "村落大仓已关闭自动锁留".to_string()
                }
            }
            GameCommand::SellAllEra3Overflow => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let (qty, coins) = self.era3.sell_all_overflow();
                    if qty == 0 {
                        ok = false;
                        "暂无可出售的非滞销溢出品（已跳过滞销与锁留原料）".to_string()
                    } else {
                        let msg = format!("村落大仓一键售出 {qty} 件溢出品，结算 +{coins:.0} 通宝");
                        self.push_event(msg.clone(), Some("fx_sell"));
                        msg
                    }
                }
            }
            GameCommand::OpenEra3MysteryBox { box_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.open_mystery_box(&box_id) {
                        Ok((item_id, qty)) => {
                            let msg = format!("开启奇货盲盒「{box_id}」，获得 {item_id} ×{qty} 与游商线索");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra3AutoBuyThreshold { pct } => {
                self.era3.market.auto_buy_threshold_pct = pct.clamp(30, 100);
                format!(
                    "乡村大集市自动抄底阈值已设为 {}%",
                    self.era3.market.auto_buy_threshold_pct
                )
            }
            GameCommand::BuildEra3Hydro { facility_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.build_hydro_facility(&facility_id) {
                        Ok(cost) => {
                            let msg = format!("水力设施「{facility_id}」落成并网（-{cost:.0} 通宝）");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra3HydroPriority {
                facility_id,
                priority,
            } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.set_hydro_priority(&facility_id, priority) {
                        Ok(()) => format!(
                            "水力设施「{facility_id}」供电优先级已设为 {} 级",
                            priority.clamp(1, 5)
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra3TavernEvent { event_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let available_vintages: u64 = self
                        .era2
                        .goods
                        .iter()
                        .filter(|(k, _)| k.starts_with("cellar_") || k.starts_with("wine_"))
                        .map(|(_, v)| *v)
                        .sum();
                    match self
                        .era3
                        .civic
                        .validate_tavern_event(&event_id, available_vintages)
                    {
                        Ok((name, coin_cost, vintage_cost, dur, bonus)) => {
                            if !self.era3.spend_town_coins(coin_cost) {
                                ok = false;
                                format!("村镇通宝不足，举办「{name}」需要 {coin_cost:.0} 通宝")
                            } else {
                                // Deduct Era 2 vintages
                                let mut rem = vintage_cost;
                                let mut keys: Vec<String> = self
                                    .era2
                                    .goods
                                    .keys()
                                    .filter(|k| k.starts_with("cellar_") || k.starts_with("wine_"))
                                    .cloned()
                                    .collect();
                                keys.sort();
                                for k in keys {
                                    if rem == 0 {
                                        break;
                                    }
                                    if let Some(q) = self.era2.goods.get_mut(&k) {
                                        let take = (*q).min(rem);
                                        *q -= take;
                                        rem -= take;
                                    }
                                }
                                let trait_id = self.era3.civic.activate_tavern_event(
                                    &event_id,
                                    name.clone(),
                                    vintage_cost,
                                    dur,
                                    bonus,
                                );
                                self.era3.add_villager_trait(&trait_id, 1);
                                if let Some(idx) = crate::era3::catalog::market_tavern_clinic_catalog()
                                    .tavern_events
                                    .iter()
                                    .position(|e| e.id == event_id)
                                {
                                    self.era3
                                        .progression
                                        .discover_by_category_index("market_tonic", idx);
                                }
                                let msg = format!(
                                    "乡村酒馆举办「{name}」（消耗时代 2 陈酿 {vintage_cost} 瓶），全村士气大涨并吸引高词条流浪者！"
                                );
                                self.push_event(msg.clone(), Some("fx_unlock"));
                                msg
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SelectEra3Tonic { tonic_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.civic.select_tonic(&tonic_id) {
                        Ok(name) => format!("草药医馆已切换熬制「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra3Academy => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_academy() {
                        Ok((lvl, name)) => {
                            let msg = format!("村塾学堂升阶至 {lvl} 阶「{name}」");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SelectEra3ResearchTopic { topic_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.research.select_topic(&topic_id) {
                        Ok(name) => format!("村塾学堂已立项格物课题「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra3RelicRepair { relic_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.start_relic_repair(&relic_id) {
                        Ok(name) => format!("文物修复室已开始拼合远古圣物「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra3AutoBattle { enabled } => {
                self.era3.militia.auto_battle_enabled = enabled;
                if enabled {
                    "民兵野外清剿自动推进已开启".to_string()
                } else {
                    "民兵野外清剿已暂休".to_string()
                }
            }
            GameCommand::SetEra3CombatStage { stage } => {
                let cap = (self.era3.militia.max_stage_cleared + 1).min(40);
                self.era3.militia.current_stage = stage.clamp(1, cap);
                format!("民兵清剿目标关卡已设为第 {} 关", self.era3.militia.current_stage)
            }
            GameCommand::ClaimEra3BattleLoot => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let (coins, frags) = self.era3.claim_battle_loot();
                    if coins <= 0.0 && frags == 0 {
                        ok = false;
                        "暂无可领取的清剿战利品".to_string()
                    } else {
                        let msg = format!("领取民兵清剿战利品：+{coins:.0} 通宝、+{frags} 文明残片");
                        self.push_event(msg.clone(), Some("fx_harvest"));
                        msg
                    }
                }
            }
            GameCommand::UpgradeEra3Defense => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_defense() {
                        Ok((lvl, name)) => {
                            let msg = format!("村落城防升级至 {lvl} 阶「{name}」");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra3PolicySlot { slot, policy_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.militia.set_policy_slot(slot, policy_id) {
                        Ok(()) => {
                            self.era3.sync_m2_metrics();
                            format!("村规法典槽位 #{} 已更新", slot + 1)
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SaveEra3PolicyPreset { name } => {
                self.era3.militia.save_policy_preset(name.clone());
                format!("已保存村规法典预设「{name}」")
            }
            GameCommand::ApplyEra3PolicyPreset { name } => {
                match self.era3.militia.apply_policy_preset(&name) {
                    Ok(()) => {
                        self.era3.sync_m2_metrics();
                        format!("已切换村规法典预设「{name}」")
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::StartEra3Festival { festival_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.start_festival(&festival_id) {
                        Ok(name) => {
                            let msg = format!("全村盛大举办「{name}」，所有产线进入超级狂欢增益！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra3GovernanceMaster { enabled } => {
                self.era3.governance.master_enabled = enabled;
                if enabled {
                    "村长政务台自动化 3.0 总开关已开启".to_string()
                } else {
                    "村长政务台自动化 3.0 总开关已暂停".to_string()
                }
            }
            GameCommand::ToggleEra3GovernanceRule { rule_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.governance.toggle_rule(&rule_id) {
                        Ok(enabled) => format!(
                            "政务台规则「{rule_id}」已{}",
                            if enabled { "启用" } else { "停用" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra3Tech { tech_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.unlock_tech(&tech_id) {
                        Ok(name) => {
                            let msg = format!("研发村落科技「{name}」成功！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra3Milestone { milestone_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.claim_milestone(&milestone_id) {
                        Ok(reward) => format!("领取里程碑「{milestone_id}」奖励：+{reward:.0} 通宝"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimAllEra3Milestones => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let (cnt, reward) = self.era3.claim_all_milestones();
                    if cnt == 0 {
                        ok = false;
                        "暂无可领取的时代 3 里程碑".to_string()
                    } else {
                        format!("一键领取 {cnt} 项里程碑奖励：+{reward:.0} 通宝")
                    }
                }
            }
            GameCommand::UseEra3Clue { clue_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.use_clue(&clue_id) {
                        Ok(Some(entry_id)) => {
                            format!("使用线索道具「{clue_id}」，优先揭示图鉴条目「{entry_id}」！")
                        }
                        Ok(None) => {
                            format!("使用线索道具「{clue_id}」：图鉴已全部揭示，溢出转化为 +2500 通宝与 +150 科研点！")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra3Trial { trial_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.complete_trial(&trial_id) {
                        Ok((name, title)) => {
                            let msg = format!("通关时代 3 试炼【{name}】，永久解锁「{title}」！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra3TownCharter => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.complete_town_charter() {
                        Ok(_) => {
                            let msg = "石砌市政厅落成！获颁【建镇特许】与传家圣物【村落浑天仪】，时代 4 大门正式点亮！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 3,
                                    tag: "endgame".to_string(),
                                    text: "时代 3·繁荣村庄：石砌市政厅落成，获颁【建镇特许】与【村落浑天仪】。".to_string(),
                                },
                            );
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DismissOfflineDigest => {
                if let Some(rep) = &mut self.last_offline_report {
                    rep.show_digest = false;
                }
                "已收下离线收成日报".to_string()
            }
            GameCommand::SealHeirloom { slot_id, custom_name } => {
                match self.seal_heirloom(&slot_id, &custom_name) {
                    Ok(msg) => msg,
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::RenameCompanionLineage { companion_id, family_name } => {
                let trimmed = family_name.trim();
                if trimmed.is_empty() || trimmed.chars().count() > 16 {
                    ok = false;
                    "世家姓氏需为 1–16 个字符".to_string()
                } else if let Some(l) = self.companion_lineages.iter_mut().find(|l| l.companion_id == companion_id) {
                    let old_name = l.family_name.clone();
                    l.family_name = trimmed.to_string();
                    let msg = format!("伴侣世家「{old_name}」已更名为「{trimmed}」");
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: if self.era3.unlocked { 3 } else if self.era2.unlocked { 2 } else { 1 },
                            tag: "lineage".to_string(),
                            text: format!("伴侣世家铭牌更新：{old_name} → {trimmed}。"),
                        },
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("未找到伴侣世家：{companion_id}")
                }
            }
            GameCommand::EnterEra4 => {
                if self.era4.unlocked {
                    ok = false;
                    "已进入时代 4：商业城镇".to_string()
                } else if !self.era3.unlock_metrics.town_charter_completed {
                    ok = false;
                    "需先完成时代 3【石砌市政厅与建镇特许】才可迈入时代 4".to_string()
                } else {
                    let town_coins = self.era3.town_coins.to_f64_clamped();
                    let converted = (town_coins / 1000.0)
                        .min(ERA4_STARTING_GUILD_GOLD_CAP)
                        .max(200.0);
                    self.era4.unlocked = true;
                    // 启动商埠金币绝不计入 era4_total_guild_gold_earned 解锁门槛
                    self.era4.add_starting_guild_gold(converted);
                    self.era4.trade.ensure_starter_cities();
                    self.era4.guilds.ensure_initialized();
                    self.era4.military_council.ensure_initialized();
                    self.era4.sync_grid_metrics();
                    self.era4.sync_m2_metrics();
                    self.era4.sync_m4_metrics();
                    self.era4.sync_m5_metrics();
                    let msg = format!(
                        "正式迈入时代 4【商业城镇】！按 1000:1 兑换启动商埠金币 {:.0}，初始 500 名城镇市民与 8×8 城区网格就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 4,
                            tag: "era_start".to_string(),
                            text: "时代 4·商业城镇：8×8 城区网格启用，500 名市民集结，蒸汽与商埠时代揭幕。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        4,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra4Workforce { node_id, delta } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.allocate_citizen(&node_id, delta) {
                        Ok(cnt) => format!("时代 4 工种「{node_id}」当前分配 {cnt} 名市民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra4Workforce { node_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.fill_citizen(&node_id) {
                        Ok(cnt) => format!("时代 4 工种「{node_id}」已满编至 {cnt} 名市民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra4IdleWorkforce => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let cleared = self.era4.reclaim_idle_citizens();
                    format!("已回收时代 4 全部 {cleared} 名市民至空闲人力池")
                }
            }
            GameCommand::ApplyEra4WorkforcePreset { preset_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.apply_citizen_preset(&preset_id) {
                        Ok(name) => format!("已切换时代 4 市民排班预设：{name}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::PlaceEra4Building { x, y, building_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.place_building(x, y, &building_id) {
                        Ok(name) => format!("已在城区 ({x}, {y}) 建成「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra4Building { x, y } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.upgrade_building(x, y) {
                        Ok((name, lv)) => format!("城区 ({x}, {y})「{name}」已升至 Lv.{lv}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DemolishEra4Building { x, y } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.demolish_building(x, y) {
                        Ok((name, refund)) => format!("已拆除城区 ({x}, {y})「{name}」，返还金币 {refund:.0}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ExpandEra4Grid => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.expand_grid() {
                        Ok(sz) => {
                            let msg = format!("城区网格成功扩建至 {sz}×{sz}！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SaveEra4GridPreset { slot, name } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.save_grid_preset(slot, name) {
                        Ok(saved) => format!("已保存城区布局预设「{saved}」至槽位 {}", slot + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ApplyEra4GridPreset { slot } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.apply_grid_preset(slot) {
                        Ok((name, cnt)) => format!("已应用城区布局预设「{name}」，恢复 {cnt} 座建筑"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra4SteamFactory { factory_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.build_steam_factory(&factory_id) {
                        Ok(name) => format!("已建成蒸汽工厂「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra4SteamFactoryQueues { factory_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.upgrade_steam_factory_queues(&factory_id) {
                        Ok((name, q)) => format!("蒸汽工厂「{name}」已扩建至 {q} 条并行队列"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra4SteamSafety { kind } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.build_steam_safety(&kind) {
                        Ok(name) => format!("已建成锅炉安全设施【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4BoilerTier { tier_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_boiler_tier(&tier_id) {
                        Ok(name) => format!("锅炉压力已切换至「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra4SteamOutputs => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let qty = self.era4.collect_steam_outputs();
                    format!("已收取蒸汽工厂成品 {qty} 件至商埠总仓")
                }
            }
            GameCommand::UnlockEra4CityState { city_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_city_state(&city_id) {
                        Ok(name) => format!("已开通城邦「{name}」商路"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuyEra4Caravan { caravan_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.buy_caravan(&caravan_id) {
                        Ok(name) => format!("已购置商队「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AssignEra4CaravanRoute {
                caravan_id,
                origin_city_id,
                target_city_id,
                insured,
            } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.assign_caravan_route(
                        &caravan_id,
                        &origin_city_id,
                        &target_city_id,
                        insured,
                    ) {
                        Ok(name) => format!("商队「{name}」已发车执行套利航线"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra4CityTech { tech_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_city_tech(&tech_id) {
                        Ok(name) => format!("已解锁城邦独门科技「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4WarehouseAutoLock { enabled } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.set_warehouse_auto_lock(enabled);
                    if enabled {
                        "已开启商埠总仓订单原料自动锁留".to_string()
                    } else {
                        "已关闭商埠总仓订单原料自动锁留".to_string()
                    }
                }
            }
            GameCommand::SellAllEra4Overflow => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let (qty, gold) = self.era4.sell_all_warehouse_overflow();
                    let msg = format!("商埠总仓一键售出 {qty} 件非滞销溢出品，结算 +{gold:.0} 金币");
                    if qty > 0 {
                        self.push_event(msg.clone(), Some("fx_sell"));
                    }
                    msg
                }
            }
            GameCommand::CollectEra4CaravanProfits => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let gold = self.era4.collect_caravan_profits();
                    format!("已结算城邦商队套利利润 +{gold:.0} 金币")
                }
            }
            GameCommand::Era4BankDepositDemand { amount } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_deposit_demand(amount) {
                        Ok(()) => format!("已存入商会银行活期金库 {amount:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankWithdrawDemand { amount } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_withdraw_demand(amount) {
                        Ok((p, i)) => format!("已支取活期本金 {p:.0} 与复利利息 {i:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankOpenTermDeposit { tier_id, amount } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_open_term_deposit(&tier_id, amount) {
                        Ok(id) => format!("已开立 #{id} 定期复利存单，本金 {amount:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankClaimMatured => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let (p, i, settled) = self.era4.bank_claim_matured_and_dividends();
                    format!("已结算 {settled} 笔到期定存：返还本金 {p:.0}，实得利息分红 +{i:.0} 金币")
                }
            }
            GameCommand::Era4BankBuyCityBond { city_id, units } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_buy_city_bond(&city_id, units) {
                        Ok((name, cost)) => format!("已认购 {units} 份「{name}」基建债券（{cost:.0} 金币）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankTakeLoan => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_take_leverage_loan() {
                        Ok(p) => format!("已借入 3 倍信用低息杠杆贷款 {p:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankRepayLoan => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_repay_loan() {
                        Ok((paid, cleared)) => {
                            if cleared {
                                format!("已偿还 {paid:.0} 金币，信用贷款全部结清")
                            } else {
                                format!("已部分偿还贷款 {paid:.0} 金币")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusSteamOverclock => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_steam_overclock() {
                        Ok(()) => "消耗 35 超频商机，开启 15 分钟全城蒸汽安全超频（2.0x 免过压）！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusCaravanWarp => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_caravan_warp() {
                        Ok((cnt, gained)) => format!("消耗 30 超频商机，{cnt} 支商队瞬移套利结算 +{gained:.0} 金币！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusBankTimeWarp => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_bank_time_warp(self.focus_energy) {
                        Ok(()) => "消耗 35 超频商机，商会银行复利与城邦债券推进 4 小时！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ExecuteEra4Reincarnation { terrain_id } => {
                match self.execute_era4_reincarnation(&terrain_id) {
                    Ok(msg) => msg,
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UnlockEra4BlueprintNode { node_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_blueprint_node(&node_id) {
                        Ok(name) => format!("已点亮薪火传承蓝图节点「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra4ScriptingMaster { enabled } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.scripting.master_enabled = enabled;
                    if enabled {
                        "已开启 IF-THEN 极客脚本总开关".to_string()
                    } else {
                        "已暂停 IF-THEN 极客脚本总开关".to_string()
                    }
                }
            }
            GameCommand::ExpandEra4ScriptSlot => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.expand_script_slot() {
                        Ok(max_s) => format!("极客脚本并发槽位已扩至 {max_s} 槽"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4ScriptRule {
                slot_idx,
                name,
                enabled,
                cond_a_id,
                cond_a_threshold,
                logic_op,
                cond_b_id,
                cond_b_threshold,
                action_id,
            } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let parsed_op = match logic_op.as_deref() {
                        Some("AND") | Some("and") | Some("And") => Some(LogicOp::And),
                        Some("OR") | Some("or") | Some("Or") => Some(LogicOp::Or),
                        _ => None,
                    };
                    match self.era4.scripting.set_rule(
                        slot_idx,
                        name,
                        enabled,
                        cond_a_id,
                        cond_a_threshold,
                        parsed_op,
                        cond_b_id,
                        cond_b_threshold,
                        action_id,
                    ) {
                        Ok(rule_name) => format!("已保存极客脚本槽位 {}「{rule_name}」", slot_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ImportEra4ScriptCode { code } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.scripting.import_text_code(&code) {
                        Ok(cnt) => format!("成功导入 {cnt} 条极客自动化脚本规则"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FulfillEra4GuildOrder { order_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.fulfill_guild_order(&order_id) {
                        Ok((gold, rep, lv)) => {
                            format!("已交付行会委托，获得 +{gold:.0} 金币、+{rep} 声望（当前 {lv} 级）")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RefreshEra4GuildOrders => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.guilds.refresh_orders();
                    "已刷新六大行业行会滚动委托".to_string()
                }
            }
            GameCommand::UnlockEra4MasterRecipe { recipe_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_master_recipe(&recipe_id) {
                        Ok(name) => format!("已兑换跨时代大师秘方「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CraftEra4MasterRecipe { recipe_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let has_vintage = self.era2.cellar.total_uncorked > 0;
                    match self.era4.craft_master_recipe(&recipe_id, has_vintage) {
                        Ok((name, val)) => format!("已制成大师秘方「{name}」（估值 {val:.0} 金币）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::HireEra4Notable { notable_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.hire_notable(&notable_id) {
                        Ok(name) => format!("已礼聘历史名士「{name}」入驻（不占市民人口）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StationEra4Notable { notable_id, stationed } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.station_notable(&notable_id, stationed) {
                        Ok(name) => {
                            if stationed {
                                format!("名士「{name}」已上岗驻扎")
                            } else {
                                format!("名士「{name}」已暂时离岗休整")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EquipEra4NotableItem {
                notable_id,
                slot,
                item_name,
            } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.equip_notable_item(&notable_id, slot, item_name) {
                        Ok(name) => format!("已为名士「{name}」配置专属装备"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::PublishEra4Edition { pub_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.publish_edition(&pub_id) {
                        Ok(name) => format!("已出版主题报刊典籍《{name}》！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4PublicOpinion { opinion_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_public_opinion(&opinion_id) {
                        Ok(name) => format!("城镇日报头版舆论已切换为【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4LuxuryQueue { queue_idx, recipe_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_luxury_queue(queue_idx, &recipe_id) {
                        Ok(name) => format!("精密奢品 #{} 队列已切换配方「{name}」", queue_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra4LuxuryOutputs => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let qty = self.era4.collect_luxury_outputs();
                    format!("已收取精密奢品成品 {qty} 件至商埠总仓")
                }
            }
            GameCommand::SupplyEra4Tier4Luxury => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.supply_tier4_luxury() {
                        Ok(_) => "已向高端市民投放 4 级奢侈品，全城士气上限突破！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusNotableEpiphany { notable_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_notable_epiphany(&notable_id) {
                        Ok((name, lv)) => {
                            format!("消耗 25 超频商机，名士「{name}」顿悟升至 Lv.{lv} 并刷新行会委托！")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RecruitEra4ArmyUnit { unit_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.recruit_army_unit(&unit_id) {
                        Ok(name) => format!("已招募正规军团兵种「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4FormationSlot { slot, unit_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_formation_slot(slot, unit_id) {
                        Ok(()) => format!("已更新九宫格阵型第 {} 号位", slot + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra4AutoExpedition { enabled } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.toggle_auto_expedition(enabled);
                    if enabled {
                        "已开启外围 60 关离线自动远征".to_string()
                    } else {
                        "已暂停外围远征推进".to_string()
                    }
                }
            }
            GameCommand::SetEra4ExpeditionStage { stage } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.set_expedition_stage(stage);
                    format!("外围远征目标关卡已设为第 {} 关", stage.clamp(1, 60))
                }
            }
            GameCommand::ClaimEra4BattleLoot => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let gold = self.era4.claim_battle_loot();
                    format!("已领取外围远征战利品 +{gold:.0} 金币")
                }
            }
            GameCommand::BuildEra4CivicFacility { facility_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.build_civic_facility(&facility_id) {
                        Ok(name) => format!("已建成市政公共设施「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4CouncilLaw { slot, law_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_council_law(slot, law_id) {
                        Ok(name) => format!("城镇议会第 {} 槽位法案更新：{name}", slot + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusExpeditionVolley => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_expedition_volley() {
                        Ok(()) => "消耗 25 超频商机，开启 20 分钟正规军团火力齐射（攻防 +50%）！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra4Tech { tech_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_tech(&tech_id, &mut self.era3.science_points) {
                        Ok(name) => format!("已研发城镇科技「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra4Milestone { milestone_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.claim_milestone(&milestone_id) {
                        Ok((name, gold)) => format!("已领取时代 4 里程碑「{name}」奖励 +{gold:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UseEra4Clue { clue_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.use_clue(&clue_id) {
                        Ok((Some(name), _, _)) => format!("研读线索道具，揭示了时代 4 未知图鉴「{name}」！"),
                        Ok((None, gold, cul)) => {
                            format!("时代 4 图鉴已全部揭示，线索溢出转化为 +{gold:.0} 金币、+{cul:.0} 文化")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra4Trial { trial_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.complete_trial(&trial_id) {
                        Ok(title) => {
                            let msg = format!("通关时代 4 专属试炼！获颁永久光环【{title}】");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra4FoundingExpo => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.complete_founding_expo() {
                        Ok(()) => {
                            let msg = "万商云集博览会圆满落成！立国玉玺铸就，时代 5【铁血邦国】大门正式敞开！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 4,
                                    tag: "endgame".to_string(),
                                    text: "时代 4·商业城镇：万商云集博览会与立国玉玺落成，获颁【实业兴邦 +150%】光环。".to_string(),
                                },
                            );
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EnterEra5 => {
        if self.era5.unlocked {
                    ok = false;
                    "已进入时代 5：铁血邦国".to_string()
                } else if !self.era4.progression.founding_expo_completed {
                    ok = false;
                    "需先完成时代 4【万商云集博览会与立国玉玺】才可迈入时代 5".to_string()
                } else {
                    let guild_gold = self.era4.guild_gold.to_f64_clamped();
                    let converted = (guild_gold / 1000.0)
                        .min(ERA5_STARTING_POUNDS_CAP)
                        .max(200.0);
                    self.era5.unlocked = true;
                    // 启动国库金镑绝不计入 era5_total_pounds_earned 解锁门槛
                    self.era5.add_starting_pounds(converted);
                    self.era5.sync_province_metrics();
                    let msg = format!(
                        "正式迈入时代 5【铁血邦国】！按 1000:1 兑换启动国库金镑 {:.0}，50 标准帝国编制与大平原/赤道雨林双行省就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 5,
                            tag: "era_start".to_string(),
                            text: "时代 5·铁血邦国：六大生态行省画卷展开，50 标准帝国编制集结，重工与大航海时代揭幕。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        5,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra5Workforce { node_id, delta } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.allocate_workforce(&node_id, delta) {
                        Ok(cnt) => format!("时代 5 编制「{node_id}」当前分配 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra5Workforce { node_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.fill_workforce(&node_id) {
                        Ok(cnt) => format!("时代 5 编制「{node_id}」已满编至 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra5IdleWorkforce => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let cleared = self.era5.reclaim_idle_workforce();
                    format!("已回收时代 5 全部 {cleared} 单位帝国编制")
                }
            }
            GameCommand::ApplyEra5WorkforcePreset { preset_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.apply_workforce_preset(&preset_id) {
                        Ok(name) => format!("已切换时代 5 国家排班预设：{name}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::OpenEra5Province { province_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.open_province(&province_id) {
                        Ok(name) => {
                            let msg = format!("成功开拓新行省【{name}】！帝国编制上限同步扩充");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra5Province { province_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.upgrade_province(&province_id) {
                        Ok((name, tier)) => format!("行省【{name}】建设升至第 {tier} 阶"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra5ProvinceFacility { province_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.build_province_counter_facility(&province_id) {
                        Ok(name) => format!("行省防灾与配套设施【{name}】竣工，环境减产已破解"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::HarvestEra5Provinces => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let (pounds, goods_cnt) = self.era5.harvest_provinces();
                    format!(
                        "收取六大行省产出：{pounds:.0} 国库金镑，{goods_cnt} 份行省特产入大仓"
                    )
                }
            }
            GameCommand::SetEra5WarehouseAutoLock { enabled } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    self.era5.futures_warehouse.auto_lock_materials = enabled;
                    format!(
                        "帝国大仓原料自动锁留：{}",
                        if enabled { "开启" } else { "关闭" }
                    )
                }
            }
            GameCommand::SellAllEra5Overflow => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let (units, pounds) = self.era5.sell_all_overflow();
                    format!("帝国大仓一键清仓非滞销溢出品 {units} 件，入账 {pounds:.0} 国库金镑")
                }
            }
            GameCommand::OpenEra5Futures {
                contract_id,
                is_long,
                leverage,
                margin_pounds,
                take_profit_pct,
                stop_loss_pct,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.open_futures_position(
                        &contract_id,
                        is_long,
                        leverage,
                        margin_pounds,
                        take_profit_pct,
                        stop_loss_pct,
                    ) {
                        Ok((pos_id, debit)) => format!(
                            "期货持仓 #{pos_id} 已开仓（{} · {}x），扣除保证金与手续费 {debit:.0} 金镑",
                            if is_long { "做多" } else { "做空" },
                            leverage
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CloseEra5Futures { position_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.close_futures_position(position_id) {
                        Ok((principal, profit, is_prof)) => {
                            if is_prof {
                                format!("期货 #{position_id} 盈利平仓！返还保证金 {principal:.0}，净赚 {profit:.0} 金镑")
                            } else {
                                format!("期货 #{position_id} 已平仓，返还剩余保证金 {principal:.0} 金镑")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra5QuantGrid {
                enabled,
                contract_id,
                buy_below_pct,
                sell_above_pct,
                margin_per_trade,
                leverage,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    self.era5.futures_warehouse.quant_rule =
                        crate::era5::futures_warehouse::QuantGridRule {
                            enabled,
                            contract_id,
                            buy_below_pct,
                            sell_above_pct,
                            margin_per_trade,
                            leverage: leverage.clamp(1, 5),
                        };
                    format!(
                        "期货网格量化脚本已{}",
                        if enabled { "启用" } else { "暂停" }
                    )
                }
            }
            GameCommand::Era5FocusFuturesInsiderLock => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_futures_insider_lock() {
                        Ok(()) => {
                            let msg = "消耗 35 点行政执行力启动【期货内幕精准锁盘】10 分钟：免手续费且免疫爆仓！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra5IndustryRecipe {
                line_id,
                queue_idx,
                recipe_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self
                        .era5
                        .industry_railway
                        .set_line_recipe(&line_id, queue_idx, &recipe_id)
                    {
                        Ok(name) => format!("重工产线「{line_id}」队列 #{} 切换配方【{name}】", queue_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra5IndustryQueues { line_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.upgrade_heavy_industry_queues(&line_id) {
                        Ok((name, q)) => format!("{name}并行队列扩建至 {q} 条"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra5Railway { railway_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.build_railway(&railway_id) {
                        Ok(name) => {
                            let msg = format!("跨省铁路干线【{name}】贯通！帝国编制上限同步提升");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuyEra5Train { train_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.buy_train(&train_id) {
                        Ok(name) => format!("专列编组【{name}】投入运营"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AssignEra5Governor {
                province_id,
                template_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.assign_governor(&province_id, &template_id) {
                        Ok(name) => format!("已为行省「{province_id}」委任总督 AI【{name}】（0 编制占用）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SwitchEra5Regime { regime_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.switch_regime(&regime_id) {
                        Ok(name) => format!("国家政体已切换为【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra5Policy { policy_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.unlock_policy(&policy_id) {
                        Ok(name) => format!("已解锁国策【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EquipEra5Policy { policy_id, equip } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.equip_policy(&policy_id, equip) {
                        Ok(msg) => {
                            self.era5.sync_province_metrics();
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SaveEra5RegimePreset { slot, name } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.save_regime_preset(slot, name) {
                        Ok(cname) => format!("已保存昼夜政体预设【{cname}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ApplyEra5RegimePreset { slot } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.apply_regime_preset(slot) {
                        Ok(cname) => {
                            self.era5.sync_province_metrics();
                            format!("已切换至昼夜政体预设【{cname}】")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::HireEra5Notable { notable_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.hire_notable(&notable_id) {
                        Ok(name) => format!("国家栋梁名士【{name}】已应召入幕（0 编制占用）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AppointEra5Minister {
                ministry,
                notable_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self
                        .era5
                        .cabinet_diplomacy
                        .appoint_minister(&ministry, &notable_id)
                    {
                        Ok(name) => format!("已委任【{name}】出任 {ministry} 部大臣"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era5DiplomacyAction {
                neighbor_id,
                action,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.diplomacy_action(&neighbor_id, &action) {
                        Ok(msg) => {
                            if action == "assimilate" {
                                self.push_event(msg.clone(), Some("fx_unlock"));
                            }
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra5SpyMission {
                mission_id,
                neighbor_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.start_spy_mission(&mission_id, &neighbor_id) {
                        Ok(name) => format!("已派遣潜伏特工执行【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era5FocusSpyLightning => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_spy_lightning() {
                        Ok(names) => {
                            let msg = format!(
                                "消耗 30 点行政执行力完成特工零暴露闪电行动：{}",
                                names.join("、")
                            );
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DisplayEra5MuseumWing { wing_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let counts = self.era5_museum_counts();
                    match self.era5.display_museum_wing(&wing_id, counts) {
                        Ok((name, burst)) => {
                            let msg = format!("国家博物院【{name}】正式策展开放！文化软实力 +{burst:.0}");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra5Ship { ship_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.build_ship(&ship_id) {
                        Ok(name) => format!("皇家船厂下水新舰【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DispatchEra5Fleet { ship_id, sea_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.dispatch_fleet(&ship_id, &sea_id) {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra5VoyageRewards => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let pounds = self.era5.collect_voyage_rewards();
                    format!("领取大航海远洋舰队宝藏与贸易收益 {pounds:.0} 国库金镑")
                }
            }
            GameCommand::Era5FocusFleetSurge => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_fleet_surge() {
                        Ok(cnt) => {
                            let msg = format!("消耗 35 点行政执行力启动【远洋急航】，{cnt} 支在航舰队剩余航程瞬间减半！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RecruitEra5ArmyUnit { unit_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.recruit_army_unit(&unit_id) {
                        Ok(name) => format!("现代化军团整编【{name}】+1 团"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra5FrontierPush { enabled } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    self.era5.voyage_frontier.frontier_auto_push = enabled;
                    format!(
                        "铁血边疆军团自动推关：{}",
                        if enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::CollectEra5FrontierRewards => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let pounds = self.era5.collect_frontier_rewards();
                    format!("领取铁血边疆战区战利品 {pounds:.0} 国库金镑")
                }
            }
            GameCommand::Era5FocusArmyBarrage => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_army_barrage() {
                        Ok(()) => {
                            let msg = "消耗 35 点行政执行力启动【军团饱和炮击】20 分钟：全攻防 +60%！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra5MegaprojectStage { project_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.start_megaproject_stage(&project_id) {
                        Ok((name, st)) => format!("国家大工程《{name}》第 {st} 阶段正式动工"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra5WonderStage { wonder_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.start_wonder_stage(&wonder_id) {
                        Ok((name, st)) => format!("世界奇观《{name}》第 {st} 阶段宏伟动工！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era5FocusWonderRush => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_wonder_rush() {
                        Ok(cnt) => {
                            let msg = format!("消耗 40 点行政执行力启动【奇观与大工程紧急督办】，{cnt} 项在建工程推进 2 小时并开启 15m ×2 提速！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra5Tech { tech_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.unlock_tech(&tech_id) {
                        Ok(name) => format!("邦国科技【{name}】研发完成"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra5Milestone { milestone_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.claim_milestone(&milestone_id) {
                        Ok((name, reward)) => format!("领取里程碑【{name}】奖励 {reward:.0} 国库金镑"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UseEra5Clue { clue_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.use_clue(&clue_id) {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra5Trial { trial_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.complete_trial(&trial_id) {
                        Ok((name, title)) => {
                            let msg = format!("通过时代 5 专属试炼【{name}】，获得永久称号：{title}");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra5ElectrificationExpo => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.complete_electrification_charter() {
                        Ok(()) => {
                            let msg = "万国工业博览会圆满落幕！【全球电气化宪章】签署，时代 6【人类文明】正式启幕！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 5,
                                    tag: "endgame".to_string(),
                                    text: "时代 5·铁血邦国：奇观落成并签署【全球电气化宪章】，迈向人类文明时代。".to_string(),
                                },
                            );
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M1)
            GameCommand::EnterEra6 => {
                if self.era6.unlocked {
                    ok = false;
                    "已进入时代 6：人类文明".to_string()
                } else if !self.era5.progression.electrification_charter_completed {
                    ok = false;
                    "需先完成时代 5【万国工业博览会与电气化宪章】才可迈入时代 6".to_string()
                } else {
                    let pounds = self.era5.treasury_pounds.to_f64_clamped();
                    let converted = (pounds / 1000.0)
                        .min(ERA6_STARTING_CREDITS_CAP)
                        .max(200.0);
                    self.era6.unlocked = true;
                    // 启动全球信用点绝不计入 era6_total_credits_earned 解锁门槛
                    self.era6.add_starting_credits(converted);
                    let orchard_units = self.era1_orchard_carbon_units();
                    self.era6.sync_metrics(orchard_units);
                    let msg = format!(
                        "正式迈入时代 6【人类文明】！按 1000:1 兑换启动全球信用点 {:.0}，100 全球专家与算力线程就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 6,
                            tag: "era_start".to_string(),
                            text: "时代 6·人类文明：全球电网与核聚变时代启幕，100 专家与算力线程集结，开启碳中和与算力跃迁。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        6,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra6Workforce { node_id, delta } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.allocate_workforce(&node_id, delta) {
                        Ok(cnt) => format!("时代 6 线程「{node_id}」当前分配 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra6Workforce { node_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.fill_workforce(&node_id) {
                        Ok(cnt) => format!("时代 6 线程「{node_id}」已满编 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra6IdleWorkforce => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let count = self.era6.reclaim_idle_workforce();
                    format!("已回收时代 6 线程分配 {count} 单位")
                }
            }
            GameCommand::ApplyEra6WorkforcePreset { preset_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.apply_workforce_preset(&preset_id) {
                        Ok(name) => format!("已应用时代 6 线程预设「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra6PowerPlant { plant_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.build_power_plant(&plant_id) {
                        Ok(name) => {
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            let msg = format!("建成「{name}」，全球电网装机扩容并新增 15 专家/线程上限");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra6CarbonCaptureTower => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.build_carbon_capture_tower() {
                        Ok(cnt) => {
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("建成第 {cnt} 座【碳捕捉塔】，全球净碳排进一步压降")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ElectrifyEra6LegacyFactory => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.electrify_legacy_factory() {
                        Ok(cnt) => {
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("第 {cnt} 座旧时代重厂完成全面电气化，升级为超级工厂")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra6ComputeCenter => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let orchard_units = self.era1_orchard_carbon_units();
                    match self.era6.upgrade_compute_center(orchard_units) {
                        Ok((tier, name)) => {
                            let msg = format!("全球计算中心升级至 {tier} 阶【{name}】！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ConfigureEra6ScriptSlot {
                slot_idx,
                enabled,
                condition,
                action,
                subroutine_id,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let topics = self.era6.unlock_metrics.info_ai_topics_completed;
                    match self.era6.grid_compute.configure_script_slot(
                        slot_idx,
                        enabled,
                        condition,
                        action,
                        subroutine_id,
                        topics,
                    ) {
                        Ok(()) => format!("嵌套脚本槽位 #{slot_idx} 已更新"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra6AiOptimizer { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let topics = self.era6.unlock_metrics.info_ai_topics_completed;
                    match self.era6.grid_compute.toggle_ai_optimizer(enabled, topics) {
                        Ok(state) => {
                            if state {
                                "AI 自动优化器已启动：全局算力与脚本调度进入峰值态".to_string()
                            } else {
                                "AI 自动优化器已暂停".to_string()
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusSynchronousWarp => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_synchronous_warp() {
                        Ok(msg) => {
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusQuantumOverclock => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_quantum_overclock() {
                        Ok(msg) => {
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusGeneLosslessFusion => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_gene_lossless_fusion() {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusOrbitalStrike => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_orbital_strike() {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusDecodeSignal => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.decode_alien_signal_instant() {
                        Ok(cnt) => format!("奇点脉冲秒译异界神秘信号！累计已破译 {cnt} 条"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M2)
            GameCommand::SetEra6WarehouseAutoLock { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    self.era6.bank_warehouse.auto_lock_materials = enabled;
                    format!(
                        "全球大仓自动锁留奇观/实验原料已{}",
                        if enabled { "开启" } else { "关闭" }
                    )
                }
            }
            GameCommand::SellAllEra6Overflow => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let no_comm = self.era6.prestige_timelines.has_active_rule("no_commerce");
                    match self.era6.bank_warehouse.sell_all_overflow(no_comm) {
                        Ok((credits, qty)) => {
                            self.era6.add_credits(credits);
                            format!("全球大仓一键售出 {qty} 份非滞销溢出品，入账 {credits:.0} 全球信用点")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra6InterestRate { rate_pct } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.bank_warehouse.set_base_interest_rate(rate_pct) {
                        Ok(r) => format!("全球央行基准利率调整为 {r:.1}%"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::OpenEra6Derivative {
                derivative_id,
                is_long,
                leverage,
                margin_credits,
                take_profit_pct,
                stop_loss_pct,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let no_comm = self.era6.prestige_timelines.has_active_rule("no_commerce");
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self.era6.bank_warehouse.open_derivative(
                        &derivative_id,
                        is_long,
                        leverage,
                        margin_credits,
                        take_profit_pct,
                        stop_loss_pct,
                        cur,
                        no_comm,
                    ) {
                        Ok((id, debit)) => {
                            self.era6.spend_credits(debit);
                            format!("已开立衍生品仓位 #{id}（保证金 {debit:.0} 信用点，{leverage}x）")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CloseEra6Derivative { position_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.bank_warehouse.close_derivative(position_id) {
                        Ok((principal, net_profit, profitable)) => {
                            // 本金返还不计入 era6_total_credits_earned 解锁门槛
                            self.era6.add_starting_credits(principal);
                            if net_profit > 0.0 {
                                self.era6.add_credits(net_profit);
                            }
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            if profitable {
                                format!("衍生品仓位 #{position_id} 盈利平仓：净赚 {net_profit:.0} 信用点")
                            } else {
                                format!("衍生品仓位 #{position_id} 平仓结算，返还本金 {principal:.0}")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra6QuantRule {
                enabled,
                derivative_id,
                buy_below_pct,
                sell_above_pct,
                margin_per_trade,
                leverage,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.set_bank_quant_rule(DerivativeQuantRule {
                        enabled,
                        derivative_id,
                        buy_below_pct,
                        sell_above_pct,
                        margin_per_trade,
                        leverage,
                    }) {
                        Ok(()) => format!(
                            "高频衍生品量化策略已{}",
                            if enabled { "启用" } else { "暂停" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ExpandEra6VerticalFarm => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self.era6.farm_university.expand_vertical_farm(cur) {
                        Ok((layers, cost)) => {
                            self.era6.spend_credits(cost);
                            self.era6.expand_workforce_capacity(20);
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("摩天垂直生态农场扩建至第 {layers}/100 层")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra6GeneFusion { crop_id, affix_ids } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut lossless = self.era6.gene_lossless_fusion_ready;
                    match self
                        .era6
                        .farm_university
                        .start_gene_fusion(&crop_id, affix_ids, &mut lossless)
                    {
                        Ok((name, secs)) => {
                            self.era6.gene_lossless_fusion_ready = lossless;
                            format!("启动未来基因超级作物「{name}」融合培育（预计 {secs}s）")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra6GeneFusion => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.farm_university.claim_gene_fusion() {
                        Ok((cid, cname, cnt)) => {
                            self.era6.bank_warehouse.add_good(
                                &cid,
                                &cname,
                                "super_crop",
                                8_000.0,
                                5,
                            );
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("成功培育未来基因超级作物「{cname}」（累计 {cnt} 批），时代 2 料理/酒窖同步 ×5！")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra6FrontierTopic { topic_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let mut rp = self.era6.research_points;
                    match self
                        .era6
                        .farm_university
                        .start_frontier_topic(&topic_id, cur, &mut rp)
                    {
                        Ok((name, cost)) => {
                            self.era6.research_points = rp;
                            self.era6.spend_credits(cost);
                            format!("跨学科大学城启动前沿课题「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M3)
            GameCommand::ToggleEra6Challenge {
                challenge_id,
                selected,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self
                        .era6
                        .prestige_timelines
                        .toggle_challenge_selection(&challenge_id, selected)
                    {
                        Ok(()) => format!(
                            "星级挑战「{challenge_id}」已{}",
                            if selected { "勾选加入本轮" } else { "取消勾选" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra6GeneNode { node_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut genes = self.era6.civilization_genes;
                    match self
                        .era6
                        .prestige_timelines
                        .unlock_gene_node(&node_id, &mut genes)
                    {
                        Ok((name, lv)) => {
                            self.era6.civilization_genes = genes;
                            format!("文明基因树节点「{name}」升级至 Lv.{lv}")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReincarnateEra6 { doctrine_id } => {
                match self.execute_era6_reincarnation(&doctrine_id) {
                    Ok(msg) => msg,
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::StartEra6SubTimeline { slot, doctrine_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let tl_unlocked = self
                        .era6
                        .unlocked_tabs()
                        .iter()
                        .any(|t| t == "timelines_multiverse");
                    let gates = self.era6.secondary_gates();
                    let mut genes = self.era6.civilization_genes;
                    match self.era6.prestige_timelines.start_sub_timeline(
                        slot,
                        &doctrine_id,
                        &mut genes,
                        tl_unlocked,
                        gates.timeline_slot_3_ready,
                        gates.timeline_slot_4_ready,
                    ) {
                        Ok(msg) => {
                            self.era6.civilization_genes = genes;
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StopEra6SubTimeline { slot } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.prestige_timelines.stop_sub_timeline(slot) {
                        Ok(()) => format!("子时间线 #{slot} 已暂停挂机"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M4)
            GameCommand::PassEra6Covenant { covenant_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut sp = self.era6.soft_power;
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self.era6.council_forces.pass_covenant(&covenant_id, &mut sp, cur) {
                        Ok((name, cost)) => {
                            self.era6.soft_power = sp;
                            self.era6.spend_credits(cost);
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("联合国全球理事会全票通过公约「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EquipEra6Covenant { covenant_id, equip } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.council_forces.equip_covenant(&covenant_id, equip) {
                        Ok(()) => format!(
                            "全球公约「{covenant_id}」已{}",
                            if equip { "激活生效" } else { "卸下" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RecruitEra6DefenseUnit { unit_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let cost_mult = self.era6.farm_university.wonder_army_cost_multiplier();
                    match self.era6.council_forces.recruit_unit(&unit_id, cur, cost_mult) {
                        Ok((name, cost)) => {
                            self.era6.spend_credits(cost);
                            format!("已编组现代立体兵种「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra6ExpeditionPush { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    self.era6.council_forces.expedition_push_enabled = enabled;
                    format!(
                        "150 关禁区立体远征自动推进已{}",
                        if enabled { "启动" } else { "暂停" }
                    )
                }
            }
            GameCommand::CollectEra6ExpeditionRewards => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let credits = self.era6.council_forces.collect_expedition_rewards();
                    if credits <= 0.0 {
                        ok = false;
                        "当前暂无待领取的禁区远征战利品".to_string()
                    } else {
                        self.era6.add_credits(credits);
                        format!("领取禁区远征战利品：{credits:.0} 全球信用点")
                    }
                }
            }
            // Era 6 (M5)
            GameCommand::StartEra6WonderStage { wonder_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let cost_mult = self.era6.farm_university.wonder_army_cost_multiplier();
                    let final_ready = self.era6.secondary_gates().final_wonders_ready;
                    match self.era6.wonders_spark.start_wonder_stage(
                        &wonder_id,
                        cur,
                        cost_mult,
                        final_ready,
                    ) {
                        Ok((name, stage, cost)) => {
                            self.era6.spend_credits(cost);
                            let msg = format!("动工世界奇观「{name}」第 {stage}/10 阶段");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra6SparkTowerStage => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let cost_mult = self.era6.farm_university.wonder_army_cost_multiplier();
                    match self.era6.wonders_spark.start_spark_tower_stage(cur, cost_mult) {
                        Ok((stage, cost)) => {
                            self.era6.spend_credits(cost);
                            let msg = format!("动工终极奇观【文明火种塔】第 {stage}/12 阶段");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DecodeEra6MultiverseCoord { coord_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut pulse = self.era6.singularity_pulse;
                    let sigs = self.era6.signals_decoded;
                    match self
                        .era6
                        .wonders_spark
                        .decode_multiverse_coord(&coord_id, &mut pulse, sigs)
                    {
                        Ok(name) => {
                            self.era6.singularity_pulse = pulse;
                            let msg = format!("深空射电阵列破译异界坐标「{name}」！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra6Tech { tech_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut rp = self.era6.research_points;
                    let mut cp = self.era6.culture_points;
                    let mut fl = self.era6.grid_compute.flops_reserve;
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self
                        .era6
                        .progression
                        .unlock_tech(&tech_id, &mut rp, &mut cp, &mut fl, cur)
                    {
                        Ok((name, cost)) => {
                            self.era6.research_points = rp;
                            self.era6.culture_points = cp;
                            self.era6.grid_compute.flops_reserve = fl;
                            self.era6.spend_credits(cost);
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("研发时代 6 前沿科技「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra6Milestone { milestone_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let orchard_units = self.era1_orchard_carbon_units();
                    let metrics = self.era6.milestone_metrics(orchard_units);
                    match self.era6.progression.claim_milestone(&milestone_id, &metrics) {
                        Ok((name, reward)) => {
                            self.era6.add_credits(reward);
                            format!("领取时代 6 里程碑「{name}」，奖励 {reward:.0} 全球信用点")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UseEra6Clue { clue_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.progression.use_clue(&clue_id) {
                        Ok((msg, overflow_c, overflow_f)) => {
                            if overflow_c > 0.0 {
                                self.era6.add_credits(overflow_c);
                            }
                            if overflow_f > 0.0 {
                                self.era6.grid_compute.flops_reserve += overflow_f;
                            }
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra6Trial { trial_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let total_wonders = self.era5.wonders.completed_wonders_count()
                        + self.era6.wonders_spark.completed_new_wonders_count();
                    match self.era6.progression.complete_trial(
                        &trial_id,
                        self.era6.grid_compute.zero_carbon_utopia_active,
                        self.era6.grid_compute.compute_tier,
                        self.era6.grid_compute.ai_optimizer_enabled,
                        self.era6.workforce.total_capacity,
                        self.era6.council_forces.max_stage_cleared,
                        total_wonders,
                    ) {
                        Ok((name, title)) => {
                            let msg = format!("通关时代 6 终极试炼「{name}」！获颁永久称号【{title}】");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra6SparkEndgame => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let orchard_units = self.era1_orchard_carbon_units();
                    let era5_wonders = self.era5.wonders.completed_wonders_count();
                    self.era6
                        .sync_metrics_with_era5_wonders(orchard_units, era5_wonders);
                    let total_wonders =
                        era5_wonders + self.era6.wonders_spark.completed_new_wonders_count();
                    match self.era6.progression.complete_spark_endgame(
                        self.era6.workforce.total_capacity,
                        self.era6.council_forces.max_stage_cleared,
                        self.era6.council_forces.has_multiverse_full_coords,
                        total_wonders,
                        self.era6.prestige_timelines.completed_challenges_count(),
                        self.era6.wonders_spark.spark_tower.completed_stages,
                    ) {
                        Ok(()) => {
                            self.era6.wonders_spark.multiverse_gateway_active = true;
                            self.era6.sync_metrics_with_era5_wonders(orchard_units, era5_wonders);
                            let msg = "【文明火种塔】12 阶段封顶落成！第二阶段【多元宇宙跃迁接口】正式点亮！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 6,
                                    tag: "endgame".to_string(),
                                    text: "时代 6·人类文明收官：【文明火种塔】封顶，点亮修仙/魔法/机甲/科幻多元宇宙跃迁接口！".to_string(),
                                },
                            );
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
        };

        self.check_inspirations();
        CommandResult {
            ok,
            message,
            hud: self.hud_summary(),
        }
    }

    pub fn hud_summary(&mut self) -> HudSummaryDto {
        let rate = BigNumber::from_f64(self.current_rate_f64());
        let coin = self
            .resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero);
        let pending_count: u32 = self.plots.iter().map(|p| p.ready_count).sum();
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let term_elapsed = self.world_time_secs % SOLAR_TERM_DURATION_SECS;
        let solar_remaining_secs = (SOLAR_TERM_DURATION_SECS - term_elapsed).max(0.0).ceil() as u32;
        let (_, wh_val) = self.warehouse_total_value();
        let active_spot = self
            .spots
            .iter()
            .find(|s| s.id == self.fishing.active_spot_id);
        let fishing_spot_name = active_spot
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "浅滩小溪".to_string());
        let active_cast_secs = active_spot.map(|s| s.cast_secs).unwrap_or(45.0);
        let fishing_progress_pct =
            ((self.fishing.cast_progress_secs / active_cast_secs) * 100.0).clamp(0.0, 100.0) as u8;
        let claimable_tasks = self
            .active_tasks
            .iter()
            .filter(|t| t.progress >= t.target)
            .count() as u32;

        let active_zone = self
            .forage_zones
            .iter()
            .find(|z| z.id == self.foraging.active_zone_id);
        let forage_zone_name = active_zone
            .map(|z| z.name.clone())
            .unwrap_or_else(|| "灌木林".to_string());
        let active_forage_secs = active_zone.map(|z| z.forage_secs).unwrap_or(35.0);
        let forage_progress_pct =
            ((self.foraging.progress_secs / active_forage_secs) * 100.0).clamp(0.0, 100.0) as u8;

        let active_tea_name = if self.tea.remaining_secs > 0.0 {
            self.tea
                .active_tea_id
                .as_ref()
                .and_then(|tid| self.tea_defs.iter().find(|t| &t.id == tid))
                .map(|t| t.name.clone())
        } else {
            None
        };

        let era2_highlight_hint = if self.era2.unlocked {
            let ready_cellar = self
                .era2
                .cellar
                .slots
                .iter()
                .filter(|s| {
                    s.recipe_id.is_some()
                        && aging_tier_for_secs(s.elapsed_secs).0 >= s.target_tier
                })
                .count();
            if self.era2.commerce.salon_ready {
                Some("品鉴沙龙可开!".to_string())
            } else if self.era2.commerce.auction_ready {
                Some("私密拍卖可拍!".to_string())
            } else if ready_cellar > 0 {
                Some(format!("酒窖可出窖({ready_cellar})"))
            } else if self.era2.workforce.idle_count() > 0 {
                Some(format!("空闲雇工({})", self.era2.workforce.idle_count()))
            } else if let Some(b1) = self.era2.kitchen.active_slot_1.as_ref().filter(|b| b.remaining_secs > 0.0) {
                let dname = find_dish(&b1.dish_id).map(|d| d.name).unwrap_or_else(|| "庄园料理".into());
                Some(format!("{dname} {}m", (b1.remaining_secs / 60.0).ceil() as u64))
            } else {
                None
            }
        } else {
            None
        };

        HudSummaryDto {
            skin_id: self.skin_id.clone(),
            season_label: term.name.clone(),
            rate_display: format!("{}/s", rate.format_short()),
            focus_pct: self.focus_energy.round() as u8,
            pending_count,
            coin_display: coin.format_short(),
            solar_remaining_secs,
            warehouse_used: self.inventory.used_count(),
            warehouse_capacity: if self
                .era6
                .prestige_timelines
                .has_active_rule("storage_minus_85")
            {
                ((self.inventory.capacity as f64) * 0.15).round().max(10.0) as u64
            } else {
                self.inventory.capacity
            },
            warehouse_value_display: BigNumber::from_f64(wh_val).format_short(),
            fishing_spot_name,
            fishing_progress_pct,
            bottle_count: self.fishing.bottle_count,
            claimable_tasks,
            plots_count: self.plots.len() as u32,
            weather_label: self.weather.current.name().to_string(),
            insects_discovered: self.ecology.discovered_insects.len() as u32,
            forage_zone_name,
            forage_progress_pct,
            active_tea_name,
            tea_remaining_secs: self.tea.remaining_secs.max(0.0).ceil() as u32,
            has_traveler: self.events_state.pending_traveler.is_some(),
            bonsai_stage: self.bonsai.stage,
            workforce_allocated: self.workforce.allocated_total(),
            workforce_capacity: self.workforce.total_capacity,
            workforce_idle: self.workforce.idle_count(),
            workforce_label: self.workforce.display_name.clone(),
            workflow_energy: self.workflow_energy.floor() as u32,
            workflow_energy_max: MAX_WORKFLOW_ENERGY as u32,
            overdrive_secs: self.overdrive_secs.ceil() as u32,
            focus_tier_label: self.focus_tier_label().to_string(),
            era2_unlocked: self.era2.unlocked,
            silver_display: self.era2.silver_coins.format_short(),
            era2_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era2.trusteeship.silver_from_trusteeship_rate).format_short()
            ),
            era2_pending_count: self
                .era2
                .livestock
                .barns
                .iter()
                .map(|b| b.ready_count as u32)
                .sum(),
            craftsmanship_energy: self.era2.craftsmanship_energy.floor() as u32,
            craftsmanship_energy_max: MAX_CRAFTSMANSHIP_ENERGY as u32,
            era2_workforce_allocated: self.era2.workforce.allocated_total(),
            era2_workforce_capacity: self.era2.workforce.total_capacity,
            era2_workforce_idle: self.era2.workforce.idle_count(),
            era2_reputation: self.era2.reputation,
            era2_nobility_title: nobility_title_for_rep(self.era2.reputation).to_string(),
            era2_highlight_hint,
            era3_unlocked: self.era3.unlocked,
            town_coins_display: self.era3.town_coins.format_short(),
            era3_science_display: BigNumber::from_f64(self.era3.science_points).format_short(),
            era3_workforce_allocated: self.era3.workforce.allocated_total(),
            era3_workforce_capacity: self.era3.workforce.total_capacity,
            era3_workforce_idle: self.era3.workforce.idle_count(),
            collective_flow_energy: self.era3.collective_flow_energy.floor() as u32,
            collective_flow_energy_max: MAX_COLLECTIVE_FLOW_ENERGY as u32,
            era3_morale_pct: self.era3.civic.morale_pct.round() as u32,
            era3_hydro_kw: self.era3.hydro.effective_output_kw,
            era3_combat_stage: self.era3.militia.max_stage_cleared,
            era3_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era3.estimated_town_coins_per_sec()).format_short()
            ),
            offline_digest_pending_label: self.last_offline_report.as_ref().and_then(|r| {
                if !r.show_digest {
                    return None;
                }
                let mins = (r.elapsed_secs / 60.0).floor() as u64;
                if mins >= 60 {
                    Some(format!("离线 {}h 日报待看", mins / 60))
                } else {
                    Some(format!("离线 {mins}m 日报待看"))
                }
            }),
            ready_heirloom_count: self.ready_heirloom_slots().len(),
            era4_unlocked: self.era4.unlocked,
            guild_gold_display: self.era4.guild_gold.format_short(),
            era4_culture_display: BigNumber::from_f64(self.era4.culture_points).format_short(),
            era4_workforce_allocated: self.era4.workforce.allocated_total(),
            era4_workforce_capacity: self.era4.workforce.total_capacity,
            era4_workforce_idle: self.era4.workforce.idle_count(),
            overclock_energy: self.era4.overclock_energy.floor() as u32,
            overclock_energy_max: MAX_OVERCLOCK_ENERGY as u32,
            era4_morale_pct: {
                let eval = self.era4.grid.evaluate();
                let civic_met = eval.net_pollution <= 0
                    && self.era4.unlock_metrics.has_waterworks
                    && self.era4.unlock_metrics.has_police_station;
                self.era4
                    .print_luxury
                    .effective_morale_pct(eval.morale_penalty_pct, civic_met)
                    .round() as u32
            },
            era4_expedition_stage: self.era4.military_council.max_stage_cleared,
            era4_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era4.estimated_guild_gold_per_sec()).format_short()
            ),
            era4_preview_legacy_points: self.era4.preview_legacy_points().floor() as u32,
            era5_unlocked: self.era5.unlocked,
            treasury_pounds_display: self.era5.treasury_pounds.format_short(),
            era5_soft_power_display: BigNumber::from_f64(self.era5.soft_power).format_short(),
            era5_workforce_allocated: self.era5.workforce.allocated_total(),
            era5_workforce_capacity: self.era5.workforce.total_capacity,
            era5_workforce_idle: self.era5.workforce.idle_count(),
            executive_energy: self.era5.executive_energy.floor() as u32,
            executive_energy_max: MAX_EXECUTIVE_ENERGY as u32,
            era5_frontier_stage: self.era5.unlock_metrics.frontier_stage_cleared,
            era5_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era5.last_pounds_rate_per_sec).format_short()
            ),
            era6_unlocked: self.era6.unlocked,
            global_credits_display: self.era6.global_credits.format_short(),
            era6_flops_display: BigNumber::from_f64(self.era6.grid_compute.flops_reserve)
                .format_short(),
            era6_workforce_allocated: self.era6.workforce.allocated_total(),
            era6_workforce_capacity: self.era6.workforce.total_capacity,
            era6_workforce_idle: self.era6.workforce.idle_count(),
            singularity_pulse: self.era6.singularity_pulse.floor() as u32,
            singularity_pulse_max: MAX_SINGULARITY_PULSE as u32,
            era6_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era6.last_credits_rate_per_sec).format_short()
            ),
        }
    }

    pub fn drawer_quick(&mut self) -> DrawerQuickDto {
        let hud = self.hud_summary();
        let (sellable_count, wh_val) = self.warehouse_total_value();
        let mut quick_actions = vec![
            QuickActionItemDto {
                id: "harvest_all".to_string(),
                label: "一键收获".to_string(),
                badge: (hud.pending_count > 0).then(|| hud.pending_count.to_string()),
                enabled: hud.pending_count > 0,
                priority: Some(if hud.pending_count > 0 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{} 轮待收", hud.pending_count)),
            },
            QuickActionItemDto {
                id: "irrigate_all".to_string(),
                label: "一键灌溉".to_string(),
                badge: None,
                enabled: true,
                priority: Some("normal".to_string()),
                sub_label: Some("免费免人".to_string()),
            },
            QuickActionItemDto {
                id: "sell_warehouse".to_string(),
                label: "出售仓库".to_string(),
                badge: (sellable_count > 0)
                    .then(|| BigNumber::from_f64(wh_val).format_short()),
                enabled: sellable_count > 0,
                priority: Some(if sellable_count >= 100 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{sellable_count} 件")),
            },
        ];

        let mut next_unlock_hint: Option<String> = None;

        if self.total_harvests >= 1
            || self.completed_tasks >= 1
            || !self.unlocked_techs.is_empty()
            || hud.claimable_tasks > 0
        {
            quick_actions.push(QuickActionItemDto {
                id: "claim_all_tasks".to_string(),
                label: "领取任务".to_string(),
                badge: (hud.claimable_tasks > 0).then(|| hud.claimable_tasks.to_string()),
                enabled: hud.claimable_tasks > 0,
                priority: Some(if hud.claimable_tasks > 0 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{} 个可领", hud.claimable_tasks)),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("完成首次收获解锁「领取任务」".to_string());
        }

        if self.fishing.total_catches >= 1 || self.fishing.bottle_count >= 1 {
            quick_actions.push(QuickActionItemDto {
                id: "open_bottle".to_string(),
                label: "拆漂流瓶".to_string(),
                badge: (self.fishing.bottle_count > 0)
                    .then(|| self.fishing.bottle_count.to_string()),
                enabled: self.fishing.bottle_count > 0,
                priority: Some(if self.fishing.bottle_count > 0 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{} 只可拆", self.fishing.bottle_count)),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("钓到首条渔获解锁「拆漂流瓶」".to_string());
        }

        if self.plots.len() >= 4 || self.unlocked_techs.len() >= 2 || self.focus_energy >= 20.0 {
            quick_actions.push(QuickActionItemDto {
                id: "focus_overdrive".to_string(),
                label: "专注过载".to_string(),
                badge: Some(format!("{}%", hud.focus_pct)),
                enabled: self.workflow_energy >= 20.0,
                priority: Some("normal".to_string()),
                sub_label: Some("-20 精力".to_string()),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("专注达 20% 或开垦第 4 块地解锁「专注过载」".to_string());
        }

        if self.offline_flux_secs >= 60.0 {
            let mins = (self.offline_flux_secs / 60.0).floor() as u64;
            quick_actions.push(QuickActionItemDto {
                id: "consume_flux".to_string(),
                label: "沙漏加速".to_string(),
                badge: Some(format!("{mins}m")),
                enabled: true,
                priority: Some("normal".to_string()),
                sub_label: Some(format!("推进 5m ({mins}m)")),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("离线积攒满 60s 沙漏解锁「沙漏加速」".to_string());
        }

        if !self.unlocked_techs.is_empty() || self.tea.total_brewed >= 1 {
            let tea_badge = if self.tea.remaining_secs > 0.0 {
                Some(format!("{}m", (self.tea.remaining_secs / 60.0).ceil() as u64))
            } else {
                Some("可泡".to_string())
            };
            quick_actions.push(QuickActionItemDto {
                id: "brew_tea".to_string(),
                label: "泡茶".to_string(),
                badge: tea_badge.clone(),
                enabled: true,
                priority: Some("normal".to_string()),
                sub_label: tea_badge,
            });
        }

        let tasks_tab_unlocked = self.is_era1_tab_unlocked("tasks");
        if tasks_tab_unlocked {
            if let Some(tr) = &self.events_state.pending_traveler {
                quick_actions.push(QuickActionItemDto {
                    id: "resolve_traveler".to_string(),
                    label: "接待旅人".to_string(),
                    badge: Some(tr.name.clone()),
                    enabled: true,
                    priority: Some("primary".to_string()),
                    sub_label: Some(tr.name.clone()),
                });
            }

            if self.total_harvests >= 2 && self.events_state.guess.guessed_weather.is_none() {
                quick_actions.push(QuickActionItemDto {
                    id: "weather_guess".to_string(),
                    label: "气象竞猜".to_string(),
                    badge: Some(self.events_state.guess.hint_weather.name().to_string()),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some(self.events_state.guess.hint_weather.name().to_string()),
                });
            }
        }

        let e2_comp_cnt = self.era2_compendium_counts().0;
        let e2_tabs = self.era2.unlocked_tabs_with_compendium(e2_comp_cnt);
        let e2_next_hint = self.era2.next_unlock_hint(e2_comp_cnt);
        let e3_tabs = self.era3.unlocked_tabs();
        let e3_next_hint = self.era3.next_unlock_hint();

        let e5_tabs = self.era5.unlocked_tabs();
        if self.era6.unlocked {
            let bw_panel = self.era6_bank_warehouse_panel(None);
            let e6_tabs = self.era6.unlocked_tabs();
            quick_actions = vec![QuickActionItemDto {
                id: "e6_sell_overflow".to_string(),
                label: "卖溢出品".to_string(),
                badge: (bw_panel.total_overflow_value_credits > 0.0).then(|| {
                    BigNumber::from_f64(bw_panel.total_overflow_value_credits).format_short()
                }),
                enabled: bw_panel.total_overflow_value_credits > 0.0
                    && !bw_panel.commerce_blocked_by_challenge,
                priority: Some(
                    if bw_panel.total_overflow_value_credits > 0.0 {
                        "primary"
                    } else {
                        "normal"
                    }
                    .to_string(),
                ),
                sub_label: Some("跳过滞销/锁留".to_string()),
            }];
            if e6_tabs.iter().any(|t| t == "compute_scripts") {
                quick_actions.push(QuickActionItemDto {
                    id: "e6_quantum_overclock".to_string(),
                    label: "量子超频".to_string(),
                    badge: Some("×3".to_string()),
                    enabled: self.era6.singularity_pulse >= 45.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-45 奇点脉冲".to_string()),
                });
            }
            if e6_tabs.iter().any(|t| t == "vertical_farm_genetics") {
                quick_actions.push(QuickActionItemDto {
                    id: "e6_gene_lossless_fusion".to_string(),
                    label: "基因无损融合".to_string(),
                    badge: Some("100%".to_string()),
                    enabled: self.era6.singularity_pulse >= 40.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-40 奇点脉冲".to_string()),
                });
            }
            if e6_tabs.iter().any(|t| t == "council_expedition") {
                let pending_exp = self.era6.council_forces.pending_reward_credits;
                quick_actions.push(QuickActionItemDto {
                    id: "e6_claim_expedition".to_string(),
                    label: "领禁区战利".to_string(),
                    badge: (pending_exp > 0.0)
                        .then(|| BigNumber::from_f64(pending_exp).format_short()),
                    enabled: pending_exp > 0.0,
                    priority: Some(if pending_exp > 0.0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("已通 {}/150 关", self.era6.council_forces.max_stage_cleared)),
                });
                quick_actions.push(QuickActionItemDto {
                    id: "e6_orbital_strike".to_string(),
                    label: "轨道打击".to_string(),
                    badge: Some("+75%".to_string()),
                    enabled: self.era6.singularity_pulse >= 40.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-40 奇点脉冲".to_string()),
                });
            }
            if e6_tabs
                .iter()
                .any(|t| t == "wonders_spark" || t == "timelines_multiverse")
            {
                quick_actions.push(QuickActionItemDto {
                    id: "e6_synchronous_warp".to_string(),
                    label: "奇点跃迁".to_string(),
                    badge: Some("+3h".to_string()),
                    enabled: self.era6.singularity_pulse >= 50.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-50 奇点脉冲".to_string()),
                });
            }
        } else if self.era5.unlocked {
            let fw_panel = self.era5_futures_warehouse_panel();
            let pending_goods: u64 = self
                .era5
                .provinces
                .provinces
                .iter()
                .map(|p| p.accumulated_goods.values().sum::<u64>())
                .sum();
            quick_actions = vec![
                QuickActionItemDto {
                    id: "e5_harvest_provinces".to_string(),
                    label: "收行省特产".to_string(),
                    badge: (pending_goods > 0).then(|| pending_goods.to_string()),
                    enabled: pending_goods > 0,
                    priority: Some(if pending_goods > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_goods} 件待入仓")),
                },
                QuickActionItemDto {
                    id: "e5_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (fw_panel.overflow_sell_pounds > 0.0)
                        .then(|| BigNumber::from_f64(fw_panel.overflow_sell_pounds).format_short()),
                    enabled: fw_panel.overflow_sell_pounds > 0.0,
                    priority: Some(
                        if fw_panel.overflow_sell_pounds > 0.0 && pending_goods == 0 {
                            "primary"
                        } else {
                            "normal"
                        }
                        .to_string(),
                    ),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
                QuickActionItemDto {
                    id: "e5_futures_lock".to_string(),
                    label: "期货锁盘".to_string(),
                    badge: (self.era5.futures_warehouse.insider_lock_secs > 0.0).then(|| {
                        format!(
                            "{}m",
                            (self.era5.futures_warehouse.insider_lock_secs / 60.0).ceil() as u64
                        )
                    }),
                    enabled: self.era5.executive_energy >= 35.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-35 执行力".to_string()),
                },
            ];
            if e5_tabs.iter().any(|t| t == "diplomacy_museum") {
                quick_actions.push(QuickActionItemDto {
                    id: "e5_spy_lightning".to_string(),
                    label: "特工闪电".to_string(),
                    badge: (!self.era5.cabinet_diplomacy.active_spy_missions.is_empty())
                        .then(|| self.era5.cabinet_diplomacy.active_spy_missions.len().to_string()),
                    enabled: self.era5.executive_energy >= 30.0
                        && !self.era5.cabinet_diplomacy.active_spy_missions.is_empty(),
                    priority: Some("normal".to_string()),
                    sub_label: Some("-30 执行力".to_string()),
                });
            }
            if e5_tabs.iter().any(|t| t == "frontier") {
                let fp = self.era5.voyage_frontier.pending_frontier_pounds;
                quick_actions.push(QuickActionItemDto {
                    id: "e5_collect_frontier".to_string(),
                    label: "领边疆战利".to_string(),
                    badge: (fp > 0.0).then(|| BigNumber::from_f64(fp).format_short()),
                    enabled: fp > 0.0,
                    priority: Some(if fp > 0.0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("第 {} 关", self.era5.voyage_frontier.max_stage_cleared)),
                });
            }
            if e5_tabs.iter().any(|t| t == "wonders") {
                quick_actions.push(QuickActionItemDto {
                    id: "e5_wonder_rush".to_string(),
                    label: "奇观督办".to_string(),
                    badge: (self.era5.wonders.rush_buff_secs > 0.0).then(|| {
                        format!("{}m", (self.era5.wonders.rush_buff_secs / 60.0).ceil() as u64)
                    }),
                    enabled: self.era5.executive_energy >= 40.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-40 执行力".to_string()),
                });
            }
        } else if self.era3.unlocked {
            let w_panel = self.era3_wilderness_panel();
            let m_panel = self.era3_metallurgy_panel();
            let s_panel = self.era3_shipping_panel();
            let pending_outputs = w_panel.total_pending_goods
                + m_panel.pending_goods_count
                + s_panel.pending_fish_count;
            let mkt_panel = self.era3_market_panel();
            let loot_coins = self.era3.militia.pending_loot_coins.round() as u64;
            quick_actions = vec![
                QuickActionItemDto {
                    id: "e3_collect_all".to_string(),
                    label: "一键收矿/作坊".to_string(),
                    badge: (pending_outputs > 0).then(|| pending_outputs.to_string()),
                    enabled: pending_outputs > 0,
                    priority: Some(if pending_outputs > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_outputs} 件待收")),
                },
                QuickActionItemDto {
                    id: "e3_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (mkt_panel.overflow_sell_town_coins > 0.0)
                        .then(|| BigNumber::from_f64(mkt_panel.overflow_sell_town_coins).format_short()),
                    enabled: mkt_panel.overflow_sell_town_coins > 0.0,
                    priority: Some(if mkt_panel.overflow_sell_town_coins > 0.0 && pending_outputs == 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
            ];
            if e3_tabs.iter().any(|t| t == "metallurgy") {
                quick_actions.push(QuickActionItemDto {
                    id: "e3_overdrive".to_string(),
                    label: "全村大干".to_string(),
                    badge: (self.era3.village_overdrive_secs > 0.0)
                        .then(|| format!("{}m", (self.era3.village_overdrive_secs / 60.0).ceil() as u64)),
                    enabled: self.era3.collective_flow_energy >= 30.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-30 干劲".to_string()),
                });
            }
            if e3_tabs.iter().any(|t| t == "shipping") {
                quick_actions.push(QuickActionItemDto {
                    id: "e3_open_box".to_string(),
                    label: "开游商盲盒".to_string(),
                    badge: None,
                    enabled: self.era3.secondary_gates().merchant_tier >= 1
                        && self.era3.town_coins.to_f64_clamped() >= 500.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("500 通宝".to_string()),
                });
            }
            if e3_tabs.iter().any(|t| t == "militia") {
                quick_actions.push(QuickActionItemDto {
                    id: "e3_claim_loot".to_string(),
                    label: "领清剿战利".to_string(),
                    badge: (loot_coins > 0).then(|| BigNumber::from_f64(loot_coins as f64).format_short()),
                    enabled: loot_coins > 0 || self.era3.militia.pending_loot_fragments > 0,
                    priority: Some(if loot_coins > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("第 {} 关", self.era3.militia.max_stage_cleared)),
                });
            }
            if self.offline_flux_secs >= 60.0 {
                let mins = (self.offline_flux_secs / 60.0).floor() as u64;
                quick_actions.push(QuickActionItemDto {
                    id: "consume_flux".to_string(),
                    label: "沙漏加速".to_string(),
                    badge: Some(format!("{mins}m")),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some("推进 5m".to_string()),
                });
            }
        } else if self.era2.unlocked {
            let wh_panel = self.era2_warehouse_panel();
            let pending_barns: u64 = self
                .era2
                .livestock
                .barns
                .iter()
                .map(|b| b.ready_count)
                .sum();
            let ready_cellar = self
                .era2
                .cellar
                .slots
                .iter()
                .filter(|s| {
                    s.recipe_id.is_some()
                        && aging_tier_for_secs(s.elapsed_secs).0 >= s.target_tier
                })
                .count();
            quick_actions = vec![
                QuickActionItemDto {
                    id: "e2_harvest_barns".to_string(),
                    label: "收牧/工坊".to_string(),
                    badge: (pending_barns > 0).then(|| pending_barns.to_string()),
                    enabled: pending_barns > 0,
                    priority: Some(if pending_barns > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_barns} 轮待收")),
                },
                QuickActionItemDto {
                    id: "e2_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (wh_panel.overflow_sell_silver > 0)
                        .then(|| BigNumber::from_f64(wh_panel.overflow_sell_silver as f64).format_short()),
                    enabled: wh_panel.overflow_sell_silver > 0,
                    priority: Some(if wh_panel.overflow_sell_silver > 0 && pending_barns == 0 && ready_cellar == 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
            ];
            if e2_tabs.iter().any(|t| t == "workshops") {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_overdrive".to_string(),
                    label: "工坊超频".to_string(),
                    badge: (self.era2.workshop_overdrive_secs > 0.0)
                        .then(|| format!("{}m", (self.era2.workshop_overdrive_secs / 60.0).ceil() as u64)),
                    enabled: self.era2.craftsmanship_energy >= 25.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-25 匠心".to_string()),
                });
            }
            if e2_tabs.iter().any(|t| t == "cellar") {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_uncork_cellar".to_string(),
                    label: "酒窖出窖".to_string(),
                    badge: (ready_cellar > 0).then(|| ready_cellar.to_string()),
                    enabled: ready_cellar > 0,
                    priority: Some(if ready_cellar > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{ready_cellar} 桶就绪")),
                });
            }
            if e2_tabs.iter().any(|t| t == "commerce") && self.era2.commerce.salon_ready {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_salon".to_string(),
                    label: "品鉴沙龙".to_string(),
                    badge: Some("可开".to_string()),
                    enabled: true,
                    priority: Some("primary".to_string()),
                    sub_label: Some("沙龙就绪".to_string()),
                });
            }
            if e2_tabs.iter().any(|t| t == "commerce") && self.era2.commerce.auction_ready {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_auction".to_string(),
                    label: "私密拍卖".to_string(),
                    badge: Some("可拍".to_string()),
                    enabled: true,
                    priority: Some("primary".to_string()),
                    sub_label: Some("可开拍".to_string()),
                });
            }
            if self.offline_flux_secs >= 60.0 {
                let mins = (self.offline_flux_secs / 60.0).floor() as u64;
                quick_actions.push(QuickActionItemDto {
                    id: "consume_flux".to_string(),
                    label: "沙漏加速".to_string(),
                    badge: Some(format!("{mins}m")),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some(format!("推进 5m ({mins}m)")),
                });
            }
        }

        let unlocked_tabs = self.era1_unlocked_tabs();
        let era1_unlock_roadmap = self.era1_unlock_roadmap();
        let tab_unlock_hint = era1_unlock_roadmap
            .iter()
            .find(|item| !item.unlocked)
            .map(|item| {
                let conds: Vec<String> = item
                    .conditions
                    .iter()
                    .map(|c| {
                        let mark = if c.met { "✓" } else { "✗" };
                        format!("{} {}", c.label, mark)
                    })
                    .collect();
                format!("需{} 解锁「{}」", conds.join(" · "), item.tab_name)
            });
        let next_unlock_hint = tab_unlock_hint.or(next_unlock_hint);

        let has_supply = self.has_morale_supply();
        DrawerQuickDto {
            hud,
            recent_events: self.events.iter().take(5).cloned().collect(),
            auto_replant: self.auto_replant,
            boss_hidden: self.boss_hidden,
            offline_flux_secs: self.offline_flux_secs.round() as u64,
            last_offline_report: self.last_offline_report.clone(),
            quick_actions,
            next_unlock_hint,
            unlocked_tabs,
            workforce: self.workforce.to_overview(has_supply),
            tool_enchant_secs: self.tool_enchant_secs.ceil() as u32,
            breeding_catalyst_active: self.breeding_catalyst_active,
            era1_unlock_roadmap,
            era2_unlocked_tabs: e2_tabs,
            era2_next_unlock_hint: e2_next_hint,
            era2_unlock_roadmap: self.era2.unlock_roadmap(),
            era3_unlocked_tabs: e3_tabs,
            era3_next_unlock_hint: e3_next_hint,
            era3_unlock_roadmap: self.era3.unlock_roadmap(),
            era4_unlocked_tabs: self.era4.unlocked_tabs(),
            era4_next_unlock_hint: self.era4.next_unlock_hint(),
            era4_unlock_roadmap: self.era4.unlock_roadmap(),
            era5_unlocked_tabs: self.era5.unlocked_tabs(),
            era5_next_unlock_hint: self.era5.next_unlock_hint(),
            era5_unlock_roadmap: self.era5.unlock_roadmap(),
            era6_unlocked_tabs: self.era6.unlocked_tabs(),
            era6_next_unlock_hint: self.era6.next_unlock_hint(),
            era6_unlock_roadmap: self.era6.unlock_roadmap(),
        }
    }

    pub fn farming_panel(&self) -> FarmingPanelDto {
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let tend_cap = self.farm_tend_capacity();
        let plots: Vec<PlotViewDto> = self
            .plots
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                let crop = find_crop(&self.crops, &p.crop_id);
                let (crop_name, category, grow_secs) = crop
                    .map(|c| (c.name.clone(), c.category, c.grow_secs))
                    .unwrap_or_else(|| (p.crop_id.clone(), CropCategory::Grain, 30.0));
                let progress_pct = ((p.progress_secs / grow_secs) * 100.0).clamp(0.0, 100.0) as u8;
                PlotViewDto {
                    plot_id: p.plot_id,
                    crop_id: p.crop_id.clone(),
                    crop_name,
                    category,
                    progress_pct,
                    ready_count: p.ready_count,
                    fertility_pct: p.fertility.round() as u8,
                    moisture_pct: p.moisture.round() as u8,
                    ph: (p.ph * 10.0).round() / 10.0,
                    microbe_pct: p.microbe.round() as u8,
                    rotation_streak: p.rotation_streak,
                    terrain: p.terrain,
                    terrain_label: p.terrain.label().to_string(),
                    terrain_desc: p.terrain.desc().to_string(),
                    land_tier: p.land_tier,
                    land_tier_label: land_tier_label(p.land_tier).to_string(),
                    upgrade_cost: land_tier_upgrade_cost(p.land_tier),
                    intercrop: p.intercrop,
                    intercrop_label: p.intercrop.label().to_string(),
                    tended: idx < tend_cap,
                }
            })
            .collect();
        let catalog = self
            .crops
            .iter()
            .map(|c| CropCatalogItemDto {
                id: c.id.clone(),
                name: c.name.clone(),
                category: c.category,
                category_label: c.category.label().to_string(),
                grow_secs: c.grow_secs,
                base_yield: c.base_yield,
                base_price: c.base_price,
                asset_key: c.asset_key.clone(),
            })
            .collect();

        let next_irr = irrigation_upgrade_spec(self.irrigation_tier);
        let next_plot_id = (self.plots.len() + 1) as u32;
        let can_more = self.plots.len() < MAX_PLOTS;
        let reclaim_gate = self.reclaim_gate_for(next_plot_id);
        let reclaim_gate_met = self.is_gate_met(&reclaim_gate);
        let reclaim_active = self.reclaim_queue.active.as_ref().map(|r| {
            let pct = ((r.elapsed_secs / r.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8;
            let rem = (r.duration_secs - r.elapsed_secs).max(0.0).ceil() as u32;
            ReclaimViewDto {
                target_plot_id: r.target_plot_id,
                progress_pct: pct,
                remaining_secs: rem,
            }
        });

        FarmingPanelDto {
            solar_term: term.name.clone(),
            season: term.season.clone(),
            solar_effect: term.effect_desc.clone(),
            unlock_cost: next_plot_unlock_cost(self.plots.len()),
            can_unlock_more: can_more,
            max_plots: MAX_PLOTS,
            irrigation_tier: self.irrigation_tier,
            irrigation_label: irrigation_tier_label(self.irrigation_tier).to_string(),
            next_irrigation_cost: next_irr.map(|(c, _, _)| c),
            next_irrigation_desc: next_irr.map(|(_, _, d)| d.to_string()),
            reclaim_active,
            reclaim_next_duration_secs: can_more
                .then(|| reclaim_plot_spec(next_plot_id).1.round() as u32),
            reclaim_gate_desc: can_more.then(|| reclaim_gate.describe()),
            reclaim_gate_met,
            weather: self.weather.to_view(),
            tended_plots_count: tend_cap.min(plots.len()),
            tend_capacity: tend_cap,
            auto_harvest_secs_per_plot: (self.auto_harvest_secs_per_plot() * 100.0).round() / 100.0,
            plots,
            catalog,
        }
    }

    pub fn ecology_panel(&self) -> EcologyPanelDto {
        let insects = self
            .insects
            .iter()
            .map(|ins| InsectViewDto {
                id: ins.id.clone(),
                name: ins.name.clone(),
                rarity_label: ins.rarity.label().to_string(),
                desc: ins.desc.clone(),
                discovered: self.ecology.discovered_insects.contains(&ins.id),
            })
            .collect();

        EcologyPanelDto {
            discovered_count: self.ecology.discovered_insects.len(),
            total_count: self.insects.len(),
            total_found: self.ecology.total_insects_found,
            bonus_mult_pct: (self.ecology.bonus_multiplier() * 100.0).round() as u32,
            rice_fish_harvests: self.ecology.rice_fish_harvests,
            understory_mushroom_harvests: self.ecology.understory_mushroom_harvests,
            trap_lamp_built: self.ecology.trap_lamp_built,
            trap_cost: INSECT_TRAP_COST,
            aura_slots: self.ecology.aura_slots.to_vec(),
            aura_bonus_pct: (self.ecology.aura_bonus_multiplier() * 100.0).round() as u32,
            insects,
        }
    }

    pub fn fishing_panel(&self) -> FishingPanelDto {
        let active_cast_secs = self
            .spots
            .iter()
            .find(|s| s.id == self.fishing.active_spot_id)
            .map(|s| s.cast_secs)
            .unwrap_or(25.0);
        let cast_progress_pct =
            ((self.fishing.cast_progress_secs / active_cast_secs) * 100.0).clamp(0.0, 100.0) as u8;
        let spots = self
            .spots
            .iter()
            .map(|s| FishingSpotViewDto {
                id: s.id.clone(),
                name: s.name.clone(),
                unlock_cost: s.unlock_cost,
                cast_secs: s.cast_secs,
                unlocked: self.fishing.unlocked_spots.contains(&s.id),
                active: self.fishing.active_spot_id == s.id,
            })
            .collect();

        let active_bait_name = self
            .fishing
            .active_bait_id
            .as_ref()
            .and_then(|bid| self.baits.iter().find(|b| &b.id == bid))
            .map(|b| b.name.clone());
        let baits = self
            .baits
            .iter()
            .map(|b| BaitViewDto {
                id: b.id.clone(),
                name: b.name.clone(),
                cost: b.cost,
                desc: b.desc.clone(),
                active: self.fishing.active_bait_id.as_deref() == Some(b.id.as_str())
                    && self.fishing.bait_remaining_secs > 0.0,
            })
            .collect();

        FishingPanelDto {
            active_spot_id: self.fishing.active_spot_id.clone(),
            cast_progress_pct,
            bottle_count: self.fishing.bottle_count,
            total_catches: self.fishing.total_catches,
            discovered_count: self.fishing.discovered_fish.len(),
            total_fish_count: self.fish.len(),
            active_bait_name,
            bait_remaining_secs: self.fishing.bait_remaining_secs.max(0.0).ceil() as u32,
            journal_fragments: self.fishing.journal_fragments,
            journal_chapters: self.fishing.journal_chapters(),
            journal_mult_pct: (self.fishing.journal_multiplier() * 100.0).round() as u32,
            spots,
            baits,
        }
    }

    pub fn foraging_panel(&self) -> ForagingPanelDto {
        let active_secs = self
            .forage_zones
            .iter()
            .find(|z| z.id == self.foraging.active_zone_id)
            .map(|z| z.forage_secs)
            .unwrap_or(35.0);
        let progress_pct =
            ((self.foraging.progress_secs / active_secs) * 100.0).clamp(0.0, 100.0) as u8;
        let zones = self
            .forage_zones
            .iter()
            .map(|z| ForageZoneViewDto {
                id: z.id.clone(),
                name: z.name.clone(),
                unlock_cost: z.unlock_cost,
                forage_secs: z.forage_secs,
                desc: z.desc.clone(),
                unlocked: self.foraging.unlocked_zones.contains(&z.id),
                active: self.foraging.active_zone_id == z.id,
            })
            .collect();

        ForagingPanelDto {
            active_zone_id: self.foraging.active_zone_id.clone(),
            progress_pct,
            total_forages: self.foraging.total_forages,
            discovered_count: self.foraging.discovered_items.len(),
            total_item_count: self.forage_items.len(),
            zones,
        }
    }

    pub fn companions_panel(&self) -> CompanionsPanelDto {
        let companions = self
            .companion_defs
            .iter()
            .map(|def| {
                let prog = self
                    .companions_state
                    .companions
                    .iter()
                    .find(|c| c.id == def.id);
                let (unlocked, level, fetch_progress_secs, total_fetches) = prog
                    .map(|p| (p.unlocked, p.level, p.fetch_progress_secs, p.total_fetches))
                    .unwrap_or((false, 1, 0.0, 0));
                let pct = ((fetch_progress_secs / def.fetch_interval_secs) * 100.0)
                    .clamp(0.0, 100.0) as u8;
                CompanionViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    role: def.role.clone(),
                    desc: def.desc.clone(),
                    unlocked,
                    unlock_cost: def.unlock_cost,
                    level,
                    max_level: MAX_COMPANION_LEVEL,
                    feed_cost: companion_feed_cost(level),
                    fetch_progress_pct: pct,
                    total_fetches,
                }
            })
            .collect();

        let weather_forecast = if self.companions_state.is_pigeon_unlocked() {
            Some(format!(
                "黑羽预报：下一轮气象预计为「{}」",
                self.events_state.guess.hint_weather.name()
            ))
        } else {
            None
        };

        CompanionsPanelDto {
            farming_bonus_pct: (self.companions_state.farming_multiplier() * 100.0).round() as u32,
            fishing_bonus_pct: (self.companions_state.fishing_multiplier() * 100.0).round() as u32,
            foraging_bonus_pct: (self.companions_state.foraging_multiplier() * 100.0).round() as u32,
            weather_forecast,
            companions,
        }
    }

    pub fn craft_panel(&self) -> CraftPanelDto {
        let tools_list = self
            .tool_defs
            .iter()
            .map(|def| {
                let prog = self.tools.tools.iter().find(|t| t.id == def.id);
                let (tier, sharpness, affix_ids, locked_affixes) = prog
                    .map(|p| {
                        (
                            p.tier,
                            p.sharpness,
                            p.affixes.clone(),
                            p.locked_affixes.clone(),
                        )
                    })
                    .unwrap_or((0, 80.0, Vec::new(), Vec::new()));
                let affix_names = affix_ids
                    .iter()
                    .filter_map(|aid| self.affixes.iter().find(|a| &a.id == aid))
                    .map(|a| format!("{} ({})", a.name, a.desc))
                    .collect();
                let forge_dur = tool_upgrade_cost(tier)
                    .map(|_| tool_forge_duration_secs(tier).round() as u32);
                ToolViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    desc: def.desc.clone(),
                    tier,
                    tier_label: tool_tier_label(tier).to_string(),
                    upgrade_cost: tool_upgrade_cost(tier),
                    forge_duration_secs: forge_dur,
                    reforge_cost: tool_reforge_cost(tier),
                    sharpness_pct: sharpness.round() as u8,
                    affix_ids,
                    affix_names,
                    locked_affixes,
                    affix_slots: tool_affix_slots(tier),
                }
            })
            .collect();

        let active_forge = self.tools.active_forge.as_ref().map(|f| {
            let tool_name = self
                .tool_defs
                .iter()
                .find(|d| d.id == f.tool_id)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| f.tool_id.clone());
            let pct = ((f.elapsed_secs / f.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8;
            let rem = (f.duration_secs - f.elapsed_secs).max(0.0).ceil() as u32;
            ForgeViewDto {
                tool_id: f.tool_id.clone(),
                tool_name,
                target_tier: f.target_tier,
                progress_pct: pct,
                remaining_secs: rem,
            }
        });

        let tools_dto = ToolsPanelDto {
            farming_bonus_pct: (self.tools.farming_multiplier(&self.affixes) * 100.0).round()
                as u32,
            fishing_bonus_pct: (self.tools.fishing_multiplier(&self.affixes) * 100.0).round()
                as u32,
            foraging_bonus_pct: (self.tools.foraging_multiplier(&self.affixes) * 100.0).round()
                as u32,
            active_forge,
            tools: tools_list,
        };

        let grid_bonus = evaluate_grid(&self.totem_grid, &self.totem_defs);
        let totems = self
            .totem_defs
            .iter()
            .map(|t| TotemDefViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                unlock_cost: t.unlock_cost,
                desc: t.desc.clone(),
                unlocked: self.totem_grid.unlocked_totems.contains(&t.id),
            })
            .collect();
        let slots = (0..9usize)
            .map(|idx| {
                let tid = self.totem_grid.grid[idx].clone();
                let tname = tid
                    .as_ref()
                    .and_then(|id| self.totem_defs.iter().find(|d| &d.id == id))
                    .map(|d| d.name.clone());
                TotemSlotViewDto {
                    slot: idx as u8,
                    totem_id: tid,
                    totem_name: tname,
                }
            })
            .collect();
        let totem_grid_dto = TotemGridPanelDto {
            farming_bonus_pct: (grid_bonus.farming_mult * 100.0).round() as u32,
            synergy_pairs: grid_bonus.synergy_pairs,
            bagua_resonance: grid_bonus.bagua_resonance,
            totems,
            slots,
        };

        let active_tea_name = if self.tea.remaining_secs > 0.0 {
            self.tea
                .active_tea_id
                .as_ref()
                .and_then(|tid| self.tea_defs.iter().find(|t| &t.id == tid))
                .map(|t| t.name.clone())
        } else {
            None
        };
        let second_tea_name = if self.tea.second_remaining_secs > 0.0 {
            self.tea
                .second_tea_id
                .as_ref()
                .and_then(|tid| self.tea_defs.iter().find(|t| &t.id == tid))
                .map(|t| t.name.clone())
        } else {
            None
        };
        let (drying_tea_name, drying_progress_pct) = if let Some(dry) = &self.tea.drying {
            let name = self
                .tea_defs
                .iter()
                .find(|t| t.id == dry.tea_id)
                .map(|t| t.name.clone());
            let pct = ((dry.elapsed_secs / dry.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8;
            (name, pct)
        } else {
            (None, 0)
        };
        let teas = self
            .tea_defs
            .iter()
            .map(|t| TeaItemViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                cost: t.cost,
                duration_mins: (t.duration_secs / 60.0).round() as u32,
                desc: t.desc.clone(),
                active: (self.tea.active_tea_id.as_deref() == Some(t.id.as_str())
                    && self.tea.remaining_secs > 0.0)
                    || (self.tea.second_tea_id.as_deref() == Some(t.id.as_str())
                        && self.tea.second_remaining_secs > 0.0),
                discovered: self.tea.discovered_teas.contains(&t.id),
                dried_count: self.tea.dried_stock.get(&t.id).copied().unwrap_or(0),
            })
            .collect();
        let tea_dto = TeaPanelDto {
            active_tea_name,
            remaining_secs: self.tea.remaining_secs.max(0.0).ceil() as u32,
            second_tea_name,
            second_remaining_secs: self.tea.second_remaining_secs.max(0.0).ceil() as u32,
            auto_refill: self.tea.auto_refill,
            drying_tea_name,
            drying_progress_pct,
            total_brewed: self.tea.total_brewed,
            discovered_count: self.tea.discovered_teas.len(),
            total_count: self.tea_defs.len(),
            teas,
        };

        CraftPanelDto {
            tools: tools_dto,
            totem_grid: totem_grid_dto,
            tea: tea_dto,
        }
    }

    pub fn wonder_panel(&self) -> WonderPanelDto {
        let (active_parent_a, active_parent_b, progress_pct, ready_to_claim) =
            match &self.genetics.active {
                Some(a) => {
                    let pct = ((a.progress_secs / a.duration_secs) * 100.0).clamp(0.0, 100.0) as u8;
                    (
                        Some(a.parent_a.clone()),
                        Some(a.parent_b.clone()),
                        pct,
                        a.progress_secs >= a.duration_secs,
                    )
                }
                None => (None, None, 0, false),
            };
        let genes = self
            .genes
            .iter()
            .map(|g| GeneViewDto {
                id: g.id.clone(),
                name: g.name.clone(),
                desc: g.desc.clone(),
                unlocked: self.genetics.unlocked_genes.contains(&g.id),
            })
            .collect();
        let genetics_dto = GeneticsPanelDto {
            active_parent_a,
            active_parent_b,
            progress_pct,
            ready_to_claim,
            unlocked_count: self.genetics.unlocked_genes.len(),
            total_count: self.genes.len(),
            bonus_mult_pct: (self.genetics.bonus_multiplier() * 100.0).round() as u32,
            total_breeds: self.genetics.total_breeds,
            grafts: self.genetics.grafts.clone(),
            graft_cost: GRAFT_COST,
            max_grafts: MAX_GRAFTS,
            genes,
        };

        let events_dto = EventsPanelDto {
            pending_traveler: self.events_state.pending_traveler.clone(),
            travelers_hosted: self.events_state.travelers_hosted,
            next_traveler_secs: self.events_state.traveler_cooldown_secs.max(0.0).ceil() as u32,
            current_proverb: self.events_state.guess.current_proverb.clone(),
            guessed_weather_name: self
                .events_state
                .guess
                .guessed_weather
                .map(|w| w.name().to_string()),
            wins: self.events_state.guess.wins,
            streak: self.events_state.guess.streak,
            total_guesses: self.events_state.guess.total_guesses,
        };

        WonderPanelDto {
            genetics: genetics_dto,
            bonsai: self.bonsai.to_panel(),
            events: events_dto,
        }
    }

    pub fn progression_panel(&self) -> ProgressionPanelDto {
        let tasks = self
            .active_tasks
            .iter()
            .map(|t| TaskViewDto {
                task_id: t.task_id.clone(),
                title: t.title.clone(),
                progress: t.progress,
                target: t.target,
                reward_coins: t.reward_coins,
                claimable: t.progress >= t.target,
            })
            .collect();
        let techs = self
            .techs
            .iter()
            .map(|t| TechViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                branch: t.branch.clone(),
                cost: t.cost,
                desc: t.desc.clone(),
                unlocked: self.unlocked_techs.contains(&t.id),
                prereq_id: t.prereq_id.clone(),
                prereq_name: t.prereq_id.as_ref().and_then(|pid| {
                    self.techs.iter().find(|p| &p.id == pid).map(|p| p.name.clone())
                }),
            })
            .collect();

        ProgressionPanelDto {
            mastery_global_level: self.mastery.global_level(),
            mastery_global_mult_pct: (self.mastery.global_multiplier() * 100.0).round() as u32,
            unlocked_tech_count: self.unlocked_techs.len(),
            total_tech_count: self.techs.len(),
            tasks,
            techs,
        }
    }

    pub fn inventory_panel(&self) -> InventoryPanelDto {
        let mastery_mult = self.mastery.global_multiplier();
        let sat_active = self.market_saturation_active();
        let mut items: Vec<InventoryItemViewDto> = self
            .inventory
            .items
            .iter()
            .filter_map(|(item_id, entry)| {
                if entry.quantity == 0 && !entry.locked {
                    return None;
                }
                let (name, category, base_unit_price) = self.resolve_item_meta(item_id)?;
                let sat_mult = self.inventory.saturation_multiplier(item_id, sat_active);
                let unit_price = (base_unit_price * sat_mult * mastery_mult * 10.0).round() / 10.0;
                let total_value =
                    ((entry.quantity as f64) * base_unit_price * sat_mult * mastery_mult).round()
                        as u64;
                let price_mult_pct = (sat_mult * 100.0).round() as u32;
                Some(InventoryItemViewDto {
                    item_id: item_id.clone(),
                    name,
                    category,
                    category_label: category.label().to_string(),
                    quantity: entry.quantity,
                    unit_price,
                    total_value,
                    locked: entry.locked,
                    price_mult_pct,
                    sluggish: sat_mult < 0.50,
                })
            })
            .collect();
        items.sort_by(|a, b| b.total_value.cmp(&a.total_value).then(a.item_id.cmp(&b.item_id)));
        let (_, total_val) = self.warehouse_total_value();

        let seeds: Vec<SeedStockViewDto> = self
            .crops
            .iter()
            .map(|c| SeedStockViewDto {
                crop_id: c.id.clone(),
                name: c.name.clone(),
                count: self.inventory.seed_count(&c.id),
                buy_cost_per_seed: if c.id == "radish" {
                    0
                } else {
                    (c.base_price * 2.0).max(5.0).round() as u64
                },
                is_perennial: c.category == CropCategory::Perennial,
            })
            .collect();

        InventoryPanelDto {
            used_count: self.inventory.used_count(),
            capacity: self.inventory.capacity,
            upgrade_level: self.inventory.upgrade_level,
            upgrade_cost: self.inventory.upgrade_cost(),
            auto_sell: self.inventory.auto_sell,
            total_value_display: BigNumber::from_f64(total_val).format_short(),
            saturation_active: sat_active,
            sapling_stock: self.inventory.sapling_stock,
            sapling_restock_secs: self.inventory.sapling_restock_secs.ceil() as u32,
            seeds,
            items,
        }
    }

    pub fn tasks_panel(&self) -> TasksPanelDto {
        let tasks: Vec<TaskViewDto> = self
            .active_tasks
            .iter()
            .map(|t| TaskViewDto {
                task_id: t.task_id.clone(),
                title: t.title.clone(),
                progress: t.progress,
                target: t.target,
                reward_coins: t.reward_coins,
                claimable: t.progress >= t.target,
            })
            .collect();
        let claimable_count = tasks.iter().filter(|t| t.claimable).count();
        let mut seen_unclaimed_metrics: Vec<MilestoneMetric> = Vec::new();
        let milestones: Vec<MilestoneViewDto> = self
            .milestones
            .iter()
            .filter_map(|m| {
                let prog = self.milestone_progress(m.metric);
                let claimed = self.claimed_milestones.contains(&m.id);
                if !claimed {
                    if seen_unclaimed_metrics.contains(&m.metric) {
                        return None;
                    }
                    seen_unclaimed_metrics.push(m.metric);
                }
                Some(MilestoneViewDto {
                    id: m.id.clone(),
                    title: m.title.clone(),
                    progress: prog.min(m.target),
                    target: m.target,
                    reward_coins: m.reward_coins,
                    claimable: !claimed && prog >= m.target,
                    claimed,
                })
            })
            .collect();
        let claimable_milestones = milestones.iter().filter(|m| m.claimable).count();

        TasksPanelDto {
            tasks,
            completed_count: self.completed_tasks,
            claimable_count,
            mastery_global_level: self.mastery.global_level(),
            mastery_global_mult_pct: (self.mastery.global_multiplier() * 100.0).round() as u32,
            milestones,
            claimable_milestones,
            claimed_milestones_count: self.claimed_milestones.len(),
            total_milestones_count: self.milestones.len(),
        }
    }

    pub fn tech_panel(&self) -> TechPanelDto {
        let techs = self
            .techs
            .iter()
            .filter(|t| {
                self.unlocked_techs.contains(&t.id)
                    || t.prereq_id
                        .as_ref()
                        .map(|pid| self.unlocked_techs.contains(pid))
                        .unwrap_or(true)
            })
            .map(|t| TechViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                branch: t.branch.clone(),
                cost: t.cost,
                desc: t.desc.clone(),
                unlocked: self.unlocked_techs.contains(&t.id),
                prereq_id: t.prereq_id.clone(),
                prereq_name: t.prereq_id.as_ref().and_then(|pid| {
                    self.techs.iter().find(|p| &p.id == pid).map(|p| p.name.clone())
                }),
            })
            .collect();
        let inspirations = self
            .inspirations
            .iter()
            .map(|ins| InspirationViewDto {
                id: ins.id.clone(),
                name: ins.name.clone(),
                condition_desc: ins.condition_desc.clone(),
                effect_desc: ins.effect_desc.clone(),
                unlocked: self.unlocked_inspirations.contains(&ins.id),
            })
            .collect();

        TechPanelDto {
            unlocked_tech_count: self.unlocked_techs.len(),
            total_tech_count: self.techs.len(),
            mastery_global_level: self.mastery.global_level(),
            mastery_global_mult_pct: (self.mastery.global_multiplier() * 100.0).round() as u32,
            techs,
            inspirations,
            unlocked_inspirations_count: self.unlocked_inspirations.len(),
        }
    }

    pub fn compendium_endgame_panel(&self) -> CompendiumEndgamePanelDto {
        let categories = vec![
            CompendiumCategoryDto {
                id: "crops".into(),
                name: "作物与果树".into(),
                discovered: self.discovered_crops.len(),
                total: 42,
            },
            CompendiumCategoryDto {
                id: "fish".into(),
                name: "鱼类与水底奇物".into(),
                discovered: self.fishing.discovered_fish.len(),
                total: 64,
            },
            CompendiumCategoryDto {
                id: "forage".into(),
                name: "荒野山货与草药".into(),
                discovered: self.foraging.discovered_items.len(),
                total: 54,
            },
            CompendiumCategoryDto {
                id: "insects".into(),
                name: "田间昆虫".into(),
                discovered: self.ecology.discovered_insects.len(),
                total: 40,
            },
            CompendiumCategoryDto {
                id: "teas".into(),
                name: "田园茶饮".into(),
                discovered: self.tea.discovered_teas.len(),
                total: 16,
            },
            CompendiumCategoryDto {
                id: "genes".into(),
                name: "作物杂交基因".into(),
                discovered: self.genetics.unlocked_genes.len(),
                total: 24,
            },
            CompendiumCategoryDto {
                id: "journal".into(),
                name: "《荒野手记》残片".into(),
                discovered: self.fishing.journal_fragments as usize,
                total: 24,
            },
        ];
        let discovered_total: usize = categories.iter().map(|c| c.discovered).sum();
        let total_entries: usize = categories.iter().map(|c| c.total).sum();
        let discovered_set = self.compendium_discovered_set();
        let candidates = self.compendium_candidates();
        let mut hinted_total = 0usize;
        let entries: Vec<CompendiumEntryViewDto> = candidates
            .into_iter()
            .map(|(id, category, entry_name, hint_text)| {
                let category_label = match category.as_str() {
                    "crop" => "作物果树",
                    "fish" => "鱼类奇物",
                    "forage" => "山货草药",
                    "insect" => "田间昆虫",
                    _ => "田园茶饮",
                }
                .to_string();
                let state = if discovered_set.contains(&id) {
                    CompendiumEntryState::Discovered
                } else if self.compendium_state.hinted_entries.contains(&id) {
                    hinted_total += 1;
                    CompendiumEntryState::Hinted
                } else {
                    CompendiumEntryState::Fog
                };
                let display_name = match state {
                    CompendiumEntryState::Fog => "？？？".to_string(),
                    CompendiumEntryState::Hinted | CompendiumEntryState::Discovered => entry_name,
                };
                let visible_hint = match state {
                    CompendiumEntryState::Fog => "使用对应线索道具可揭示解锁条件".to_string(),
                    CompendiumEntryState::Hinted | CompendiumEntryState::Discovered => hint_text,
                };
                CompendiumEntryViewDto {
                    id,
                    category,
                    category_label,
                    state,
                    display_name,
                    hint_text: visible_hint,
                }
            })
            .collect();
        let clues = default_clue_defs()
            .into_iter()
            .map(|d| ClueItemViewDto {
                count: self.compendium_state.clue_count(&d.id),
                id: d.id,
                name: d.name,
                source_desc: d.source_desc,
            })
            .collect();
        let compendium = CompendiumPanelDto {
            discovered_total,
            hinted_total,
            total_entries,
            bonus_mult_pct: (compendium_bonus_multiplier(discovered_total) * 100.0).round() as u32,
            categories,
            clues,
            entries,
        };

        let coin_val = self
            .resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero)
            .to_f64_clamped() as usize;
        let requirements = vec![
            FestivalRequirementDto {
                label: "开垦地块数".into(),
                current: self.plots.len(),
                target: FESTIVAL_REQUIRED_PLOTS,
                met: self.plots.len() >= FESTIVAL_REQUIRED_PLOTS,
            },
            FestivalRequirementDto {
                label: "已研发科技数".into(),
                current: self.unlocked_techs.len(),
                target: FESTIVAL_REQUIRED_TECHS,
                met: self.unlocked_techs.len() >= FESTIVAL_REQUIRED_TECHS,
            },
            FestivalRequirementDto {
                label: "手账图鉴收集数".into(),
                current: discovered_total,
                target: FESTIVAL_REQUIRED_COMPENDIUM,
                met: discovered_total >= FESTIVAL_REQUIRED_COMPENDIUM,
            },
            FestivalRequirementDto {
                label: "庆典筹备铜钱".into(),
                current: coin_val,
                target: FESTIVAL_COIN_COST as usize,
                met: coin_val >= FESTIVAL_COIN_COST as usize,
            },
        ];
        let can_complete_festival =
            !self.endgame.festival_completed && requirements.iter().all(|r| r.met);

        let endgame = EndgamePanelDto {
            festival_completed: self.endgame.festival_completed,
            can_complete_festival,
            farm_manager_unlocked: self.endgame.farm_manager_unlocked,
            farm_manager_enabled: self.endgame.farm_manager_enabled,
            era2_ready: self.endgame.era2_ready,
            festival_bonus_pct: if self.endgame.festival_completed { 130 } else { 100 },
            festival_coin_cost: FESTIVAL_COIN_COST,
            requirements,
            era2_inheritance_notes: vec![
                "100% 永久继承：264 项全收集手账与精通等级".into(),
                "100% 永久继承：24 项杂交基因库与 16 种茶饮图鉴".into(),
                "100% 永久继承：精钢农具词条、12 图腾与案头盆景".into(),
                "时代 1 农田、垂钓与采集交由「农田管家」全托管，持续向时代 2 牧场/酒窖输血".into(),
            ],
        };

        CompendiumEndgamePanelDto {
            compendium,
            endgame,
        }
    }

    pub fn era2_overview_panel(&self) -> Era2OverviewPanelDto {
        Era2OverviewPanelDto {
            unlocked: self.era2.unlocked,
            silver_display: self.era2.silver_coins.format_short(),
            silver_raw: self.era2.silver_coins.to_f64_clamped(),
            reputation: self.era2.reputation,
            nobility_title: nobility_title_for_rep(self.era2.reputation).to_string(),
            craftsmanship_energy: self.era2.craftsmanship_energy.floor() as u32,
            craftsmanship_energy_max: MAX_CRAFTSMANSHIP_ENERGY as u32,
            workshop_overdrive_secs: self.era2.workshop_overdrive_secs.ceil() as u32,
            breeding_shiny_catalyst_active: self.era2.breeding_shiny_catalyst_active,
            craft_engrave_charges: self.era2.craft_engrave_charges,
            cellar_warp_count: self.era2.cellar_warp_count,
            workforce: self.era2.workforce_overview(),
            unlocked_tabs: self
                .era2
                .unlocked_tabs_with_compendium(self.era2_compendium_counts().0),
        }
    }

    pub fn era5_overview_panel(&self) -> Era5OverviewPanelDto {
        self.era5.overview_panel()
    }

    pub fn era1_orchard_carbon_units(&self) -> u32 {
        let perennial_plots = self
            .plots
            .iter()
            .filter(|p| {
                find_crop(&self.crops, &p.crop_id)
                    .map(|c| c.category == CropCategory::Perennial)
                    .unwrap_or(false)
            })
            .count() as u32;
        perennial_plots * 5 + self.bonsai.stage * 2
    }

    pub fn era6_overview_panel(&self) -> Era6OverviewPanelDto {
        self.era6.overview_panel()
    }

    pub fn era6_grid_compute_panel(&self) -> Era6GridComputePanelDto {
        self.era6
            .grid_compute_panel(self.era1_orchard_carbon_units())
    }

    pub fn era6_bank_warehouse_panel(
        &self,
        category_filter: Option<&str>,
    ) -> Era6CentralBankWarehousePanelDto {
        self.era6.bank_warehouse_panel(category_filter)
    }

    pub fn era6_farm_university_panel(&self) -> Era6FarmUniversityPanelDto {
        self.era6.farm_university_panel()
    }

    pub fn era6_prestige_timelines_panel(&self) -> Era6PrestigeTimelinesPanelDto {
        self.era6.prestige_timelines_panel()
    }

    pub fn era6_council_expedition_panel(&self) -> Era6CouncilExpeditionPanelDto {
        self.era6.council_expedition_panel()
    }

    pub fn era6_wonders_spark_panel(&self) -> Era6WondersSparkPanelDto {
        self.era6.wonders_spark_panel()
    }

    pub fn era6_tech_panel(&self) -> Era6TechPanelDto {
        self.era6.tech_panel(self.era1_orchard_carbon_units())
    }

    pub fn era6_compendium_panel(&self) -> Era6CompendiumPanelDto {
        self.era6
            .compendium_panel(self.total_game_compendium_count())
    }

    pub fn total_game_compendium_count(&self) -> usize {
        self.discovered_crops.len()
            + self.fishing.discovered_fish.len()
            + self.ecology.discovered_insects.len()
            + self.era2_compendium_counts().0
            + self.era3.progression.discovered_compendium.len()
            + self.era4.progression.discovered_compendium.len()
            + self
                .era5
                .progression
                .compendium_states
                .values()
                .filter(|s| **s == CompendiumEntryState::Discovered)
                .count()
            + self.era6.progression.compendium_counts().0
    }

    /// Tier-2 Prestige【文明纪元重演】with strict whitelist preservation:
    /// Resets Era 1-5 conventional progress + Era 4 Tier-1 prestige;
    /// Permanently preserves 8 wonders, challenge medals, compendiums, genetics/livestock traits,
    /// historical notables, 60-node civilization gene tree, and 24 heirlooms.
    pub fn execute_era6_reincarnation(&mut self, doctrine_id: &str) -> Result<String, String> {
        if !self.era6.unlocked {
            return Err("尚未解锁时代 6，无法执行【文明纪元重演】".to_string());
        }
        let cat = crate::era6::catalog::prestige_challenges_timelines_catalog();
        let doctrine = cat
            .civilization_doctrines
            .iter()
            .find(|d| d.id == doctrine_id)
            .ok_or_else(|| format!("未知文明流派：{doctrine_id}"))?;
        let preview_genes = self.era6.prestige_timelines.preview_genes(
            self.era6.era6_total_credits_earned.to_f64_clamped(),
            self.era6.unlock_metrics.expedition_stage_cleared,
            self.era6.unlock_metrics.completed_total_wonders_count,
        );
        if preview_genes == 0 {
            return Err("当前时代 6 累计信用点尚未达到【文明纪元重演】结算门槛".to_string());
        }

        // 1. Settle genes, challenges, doctrine, and reincarnation count
        self.era6.civilization_genes += preview_genes;
        self.era6.prestige_timelines.total_genes_earned += preview_genes;
        self.era6.prestige_timelines.reincarnation_count += 1;
        let settled_challenges = self.era6.prestige_timelines.settle_active_challenges();
        self.era6.prestige_timelines.speedrun_elapsed_secs = 0.0;
        self.era6.prestige_timelines.speedrun_failed = false;
        self.era6.prestige_timelines.active_doctrine_id = Some(doctrine.id.clone());
        if !self
            .era6
            .prestige_timelines
            .completed_doctrines
            .contains(&doctrine.id)
        {
            self.era6
                .prestige_timelines
                .completed_doctrines
                .push(doctrine.id.clone());
        }

        // 2. Whitelist snapshots from Era 1-5
        let e2_traits = self.era2.livestock.discovered_traits.clone();
        let e2_shinies = self.era2.livestock.discovered_shinies.clone();
        let e2_comp_hint = self.era2.progression.hinted_entries.clone();
        let e3_comp_disc = self.era3.progression.discovered_compendium.clone();
        let e3_comp_hint = self.era3.progression.hinted_compendium.clone();
        let e4_terrain_badges = self.era4.prestige.completed_terrain_badges.clone();
        let e4_notables = self.era4.notables.notables.clone();
        let e4_comp_disc = self.era4.progression.discovered_compendium.clone();
        let e4_comp_hint = self.era4.progression.hinted_compendium.clone();
        let e5_wonders = self.era5.wonders.wonders.clone();
        let e5_notables = self.era5.cabinet_diplomacy.hired_notables.clone();
        let e5_comp_states = self.era5.progression.compendium_states.clone();

        // Whitelist snapshots from Era 6
        let preserved_prestige_timelines = self.era6.prestige_timelines.clone();
        let preserved_genes = self.era6.civilization_genes;
        let preserved_total_wonders = self.era6.unlock_metrics.completed_total_wonders_count;
        let preserved_mid_final_wonders = self.era6.unlock_metrics.completed_mid_final_wonders_count;
        let preserved_mid_wonders = self.era6.unlock_metrics.completed_mid_wonders_count;

        // 3. Reset Era 1-5 conventional progress + Era 4 Tier-1 prestige (genetics, compendium_state, heirlooms, chronicles, lineages remain on GameEngine)
        self.plots = starter_plots();
        self.resources.clear();
        self.resources.insert("coin".to_string(), BigNumber::zero());
        self.resources.insert("wheat".to_string(), BigNumber::zero());
        self.inventory = InventoryState::default();
        self.workforce = WorkforcePool::default();
        self.total_harvests = 0;
        self.completed_tasks = 0;
        self.lifetime_coins_earned = 0.0;
        self.unlocked_techs.clear();
        self.endgame = EndgameState::default();

        self.era2 = Era2State::default();
        self.era2.livestock.discovered_traits = e2_traits;
        self.era2.livestock.discovered_shinies = e2_shinies;
        self.era2.progression.hinted_entries = e2_comp_hint;

        self.era3 = Era3State::default();
        self.era3.progression.discovered_compendium = e3_comp_disc;
        self.era3.progression.hinted_compendium = e3_comp_hint;

        self.era4 = Era4State::default();
        self.era4.prestige.completed_terrain_badges = e4_terrain_badges;
        self.era4.notables.notables = e4_notables;
        self.era4.progression.discovered_compendium = e4_comp_disc;
        self.era4.progression.hinted_compendium = e4_comp_hint;

        self.era5 = Era5State::default();
        self.era5.wonders.wonders = e5_wonders;
        self.era5.cabinet_diplomacy.hired_notables = e5_notables;
        self.era5.progression.compendium_states = e5_comp_states;

        // 4. Reset Era 6 run state & restore Tier-2 whitelist
        self.era6 = Era6State::default();
        self.era6.unlocked = true;
        self.era6.prestige_timelines = preserved_prestige_timelines;
        self.era6.civilization_genes = preserved_genes;
        self.era6.unlock_metrics.completed_total_wonders_count = preserved_total_wonders;
        self.era6.unlock_metrics.completed_mid_final_wonders_count = preserved_mid_final_wonders;
        self.era6.unlock_metrics.completed_mid_wonders_count = preserved_mid_wonders;
        self.era6.add_starting_credits(ERA6_STARTING_CREDITS_CAP);
        let orchard_units = self.era1_orchard_carbon_units();
        self.era6.sync_metrics(orchard_units);

        let challenge_note = if settled_challenges.is_empty() {
            String::new()
        } else {
            format!("，并结算 {} 项挑战星级", settled_challenges.len())
        };
        let msg = format!(
            "完成第 {} 次二层大转生【文明纪元重演】！选择流派「{}」，结算 +{preview_genes} 文明基因{challenge_note}！",
            self.era6.prestige_timelines.reincarnation_count, doctrine.name
        );
        self.push_event(msg.clone(), Some("fx_unlock"));
        push_chronicle(
            &mut self.chronicles,
            ChronicleEntry {
                ts_ms: self.last_tick_ms,
                era: 6,
                tag: "reincarnation".to_string(),
                text: format!(
                    "文明纪元重演第 {} 轮：流派「{}」，结算 +{preview_genes} 文明基因。",
                    self.era6.prestige_timelines.reincarnation_count, doctrine.name
                ),
            },
        );
        Ok(msg)
    }

    pub fn era5_provinces_panel(&self) -> Era5ProvincesPanelDto {
        self.era5.provinces_panel()
    }

    pub fn era5_futures_warehouse_panel(&self) -> Era5FuturesWarehousePanelDto {
        self.era5.futures_warehouse_panel(self.focus_energy)
    }

    pub fn era5_heavy_industry_panel(&self) -> Era5HeavyIndustryPanelDto {
        self.era5.heavy_industry_panel()
    }

    pub fn era5_museum_counts(&self) -> CrossEraMuseumCounts {
        CrossEraMuseumCounts {
            era1_fish_count: self.fishing.discovered_fish.len(),
            era1_insect_count: self.ecology.discovered_insects.len(),
            era2_vintage_count: self.era2.cellar.legendary_uncorked as usize,
            era3_relics_count: self.era3.research.repaired_relics.len(),
            era4_luxury_count: self.era4.print_luxury.total_luxury_crafted as usize,
            era5_voyage_count: self.era5.voyage_frontier.discovered_islands.len(),
            era5_frontier_count: self.era5.unlock_metrics.frontier_stage_cleared as usize,
            era5_wonder_count: self.era5.unlock_metrics.completed_wonders_count,
        }
    }

    pub fn era5_railways_governors_panel(&self) -> Era5RailwaysGovernorsPanelDto {
        self.era5.railways_governors_panel()
    }

    pub fn era5_cabinet_policy_panel(&self) -> Era5CabinetPolicyPanelDto {
        self.era5.cabinet_policy_panel()
    }

    pub fn era5_diplomacy_museum_panel(&self) -> Era5DiplomacyMuseumPanelDto {
        self.era5.diplomacy_museum_panel(self.era5_museum_counts())
    }

    pub fn era5_ocean_voyage_panel(&self) -> Era5OceanVoyagePanelDto {
        self.era5.ocean_voyage_panel()
    }

    pub fn era5_frontier_panel(&self) -> Era5FrontierPanelDto {
        self.era5.frontier_panel(self.focus_energy)
    }

    pub fn era5_wonders_panel(&self) -> Era5WondersPanelDto {
        self.era5.wonders_panel()
    }

    pub fn era5_tech_panel(&self) -> Era5TechPanelDto {
        self.era5.tech_panel()
    }

    pub fn era5_compendium_panel(&self) -> Era5CompendiumPanelDto {
        self.era5.compendium_panel()
    }

    pub fn era4_overview_panel(&self) -> Era4OverviewPanelDto {
        self.era4.overview_panel_dto()
    }

    pub fn era4_grid_panel(&self) -> CityGridPanelDto {
        self.era4.grid.panel_dto(
            self.era4.workforce.total_capacity,
            self.era4.unlock_metrics.guilds_lv6_count,
        )
    }

    pub fn era4_steam_panel(&self) -> Era4SteamPanelDto {
        self.era4.steam.panel_dto()
    }

    pub fn era4_trade_panel(&self) -> Era4TradePanelDto {
        self.era4.trade.panel_dto(&self.era4.goods)
    }

    pub fn era4_bank_panel(&self) -> Era4BankPanelDto {
        let hourly = (self.era4.estimated_guild_gold_per_sec() * 3600.0).max(10_000.0);
        let unlocked_48h = self.era4.secondary_gates().bank_48h_leverage_ready;
        self.era4.bank.panel_dto(hourly, unlocked_48h)
    }

    pub fn era4_prestige_panel(&self) -> Era4PrestigePanelDto {
        let preview = self.era4.preview_legacy_points();
        self.era4
            .prestige
            .panel_dto(self.era4.legacy_points, preview)
    }

    pub fn era4_scripting_panel(&self) -> Era4ScriptingPanelDto {
        self.era4.scripting.panel_dto()
    }

    pub fn era4_guilds_panel(&self) -> Era4GuildsPanelDto {
        self.era4.guilds.panel_dto()
    }

    pub fn era4_notables_panel(&self) -> Era4NotablesPanelDto {
        self.era4.notables.panel_dto()
    }

    pub fn era4_print_luxury_panel(&self) -> Era4PrintLuxuryPanelDto {
        let eval = self.era4.grid.evaluate();
        let civic_met = eval.net_pollution <= 0
            && self.era4.unlock_metrics.has_waterworks
            && self.era4.unlock_metrics.has_police_station;
        self.era4
            .print_luxury
            .panel_dto(eval.morale_penalty_pct, civic_met)
    }

    pub fn era4_military_council_panel(&self) -> Era4MilitaryCouncilPanelDto {
        let eval = self.era4.grid.evaluate();
        let soldiers = self.era4.workforce.allocated_on("soldier");
        let volley = self.era4.expedition_volley_secs > 0.0;
        let council_6 = self.era4.secondary_gates().council_6_slots_ready;
        self.era4
            .military_council
            .panel_dto(eval.net_pollution, soldiers, volley, council_6)
    }

    pub fn era4_progression_panel(&self) -> Era4ProgressionPanelDto {
        self.era4.progression.panel_dto(
            self.era4.workforce.total_capacity,
            self.era4.military_council.max_stage_cleared,
            self.era4.military_council.has_jade_seal_fragment,
            self.era4.prestige.reincarnation_count,
            self.era4.guilds.average_guild_level(),
            self.era4.guild_gold.to_f64_clamped(),
            &self.era4.clues,
        )
    }

    /// Tier-1 Prestige【薪火传承 / 迁都拓荒】with strict whitelist preservation.
    pub fn execute_era4_reincarnation(&mut self, terrain_id: &str) -> Result<String, String> {
        if !self.era4.unlocked {
            return Err("尚未解锁时代 4，无法执行【薪火传承】".to_string());
        }
        let preview = self.era4.preview_legacy_points();
        if preview <= 0.0 {
            return Err("当前累计商埠金币尚未达到【薪火传承】结算门槛".to_string());
        }
        let terrain_name = self
            .era4
            .prestige
            .record_reincarnation(terrain_id, preview)?;
        self.era4.legacy_points += preview;

        // 1. Whitelist snapshots from Era 2 & Era 3
        let e2_traits = self.era2.livestock.discovered_traits.clone();
        let e2_shinies = self.era2.livestock.discovered_shinies.clone();
        let e2_hinted = self.era2.progression.hinted_entries.clone();
        let e3_repaired_relics = self.era3.research.repaired_relics.clone();
        let e3_fragments_total = self.era3.research.fragments_total;
        let e3_comp_disc = self.era3.progression.discovered_compendium.clone();
        let e3_comp_hint = self.era3.progression.hinted_compendium.clone();

        // 2. Whitelist snapshots from Era 4
        let preserved_prestige = self.era4.prestige.clone();
        let preserved_scripting = self.era4.scripting.clone();
        let preserved_notables = self.era4.notables.clone();
        let preserved_e4_comp_disc = self.era4.progression.discovered_compendium.clone();
        let preserved_e4_comp_hint = self.era4.progression.hinted_compendium.clone();
        let preserved_legacy_pts = self.era4.legacy_points;
        let starting_gold_bonus =
            500.0 * (1.0 + preserved_prestige.blueprint_bonus("starting_gold_mult"));

        // 3. Reset Era 1 run state (preserving genetics, mastery, compendium_state, discovered_crops, heirlooms, chronicles, companion_lineages)
        self.plots = starter_plots();
        self.resources.clear();
        self.resources.insert("coin".to_string(), BigNumber::zero());
        self.resources.insert("wheat".to_string(), BigNumber::zero());
        self.inventory = InventoryState::default();
        self.workforce = WorkforcePool::default();
        self.total_harvests = 0;
        self.completed_tasks = 0;
        self.lifetime_coins_earned = 0.0;
        self.unlocked_techs.clear();
        self.endgame = EndgameState::default();

        // 4. Reset Era 2 & restore whitelist
        self.era2 = Era2State::default();
        self.era2.livestock.discovered_traits = e2_traits;
        self.era2.livestock.discovered_shinies = e2_shinies;
        self.era2.progression.hinted_entries = e2_hinted;

        // 5. Reset Era 3 & restore whitelist
        self.era3 = Era3State::default();
        self.era3.research.repaired_relics = e3_repaired_relics;
        self.era3.research.fragments_total = e3_fragments_total;
        self.era3.progression.discovered_compendium = e3_comp_disc;
        self.era3.progression.hinted_compendium = e3_comp_hint;

        // 6. Reset Era 4 run & restore prestige + scripting + notables + compendium + legacy points
        self.era4 = Era4State::default();
        self.era4.unlocked = true;
        self.era4.prestige = preserved_prestige;
        self.era4.scripting = preserved_scripting;
        self.era4.notables = preserved_notables;
        self.era4.progression.discovered_compendium = preserved_e4_comp_disc;
        self.era4.progression.hinted_compendium = preserved_e4_comp_hint;
        self.era4.legacy_points = preserved_legacy_pts;
        self.era4.unlock_metrics.prestige_count = self.era4.prestige.reincarnation_count;
        self.era4.trade.ensure_starter_cities();
        self.era4.guilds.ensure_initialized();
        self.era4.military_council.ensure_initialized();
        self.era4.add_starting_guild_gold(starting_gold_bonus);
        self.era4.sync_grid_metrics();
        self.era4.sync_m2_metrics();
        self.era4.sync_m4_metrics();
        self.era4.sync_m5_metrics();

        let msg = format!(
            "完成第 {} 次【薪火传承 · 迁都拓荒】！迁往「{terrain_name}」，获得 +{preview:.0} 传承蓝图点，全部基因/血统/精通/图鉴/圣物/传家宝/脚本 100% 永久保留！",
            self.era4.prestige.reincarnation_count
        );
        self.push_event(msg.clone(), Some("fx_unlock"));
        push_chronicle(
            &mut self.chronicles,
            ChronicleEntry {
                ts_ms: self.last_tick_ms,
                era: 4,
                tag: "prestige".to_string(),
                text: format!(
                    "薪火传承第 {} 轮：迁都「{terrain_name}」，结算 +{preview:.0} 传承蓝图点。",
                    self.era4.prestige.reincarnation_count
                ),
            },
        );
        Ok(msg)
    }

    pub fn era3_overview_panel(&self) -> Era3OverviewPanelDto {
        self.era3.overview_dto()
    }

    pub fn era3_wilderness_panel(&self) -> Era3WildernessPanelDto {
        let route_maps = self.era3.shipping.active_route_map_ids();
        self.era3.wilderness.panel_dto(&route_maps)
    }

    pub fn era3_metallurgy_panel(&self) -> Era3MetallurgyPanelDto {
        self.era3.metallurgy.panel_dto()
    }

    pub fn era3_shipping_panel(&self) -> Era3ShippingPanelDto {
        self.era3.shipping.panel_dto()
    }

    pub fn era3_market_panel(&self) -> Era3MarketPanelDto {
        self.era3.market.panel_dto(&self.era3.goods)
    }

    pub fn era3_hydro_panel(&self) -> Era3HydroPanelDto {
        let dam_unlocked = self.era3.secondary_gates().dam_flywheel_unlocked;
        self.era3.hydro.panel_dto(dam_unlocked)
    }

    pub fn era3_civic_panel(&self) -> Era3CivicPanelDto {
        self.era3.civic.panel_dto()
    }

    pub fn era3_research_panel(&self) -> Era3ResearchPanelDto {
        self.era3.research.panel_dto()
    }

    pub fn era3_militia_panel(&self) -> Era3MilitiaPanelDto {
        self.era3.militia.panel_dto(
            self.era3.workforce.allocated_on("militia"),
            self.era3.metallurgy.highest_equip_tier,
            self.era3.metallurgy.gold_gear_count,
            self.era3.militia_inspire_secs > 0.0,
            self.era3.research.has_set("set_05"),
        )
    }

    pub fn era3_governance_panel(&self) -> Era3GovernancePanelDto {
        self.era3.governance.panel_dto()
    }

    pub fn era3_progression_panel(&self) -> Era3ProgressionPanelDto {
        self.era3.progression.panel_dto(
            &self.era3.clues,
            self.era3.workforce.total_capacity,
            self.era3.militia.max_stage_cleared,
            self.era3.research.repaired_relics.len(),
            self.era3.town_coins.to_f64_clamped(),
            self.era3.hydro.effective_output_kw,
            self.era3.metallurgy.total_batches,
        )
    }

    pub fn era2_trusteeship_panel(&self) -> TrusteeshipPanelDto {
        let t = &self.era2.trusteeship;
        let countdown = (MANURE_INTERVAL_SECS - t.manure_accum_secs).max(0.0).ceil() as u32;
        TrusteeshipPanelDto {
            feed_ratio_pct: t.feed_ratio_pct,
            cellar_kitchen_ratio_pct: t.cellar_kitchen_ratio_pct,
            market_sell_ratio_pct: t.market_sell_ratio_pct,
            safety_stock_floor: t.safety_stock_floor,
            raw_feed_supply_pool: t.raw_feed_supply_pool.floor() as u64,
            raw_craft_supply_pool: t.raw_craft_supply_pool.floor() as u64,
            manure_buff_active: t.manure_buff_active,
            manure_countdown_secs: countdown,
            total_manure_cycles: t.total_manure_cycles,
            era1_plots_count: self.plots.len(),
            silver_from_trusteeship_rate: t.silver_from_trusteeship_rate,
            farm_manager_zero_cost: true,
        }
    }

    pub fn era2_livestock_panel(&self) -> LivestockPanelDto {
        let ls = &self.era2.livestock;
        let species_catalog = default_livestock_species();
        let feed_catalog = default_feeds();
        let tiers = barn_tiers();
        let tend_capacity = if ls.master_aniu_enabled {
            MAX_BARNS
        } else {
            (self.era2.workforce.allocated_on("pasture") as usize) * BARNS_PER_WORKER
        };

        let mut tended_barns_count = 0;
        let barns: Vec<BarnSlotViewDto> = ls
            .barns
            .iter()
            .enumerate()
            .map(|(idx, b)| {
                let tended = idx < tend_capacity;
                if tended {
                    tended_barns_count += 1;
                }
                let tier_def = find_barn_tier(b.tier);
                let sp = find_species(&b.species_id);
                let feed = find_feed(&b.feed_id);
                let cycle_secs = sp.as_ref().map(|s| s.cycle_secs).unwrap_or(60.0);
                let next_tier = tiers.iter().find(|t| t.tier == b.tier + 1);
                BarnSlotViewDto {
                    barn_id: b.barn_id,
                    tier: b.tier,
                    tier_name: tier_def.name,
                    species_id: b.species_id.clone(),
                    species_name: sp.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| b.species_id.clone()),
                    feed_id: b.feed_id.clone(),
                    feed_name: feed.name,
                    product_name: sp.as_ref().map(|s| s.product_name.clone()).unwrap_or_default(),
                    progress_pct: ((b.progress_secs / cycle_secs) * 100.0).clamp(0.0, 100.0) as u8,
                    ready_count: b.ready_count,
                    tended,
                    pureblood: ls.pureblood_certified.contains(&b.species_id),
                    next_tier_cost: next_tier.map(|t| t.silver_cost),
                    next_tier_name: next_tier.map(|t| t.name.clone()),
                }
            })
            .collect();

        let (active_build_desc, active_build_pct) = match &ls.active_build {
            Some(ab) => {
                let pct = ((ab.progress_secs / ab.duration_secs) * 100.0).clamp(0.0, 100.0) as u8;
                (Some(format!("牧舍 #{} 扩建 {} 阶", ab.barn_id, ab.target_tier)), pct)
            }
            None => (None, 0),
        };

        let (active_breeding_species, active_breeding_pct) = match &ls.active_breeding {
            Some(br) => {
                let pct = ((br.progress_secs / br.duration_secs) * 100.0).clamp(0.0, 100.0) as u8;
                (Some(br.species_id.clone()), pct)
            }
            None => (None, 0),
        };

        let ws_recipes = default_workshop_recipes();
        let mut goods: Vec<Era2GoodStockDto> = self
            .era2
            .goods
            .iter()
            .filter(|(_, q)| **q > 0)
            .map(|(gid, qty)| {
                let sp = species_catalog.iter().find(|s| &s.product_id == gid);
                let ws = ws_recipes.iter().find(|r| &r.id == gid);
                let sold = self.era2.market_sales_count.get(gid).copied().unwrap_or(0);
                let sat = market_saturation_multiplier(sold);
                Era2GoodStockDto {
                    good_id: gid.clone(),
                    name: sp
                        .map(|s| s.product_name.clone())
                        .or_else(|| ws.map(|r| r.name.clone()))
                        .unwrap_or_else(|| gid.clone()),
                    quantity: *qty,
                    unit_silver_price: sp
                        .map(|s| s.base_silver_price)
                        .or_else(|| ws.map(|r| r.base_silver_price))
                        .unwrap_or(10),
                    saturation_pct: (sat * 100.0).round() as u8,
                }
            })
            .collect();
        goods.sort_by(|a, b| b.quantity.cmp(&a.quantity));

        LivestockPanelDto {
            barns,
            max_barns: MAX_BARNS,
            can_build_new_barn: ls.barns.len() < MAX_BARNS && ls.active_build.is_none(),
            new_barn_cost: 50,
            active_build_desc,
            active_build_pct,
            tended_barns_count,
            tend_capacity: tend_capacity.min(MAX_BARNS),
            species_catalog,
            feed_catalog,
            species_mastery: ls.species_mastery.clone(),
            traits_discovered_count: ls.discovered_traits.len(),
            traits_total: default_pedigree_traits().len(),
            shinies_discovered_count: ls.discovered_shinies.len(),
            shinies_total: default_shiny_subspecies().len(),
            pureblood_certified: ls.pureblood_certified.clone(),
            active_breeding_species,
            active_breeding_pct,
            master_aniu_unlocked: ls.master_aniu_unlocked,
            master_aniu_enabled: ls.master_aniu_enabled,
            master_aniu_cost: MASTER_ANIU_UNLOCK_COST,
            goods,
            total_animal_harvests: ls.total_animal_harvests,
        }
    }

    pub fn era2_workshops_panel(&self) -> WorkshopsPanelDto {
        let recipes = default_workshop_recipes();
        let mut ws = self.era2.workshops.clone();
        ws.ensure_buildings();
        let workers = self.era2.workforce.allocated_on("workshops") as usize;
        let mut rem = workers;
        let mut total_unlocked_queues = 0;
        let mut active_powered_queues = 0;

        let buildings = ws
            .buildings
            .iter()
            .map(|b| {
                total_unlocked_queues += b.queues.len();
                let queues = b
                    .queues
                    .iter()
                    .map(|q| {
                        let powered = if rem > 0 && (q.loop_enabled || q.progress_secs > 0.0) {
                            rem -= 1;
                            active_powered_queues += 1;
                            true
                        } else {
                            false
                        };
                        let recipe = recipes.iter().find(|r| r.id == q.recipe_id);
                        let cycle = recipe.map(|r| r.cycle_secs).unwrap_or(60.0);
                        WorkshopQueueViewDto {
                            queue_idx: q.queue_idx,
                            recipe_id: q.recipe_id.clone(),
                            recipe_name: recipe.map(|r| r.name.clone()).unwrap_or_else(|| q.recipe_id.clone()),
                            progress_pct: ((q.progress_secs / cycle) * 100.0).clamp(0.0, 100.0) as u8,
                            loop_enabled: q.loop_enabled,
                            powered,
                        }
                    })
                    .collect();
                WorkshopBuildingViewDto {
                    workshop_id: b.kind.id().to_string(),
                    name: b.kind.label().to_string(),
                    unlocked_queues: b.unlocked_queues,
                    max_queues: MAX_QUEUES_PER_WORKSHOP,
                    next_queue_cost: workshop_queue_upgrade_cost(b.unlocked_queues),
                    mastery_level: b.mastery_level,
                    queues,
                }
            })
            .collect();

        WorkshopsPanelDto {
            buildings,
            recipes,
            total_batches: ws.total_batches,
            fine_batches: ws.fine_batches,
            perfect_batches: ws.perfect_batches,
            total_oil_cake_returned: ws.total_oil_cake_returned.floor() as u64,
            overdrive_crit_ready: ws.overdrive_crit_ready,
            active_powered_queues,
            total_unlocked_queues,
        }
    }

    pub fn era2_cellar_panel(&self) -> CellarPanelDto {
        let mut cl = self.era2.cellar.clone();
        cl.ensure_slots();
        let workers = self.era2.workforce.allocated_on("cellar") as usize;
        let powered_slots_cap = if cl.master_brewer_enabled {
            cl.slot_capacity
        } else {
            workers * CELLAR_SLOTS_PER_WORKER
        };
        let recipes = default_cellar_recipes();
        let barrels = default_barrel_types();
        let next_exp = cellar_expand_spec(cl.slot_capacity);

        let slots = cl
            .slots
            .iter()
            .enumerate()
            .map(|(idx, s)| {
                let barrel = find_barrel(&s.barrel_id);
                let recipe = s
                    .recipe_id
                    .as_ref()
                    .and_then(|rid| recipes.iter().find(|r| &r.id == rid));
                let (tier, tier_name, tier_mult, _) = aging_tier_for_secs(s.elapsed_secs);
                let estimated_silver = recipe
                    .map(|r| ((r.base_silver_value as f64) * tier_mult * barrel.value_mult).round() as u64)
                    .unwrap_or(0);
                CellarSlotViewDto {
                    slot_id: s.slot_id,
                    recipe_id: s.recipe_id.clone(),
                    recipe_name: recipe.map(|r| r.name.clone()),
                    barrel_id: barrel.id,
                    barrel_name: barrel.name,
                    elapsed_hours: (s.elapsed_secs / 3600.0 * 10.0).round() / 10.0,
                    current_tier: tier,
                    current_tier_name: tier_name.to_string(),
                    value_mult: tier_mult,
                    target_tier: s.target_tier,
                    estimated_silver,
                    powered: idx < powered_slots_cap,
                    ready_to_uncork: s.recipe_id.is_some() && tier >= s.target_tier,
                }
            })
            .collect();

        CellarPanelDto {
            slot_capacity: cl.slot_capacity,
            max_slots: MAX_CELLAR_SLOTS,
            next_expand_cost: next_exp.map(|e| e.1),
            next_expand_rep: next_exp.map(|e| e.2),
            slots,
            recipes,
            barrels,
            unlocked_barrels: cl.unlocked_barrels,
            master_brewer_unlocked: cl.master_brewer_unlocked,
            master_brewer_enabled: cl.master_brewer_enabled,
            master_brewer_target_tier: cl.master_brewer_target_tier,
            master_brewer_cost: MASTER_BREWER_UNLOCK_COST,
            powered_slots_cap: powered_slots_cap.min(MAX_CELLAR_SLOTS),
            total_uncorked: cl.total_uncorked,
            tier2_plus_uncorked: cl.tier2_plus_uncorked,
            legendary_uncorked: cl.legendary_uncorked,
        }
    }

    pub fn era2_kitchen_panel(&self) -> KitchenPanelDto {
        let kt = &self.era2.kitchen;
        let dishes = default_dishes();
        let selected_secs = dishes
            .iter()
            .find(|d| d.id == kt.selected_recipe_id)
            .map(|d| d.cook_secs)
            .unwrap_or(60.0);
        let (speed_mult, silver_mult, combo_name, combo_mult) =
            kitchen_active_multipliers(kt, self.tea.remaining_secs > 0.0);

        let mut active_buffs = Vec::new();
        if let Some(b1) = &kt.active_slot_1 {
            if b1.remaining_secs > 0.0 {
                let name = dishes
                    .iter()
                    .find(|d| d.id == b1.dish_id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| b1.dish_id.clone());
                active_buffs.push(ActiveBuffViewDto {
                    slot: 1,
                    dish_id: b1.dish_id.clone(),
                    dish_name: name,
                    remaining_secs: b1.remaining_secs.ceil() as u32,
                });
            }
        }
        if let Some(b2) = &kt.active_slot_2 {
            if b2.remaining_secs > 0.0 {
                let name = dishes
                    .iter()
                    .find(|d| d.id == b2.dish_id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| b2.dish_id.clone());
                active_buffs.push(ActiveBuffViewDto {
                    slot: 2,
                    dish_id: b2.dish_id.clone(),
                    dish_name: name,
                    remaining_secs: b2.remaining_secs.ceil() as u32,
                });
            }
        }

        let mut cooked_stock: Vec<DishStockDto> = kt
            .cooked_stock
            .iter()
            .filter(|(_, q)| **q > 0)
            .map(|(did, q)| DishStockDto {
                dish_id: did.clone(),
                name: dishes
                    .iter()
                    .find(|d| &d.id == did)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| did.clone()),
                quantity: *q,
            })
            .collect();
        cooked_stock.sort_by(|a, b| b.quantity.cmp(&a.quantity));

        KitchenPanelDto {
            selected_recipe_id: kt.selected_recipe_id.clone(),
            cook_progress_pct: ((kt.cook_progress_secs / selected_secs) * 100.0).clamp(0.0, 100.0) as u8,
            loop_cook: kt.loop_cook,
            dishes,
            combo_sets: default_combo_sets(),
            discovered_count: kt.discovered_dishes.len(),
            active_buffs,
            active_combo_name: combo_name,
            active_combo_mult: combo_mult,
            combined_speed_mult: (speed_mult * 100.0).round() / 100.0,
            combined_silver_mult: (silver_mult * 100.0).round() / 100.0,
            cooked_stock,
            master_chef_unlocked: kt.master_chef_unlocked,
            master_chef_enabled: kt.master_chef_enabled,
            master_chef_cost: MASTER_CHEF_UNLOCK_COST,
            total_cooked: kt.total_cooked,
        }
    }

    pub fn era2_crafts_panel(&self) -> CraftsPanelDto {
        let mut cr = self.era2.crafts.clone();
        cr.ensure_queues();
        let recipes = default_craft_recipes();
        let dyes = default_natural_dyes();
        let workers = self.era2.workforce.allocated_on("crafts") as usize;
        let powered_cap = if cr.master_embroiderer_enabled {
            cr.queues.len()
        } else {
            workers
        };

        let queues = cr
            .queues
            .iter()
            .enumerate()
            .map(|(idx, q)| {
                let rec = recipes.iter().find(|r| r.id == q.recipe_id);
                let secs = rec.map(|r| r.craft_secs).unwrap_or(120.0);
                CraftQueueViewDto {
                    line_id: q.line.id().to_string(),
                    line_name: q.line.label().to_string(),
                    recipe_id: q.recipe_id.clone(),
                    recipe_name: rec.map(|r| r.name.clone()).unwrap_or_else(|| q.recipe_id.clone()),
                    progress_pct: ((q.progress_secs / secs) * 100.0).clamp(0.0, 100.0) as u8,
                    loop_enabled: q.loop_enabled,
                    powered: idx < powered_cap,
                }
            })
            .collect();

        let stock = recipes
            .iter()
            .filter_map(|r| {
                let norm = cr.craft_stock.get(&r.id).copied().unwrap_or(0);
                let eng = cr.engraved_stock.get(&r.id).copied().unwrap_or(0);
                (norm + eng > 0).then(|| CraftStockViewDto {
                    item_id: r.id.clone(),
                    name: r.name.clone(),
                    normal_qty: norm,
                    engraved_qty: eng,
                    unit_silver_price: r.base_silver_price,
                })
            })
            .collect();

        CraftsPanelDto {
            queues,
            recipes,
            dyes,
            dye_bonus_pct: (cr.unlocked_dyes.len() as u32) * 8,
            unlocked_dyes: cr.unlocked_dyes,
            stock,
            master_embroiderer_unlocked: cr.master_embroiderer_unlocked,
            master_embroiderer_enabled: cr.master_embroiderer_enabled,
            master_embroiderer_cost: MASTER_EMBROIDERER_UNLOCK_COST,
            total_crafted: cr.total_crafted,
            total_engraved: cr.total_engraved,
            engrave_charges: self.era2.craft_engrave_charges,
        }
    }

    pub fn era2_warehouse_panel(&self) -> Era2WarehousePanelDto {
        let gh = &self.era2.greenhouse;
        let cold_tiers = cold_storage_tiers();
        let cur_tier = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier)
            .cloned()
            .unwrap_or_else(|| cold_tiers[0].clone());
        let next_tier = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier + 1)
            .cloned();
        let cold_mult = gh.cold_storage_price_multiplier();
        let has_aura_09 = gh.has_aura("aura_09");
        let auto_lock = self.era2.warehouse_auto_lock;

        let order_req_total: u64 = self
            .era2
            .commerce
            .active_orders
            .iter()
            .map(|o| o.req_qty)
            .sum();
        let raw_supply = self.era2.trusteeship.raw_craft_supply_pool.floor() as u64;
        let mut order_reserve_needed = if auto_lock {
            order_req_total.saturating_sub(raw_supply)
        } else {
            0
        };

        let ws_recipes = default_workshop_recipes();

        let mut items: Vec<Era2WarehouseItemDto> = Vec::new();
        let mut total_items = 0_u64;
        let mut overflow_sell_silver = 0.0_f64;

        // 1. 托管原料（只读原料池）
        let tr = &self.era2.trusteeship;
        for (id, name, qty) in [
            ("pool_feed", "牧草饲料原料池", tr.raw_feed_supply_pool.floor() as u64),
            ("pool_craft", "工坊订单原料池", tr.raw_craft_supply_pool.floor() as u64),
        ] {
            if qty > 0 {
                total_items += qty;
                items.push(Era2WarehouseItemDto {
                    item_id: id.to_string(),
                    name: name.to_string(),
                    category: "托管原料".to_string(),
                    quantity: qty,
                    unit_silver_price: 0,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: true,
                    recommend_tag: Some("供料底座".to_string()),
                    sell_kind: "readonly_pool".to_string(),
                });
            }
        }

        // 2. 牧场物产 & 四系加工
        let species = default_livestock_species();
        let mut good_keys: Vec<String> = self.era2.goods.keys().cloned().collect();
        good_keys.sort();
        for gid in good_keys {
            let qty = self.era2.goods.get(&gid).copied().unwrap_or(0);
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let sp = species.iter().find(|s| s.product_id == gid);
            let ws = ws_recipes.iter().find(|r| r.id == gid);
            let (name, cat, base_price, is_fresh) = if let Some(s) = sp {
                (s.product_name.clone(), "牧场物产".to_string(), s.base_silver_price, true)
            } else if let Some(r) = ws {
                (
                    r.name.clone(),
                    "四系加工".to_string(),
                    r.base_silver_price,
                    gid.starts_with("ws_dairy_"),
                )
            } else {
                (gid.clone(), "牧场物产".to_string(), 10, false)
            };
            let sold_prev = self.era2.market_sales_count.get(&gid).copied().unwrap_or(0);
            let sat_f = market_saturation_multiplier(sold_prev);
            let sat_pct = (sat_f * 100.0).round() as u32;
            let cold_applied = is_fresh && gh.cold_storage_tier > 0;
            let needed_for_order = auto_lock && order_reserve_needed > 0;
            if needed_for_order {
                order_reserve_needed = order_reserve_needed.saturating_sub(qty);
            }
            let locked = needed_for_order;
            let recommend = if sat_pct <= 50 {
                Some("滞销 · 建议转加工/待回暖".to_string())
            } else if locked {
                Some("锁留 · 供订单/加工队列".to_string())
            } else {
                None
            };
            if !locked && sat_pct > 50 {
                let is_dairy = gid.starts_with("ws_dairy_")
                    || matches!(
                        gid.as_str(),
                        "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                    );
                let aura_09_mult = if is_dairy && has_aura_09 { 1.25 } else { 1.0 };
                let cold_factor = if cold_applied { cold_mult } else { 1.0 };
                overflow_sell_silver +=
                    (qty as f64) * (base_price as f64) * sat_f * aura_09_mult * cold_factor;
            }
            items.push(Era2WarehouseItemDto {
                item_id: gid,
                name,
                category: cat,
                quantity: qty,
                unit_silver_price: base_price,
                saturation_pct: sat_pct,
                cold_chain_applied: cold_applied,
                locked_for_orders: locked,
                recommend_tag: recommend,
                sell_kind: "era2_good".to_string(),
            });
        }

        // 3. 酒窖陈酿（在窖统计）
        let cellar_recipes = default_cellar_recipes();
        for slot in &self.era2.cellar.slots {
            if let Some(rid) = &slot.recipe_id {
                total_items += 1;
                let cname = cellar_recipes
                    .iter()
                    .find(|r| &r.id == rid)
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| rid.clone());
                let (tier, tier_name, mult, _) = aging_tier_for_secs(slot.elapsed_secs);
                items.push(Era2WarehouseItemDto {
                    item_id: format!("cellar_slot_{}", slot.slot_id),
                    name: format!("{cname} ({tier_name})"),
                    category: "酒窖陈酿".to_string(),
                    quantity: 1,
                    unit_silver_price: (120.0 * mult).round() as u64,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: true,
                    recommend_tag: Some(if tier >= slot.target_tier {
                        "可出窖".to_string()
                    } else {
                        "陈酿中".to_string()
                    }),
                    sell_kind: "readonly_pool".to_string(),
                });
            }
        }

        // 4. 工艺品（普通 + 铭刻）
        let craft_recipes = default_craft_recipes();
        for r in &craft_recipes {
            let norm = self.era2.crafts.craft_stock.get(&r.id).copied().unwrap_or(0);
            if norm > 0 {
                total_items += norm;
                overflow_sell_silver += (norm as f64) * (r.base_silver_price as f64);
                items.push(Era2WarehouseItemDto {
                    item_id: r.id.clone(),
                    name: r.name.clone(),
                    category: "工艺品".to_string(),
                    quantity: norm,
                    unit_silver_price: r.base_silver_price,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: false,
                    recommend_tag: Some("免降价工艺品".to_string()),
                    sell_kind: "craft_normal".to_string(),
                });
            }
            let eng = self.era2.crafts.engraved_stock.get(&r.id).copied().unwrap_or(0);
            if eng > 0 {
                total_items += eng;
                items.push(Era2WarehouseItemDto {
                    item_id: r.id.clone(),
                    name: format!("{}（铭刻孤品）", r.name),
                    category: "工艺品".to_string(),
                    quantity: eng,
                    unit_silver_price: ((r.base_silver_price as f64) * 1.8).round() as u64,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: true,
                    recommend_tag: Some("建议留拍卖 / 贵族单".to_string()),
                    sell_kind: "craft_engraved".to_string(),
                });
            }
        }

        // 5. 温室蜂香
        let crops = default_greenhouse_crops();
        for (id, &qty) in &gh.greenhouse_stock {
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let (name, price) = crops
                .iter()
                .find(|c| &c.id == id)
                .map(|c| (c.name.clone(), c.base_silver_price))
                .unwrap_or_else(|| (id.clone(), 100));
            overflow_sell_silver += (qty as f64) * (price as f64) * cold_mult;
            items.push(Era2WarehouseItemDto {
                item_id: id.clone(),
                name,
                category: "温室蜂香".to_string(),
                quantity: qty,
                unit_silver_price: price,
                saturation_pct: 100,
                cold_chain_applied: gh.cold_storage_tier > 0,
                locked_for_orders: false,
                recommend_tag: Some("温室珍品".to_string()),
                sell_kind: "greenhouse_crop".to_string(),
            });
        }
        let honeys = default_honey_products();
        for (id, &qty) in &gh.apiary_stock {
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let (name, price) = honeys
                .iter()
                .find(|h| &h.id == id)
                .map(|h| (h.name.clone(), h.base_silver_price))
                .unwrap_or_else(|| (id.clone(), 80));
            overflow_sell_silver += (qty as f64) * (price as f64) * cold_mult;
            items.push(Era2WarehouseItemDto {
                item_id: id.clone(),
                name,
                category: "温室蜂香".to_string(),
                quantity: qty,
                unit_silver_price: price,
                saturation_pct: 100,
                cold_chain_applied: gh.cold_storage_tier > 0,
                locked_for_orders: false,
                recommend_tag: Some("蜂场臻品".to_string()),
                sell_kind: "greenhouse_apiary".to_string(),
            });
        }
        let frags = default_fragrances();
        for (id, &qty) in &gh.fragrance_stock {
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let (name, price) = frags
                .iter()
                .find(|f| &f.id == id)
                .map(|f| (f.name.clone(), f.base_silver_price))
                .unwrap_or_else(|| (id.clone(), 200));
            overflow_sell_silver += (qty as f64) * (price as f64) * cold_mult;
            items.push(Era2WarehouseItemDto {
                item_id: id.clone(),
                name,
                category: "温室蜂香".to_string(),
                quantity: qty,
                unit_silver_price: price,
                saturation_pct: 100,
                cold_chain_applied: gh.cold_storage_tier > 0,
                locked_for_orders: false,
                recommend_tag: Some("香氛精品".to_string()),
                sell_kind: "greenhouse_fragrance".to_string(),
            });
        }

        Era2WarehousePanelDto {
            auto_lock,
            cold_storage_level: cur_tier.tier,
            cold_storage_name: cur_tier.name,
            cold_storage_mult_pct: (cold_mult * 100.0).round() as u32,
            next_cold_storage_name: next_tier.as_ref().map(|t| t.name.clone()),
            next_cold_storage_cost: next_tier.as_ref().map(|t| t.silver_cost),
            total_items,
            overflow_sell_silver: overflow_sell_silver.round() as u64,
            items,
        }
    }

    pub fn era2_greenhouse_panel(&self) -> GreenhousePanelDto {
        let mut gh = self.era2.greenhouse.clone();
        gh.ensure_zones();
        let crops = default_greenhouse_crops();
        let fragrances = default_fragrances();
        let workers = self.era2.workforce.allocated_on("greenhouse") as usize;
        let powered_cap = if gh.master_florist_enabled {
            gh.zones.len() + 1
        } else {
            workers
        };
        let mut rem = powered_cap;

        let zones = gh
            .zones
            .iter()
            .map(|z| {
                let powered = if z.unlocked && rem > 0 {
                    rem -= 1;
                    true
                } else {
                    false
                };
                let (cost, req_rep) = z.zone.unlock_cost();
                let crop = crops.iter().find(|c| c.id == z.crop_id);
                let grow_secs = crop.map(|c| c.grow_secs).unwrap_or(1200.0);
                GreenhouseZoneViewDto {
                    zone_id: z.zone.id().to_string(),
                    zone_name: z.zone.label().to_string(),
                    unlocked: z.unlocked,
                    unlock_cost: cost,
                    unlock_rep: req_rep,
                    crop_id: z.crop_id.clone(),
                    crop_name: crop.map(|c| c.name.clone()).unwrap_or_else(|| z.crop_id.clone()),
                    progress_pct: ((z.progress_secs / grow_secs) * 100.0).clamp(0.0, 100.0) as u8,
                    powered,
                }
            })
            .collect();

        let distill_secs = fragrances
            .iter()
            .find(|f| f.id == gh.distill_recipe_id)
            .map(|f| f.distill_secs)
            .unwrap_or(300.0);
        let cold_tiers = cold_storage_tiers();
        let cur_cold = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier)
            .unwrap_or(&cold_tiers[0]);
        let next_cold = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier + 1);
        let honey_products = default_honey_products();
        let total_stock_count: u64 = gh.greenhouse_stock.values().sum::<u64>()
            + gh.apiary_stock.values().sum::<u64>()
            + gh.fragrance_stock.values().sum::<u64>();
        let coffee_bean_count = gh.greenhouse_stock.get("gh_coffee").copied().unwrap_or(0);
        let mut stock_items = Vec::new();
        for c in &crops {
            let qty = gh.greenhouse_stock.get(&c.id).copied().unwrap_or(0);
            if qty > 0 {
                stock_items.push(GreenhouseStockItemDto {
                    id: c.id.clone(),
                    category: "温室珍品".into(),
                    name: c.name.clone(),
                    quantity: qty,
                    unit_silver_price: c.base_silver_price,
                });
            }
        }
        for h in &honey_products {
            let qty = gh.apiary_stock.get(&h.id).copied().unwrap_or(0);
            if qty > 0 {
                stock_items.push(GreenhouseStockItemDto {
                    id: h.id.clone(),
                    category: "蜂场蜜品".into(),
                    name: h.name.clone(),
                    quantity: qty,
                    unit_silver_price: h.base_silver_price,
                });
            }
        }
        for f in &fragrances {
            let qty = gh.fragrance_stock.get(&f.id).copied().unwrap_or(0);
            if qty > 0 {
                stock_items.push(GreenhouseStockItemDto {
                    id: f.id.clone(),
                    category: "香氛蒸馏".into(),
                    name: f.name.clone(),
                    quantity: qty,
                    unit_silver_price: f.base_silver_price,
                });
            }
        }

        GreenhousePanelDto {
            zones,
            crops,
            honey_products,
            fragrances,
            auras: default_manor_auras(),
            logistics_speed_pct: (gh.unlocked_logistics.len() as u32) * 6,
            active_auras: gh.active_auras,
            max_active_auras: MAX_ACTIVE_AURAS,
            distill_recipe_id: gh.distill_recipe_id,
            distill_progress_pct: ((gh.distill_progress_secs / distill_secs) * 100.0).clamp(0.0, 100.0) as u8,
            distill_loop: gh.distill_loop,
            cold_storage_tier: gh.cold_storage_tier,
            cold_storage_name: cur_cold.name.clone(),
            cold_storage_mult_pct: (cur_cold.price_mult * 100.0).round() as u32,
            next_cold_storage_cost: next_cold.map(|t| t.silver_cost),
            next_cold_storage_name: next_cold.map(|t| t.name.clone()),
            logistics: default_logistics_facilities(),
            unlocked_logistics: gh.unlocked_logistics,
            total_stock_count,
            stock_items,
            coffee_bean_count,
            master_florist_unlocked: gh.master_florist_unlocked,
            master_florist_enabled: gh.master_florist_enabled,
            master_florist_cost: MASTER_FLORIST_UNLOCK_COST,
            total_greenhouse_harvests: gh.total_greenhouse_harvests,
            total_fragrances_distilled: gh.total_fragrances_distilled,
            continuous_fuel_secs: gh.continuous_fuel_secs.floor() as u64,
        }
    }

    pub fn era2_commerce_panel(&self) -> CommercePanelDto {
        let cm = &self.era2.commerce;
        let vips = default_vips()
            .into_iter()
            .map(|v| {
                let aff = cm.vip_affinity.get(&v.id).copied().unwrap_or(0);
                let bonus_pct = if aff >= 10 { 50 } else { (aff as u32) * 3 };
                VipStatusDto {
                    id: v.id,
                    name: v.name,
                    role: v.role,
                    affinity: aff,
                    bonus_pct,
                }
            })
            .collect::<Vec<_>>();
        let vip_maxed_count = vips.iter().filter(|v| v.affinity >= 10).count();
        let salon_themes = default_salon_themes();
        let auction_themes = default_auction_themes();

        CommercePanelDto {
            active_orders: cm.active_orders.clone(),
            active_noble_orders: cm.active_noble_orders.clone(),
            vips,
            vip_maxed_count,
            salon_ready: cm.salon_ready,
            salon_theme_name: salon_themes[cm.salon_theme_idx % salon_themes.len()].to_string(),
            salon_countdown_secs: if cm.salon_ready {
                0
            } else {
                (SALON_COOLDOWN_SECS - cm.salon_accum_secs).max(0.0).ceil() as u32
            },
            fame_buff_secs: cm.fame_buff_secs.ceil() as u32,
            salons_completed: cm.salons_completed,
            last_salon_result: cm.last_salon_result.clone(),
            auction_ready: cm.auction_ready,
            auction_theme_name: auction_themes[cm.auction_theme_idx % auction_themes.len()].to_string(),
            auction_countdown_secs: if cm.auction_ready {
                0
            } else {
                (AUCTION_COOLDOWN_SECS - cm.auction_accum_secs).max(0.0).ceil() as u32
            },
            auctions_completed: cm.auctions_completed,
            last_auction_log: cm.last_auction_log.clone(),
            master_accountant_unlocked: cm.master_accountant_unlocked,
            master_accountant_enabled: cm.master_accountant_enabled,
            master_accountant_cost: MASTER_ACCOUNTANT_UNLOCK_COST,
            total_orders_completed: cm.total_orders_completed,
            total_noble_orders_completed: cm.total_noble_orders_completed,
        }
    }

    fn era2_active_synergies_count(&self) -> usize {
        let unlocked_map: [(&str, bool); 6] = [
            ("aniu", self.era2.livestock.master_aniu_unlocked),
            ("brewer", self.era2.cellar.master_brewer_unlocked),
            ("chef", self.era2.kitchen.master_chef_unlocked),
            ("embroiderer", self.era2.crafts.master_embroiderer_unlocked),
            ("florist", self.era2.greenhouse.master_florist_unlocked),
            ("accountant", self.era2.commerce.master_accountant_unlocked),
        ];
        default_partner_synergies()
            .iter()
            .filter(|s| {
                unlocked_map.iter().any(|(id, u)| *id == s.master_a && *u)
                    && unlocked_map.iter().any(|(id, u)| *id == s.master_b && *u)
            })
            .count()
    }

    pub fn era2_manor_panel(&self) -> ManorPanelDto {
        let mn = &self.era2.manor;
        let comfort = mn.comfort_total_with_aura(self.era2.greenhouse.has_aura("aura_10"))
            + era1_manor_comfort_bonus(&self.heirlooms);
        let unlocked_map: [(&str, &str, bool); 6] = [
            ("aniu", "牧童阿牛", self.era2.livestock.master_aniu_unlocked),
            ("brewer", "老酿酒师", self.era2.cellar.master_brewer_unlocked),
            ("chef", "灶台大厨", self.era2.kitchen.master_chef_unlocked),
            ("embroiderer", "巧手绣娘", self.era2.crafts.master_embroiderer_unlocked),
            ("florist", "温室花匠", self.era2.greenhouse.master_florist_unlocked),
            ("accountant", "账房先生", self.era2.commerce.master_accountant_unlocked),
        ];
        let masters = unlocked_map
            .iter()
            .map(|(id, name, _)| {
                let r = mn.master_rank(id);
                MasterRankViewDto {
                    master_id: (*id).to_string(),
                    name: (*name).to_string(),
                    rank: r,
                    rank_label: master_rank_label(r).to_string(),
                    next_promote_cost: master_promote_cost(r),
                }
            })
            .collect();
        let partner_synergies = default_partner_synergies();
        let active_synergies = partner_synergies
            .iter()
            .filter(|s| {
                let a_ok = unlocked_map.iter().any(|(id, _, u)| *id == s.master_a && *u);
                let b_ok = unlocked_map.iter().any(|(id, _, u)| *id == s.master_b && *u);
                a_ok && b_ok
            })
            .map(|s| s.id.clone())
            .collect();

        ManorPanelDto {
            rooms: default_rooms(),
            unlocked_rooms: mn.unlocked_rooms.clone(),
            style_sets: default_style_sets(),
            active_style_sets: mn.active_style_sets(),
            furniture: default_furniture(),
            owned_furniture: mn.owned_furniture.clone(),
            comfort_total: comfort,
            worker_bonus_pct: (comfort / 100) * 5,
            flux_bonus_pct: (comfort / 100) * 8,
            masters,
            rules: default_automation_rules(),
            enabled_rules: mn.enabled_rules.clone(),
            partner_synergies,
            active_synergies,
        }
    }

    fn era2_compendium_categories(&self) -> Vec<Era2CompendiumCategoryDto> {
        vec![
            Era2CompendiumCategoryDto { id: "species".into(), name: "家畜物种".into(), discovered: self.era2.livestock.species_mastery.len().min(24), total: 24 },
            Era2CompendiumCategoryDto { id: "traits".into(), name: "血统词条".into(), discovered: self.era2.livestock.discovered_traits.len().min(48), total: 48 },
            Era2CompendiumCategoryDto { id: "shinies".into(), name: "闪光亚种".into(), discovered: self.era2.livestock.discovered_shinies.len().min(48), total: 48 },
            Era2CompendiumCategoryDto { id: "workshops".into(), name: "四系加工".into(), discovered: (self.era2.workshops.total_batches as usize).min(84), total: 84 },
            Era2CompendiumCategoryDto { id: "cellar".into(), name: "地下陈酿".into(), discovered: (self.era2.cellar.total_uncorked as usize).min(42), total: 42 },
            Era2CompendiumCategoryDto { id: "kitchen".into(), name: "庄园料理".into(), discovered: self.era2.kitchen.discovered_dishes.len().min(68), total: 68 },
            Era2CompendiumCategoryDto { id: "crafts".into(), name: "手工艺品".into(), discovered: (self.era2.crafts.total_crafted as usize).min(48), total: 48 },
            Era2CompendiumCategoryDto { id: "dyes".into(), name: "天然染料".into(), discovered: self.era2.crafts.unlocked_dyes.len().min(16), total: 16 },
            Era2CompendiumCategoryDto { id: "greenhouse".into(), name: "温室珍品".into(), discovered: (self.era2.greenhouse.total_greenhouse_harvests as usize).min(38), total: 38 },
            Era2CompendiumCategoryDto { id: "apiary".into(), name: "蜂场蜜品".into(), discovered: self.era2.greenhouse.apiary_stock.len().min(14), total: 14 },
            Era2CompendiumCategoryDto { id: "fragrance".into(), name: "香氛蒸馏".into(), discovered: (self.era2.greenhouse.total_fragrances_distilled as usize).min(26), total: 26 },
            Era2CompendiumCategoryDto { id: "furniture".into(), name: "宅院家具".into(), discovered: self.era2.manor.owned_furniture.len().min(52), total: 52 },
        ]
    }

    fn era2_compendium_counts(&self) -> (usize, usize) {
        let cats = self.era2_compendium_categories();
        let disc: usize = cats.iter().map(|c| c.discovered).sum();
        let total: usize = cats.iter().map(|c| c.total).sum();
        (disc.min(total), total)
    }

    fn era2_milestone_progress(&self, metric: &str) -> u64 {
        match metric {
            "animal_harvests" => self.era2.livestock.total_animal_harvests,
            "workshop_batches" => self.era2.workshops.total_batches,
            "cellar_uncorked" => self.era2.cellar.total_uncorked,
            "dishes_cooked" => self.era2.kitchen.total_cooked,
            "items_crafted" => self.era2.crafts.total_crafted,
            "orders_completed" => {
                self.era2.commerce.total_orders_completed
                    + self.era2.commerce.total_noble_orders_completed
            }
            "reputation" => self.era2.reputation,
            "techs" => self.era2.progression.unlocked_techs.len() as u64,
            _ => 0,
        }
    }

    fn check_era2_inspirations(&mut self) {
        let all_masters_unlocked = self.era2.livestock.master_aniu_unlocked
            && self.era2.cellar.master_brewer_unlocked
            && self.era2.kitchen.master_chef_unlocked
            && self.era2.crafts.master_embroiderer_unlocked
            && self.era2.greenhouse.master_florist_unlocked
            && self.era2.commerce.master_accountant_unlocked;
        let (_, _, combo_name, _) =
            kitchen_active_multipliers(&self.era2.kitchen, self.tea.remaining_secs > 0.0);
        let max_barn_tier = self.era2.livestock.barns.iter().map(|b| b.tier).max().unwrap_or(1);
        let unlocked_zones = self.era2.greenhouse.zones.iter().filter(|z| z.unlocked).count();
        let has_engraved = self.era2.crafts.engraved_stock.values().any(|&v| v > 0);
        let checks: [(&str, bool); 40] = [
            ("e2i_01", self.era2.trusteeship.total_manure_cycles >= 3),
            ("e2i_02", self.era2.livestock.total_animal_harvests >= 10),
            ("e2i_03", self.era2.livestock.discovered_shinies.len() >= 2),
            ("e2i_04", !self.era2.livestock.pureblood_certified.is_empty()),
            ("e2i_05", self.era2.livestock.barns.len() >= 2),
            ("e2i_06", self.era2.livestock.discovered_traits.len() >= 4),
            ("e2i_07", max_barn_tier >= 2),
            ("e2i_08", max_barn_tier >= 4),
            ("e2i_09", self.era2.livestock.discovered_traits.len() >= 12),
            ("e2i_10", self.era2.livestock.species_mastery.len() >= 12),
            ("e2i_11", self.era2.cellar.legendary_uncorked >= 1),
            ("e2i_12", self.era2.cellar.unlocked_barrels.len() >= 6),
            ("e2i_13", self.era2.cellar_warp_count >= 1),
            ("e2i_14", self.era2.cellar.total_uncorked >= 10),
            ("e2i_15", self.era2.kitchen.discovered_dishes.len() >= 10),
            ("e2i_16", self.era2.greenhouse.last_coffee_day > 0),
            ("e2i_17", self.era2.kitchen.total_cooked >= 15),
            ("e2i_18", self.era2.kitchen.discovered_dishes.len() >= 30),
            ("e2i_19", combo_name.is_some()),
            ("e2i_20", self.era2.workshops.total_batches >= 20),
            ("e2i_21", self.era2.workshops.total_oil_cake_returned >= 50.0),
            ("e2i_22", self.era2.workshops.perfect_batches >= 3),
            ("e2i_23", self.era2.crafts.total_crafted >= 20),
            ("e2i_24", self.era2.crafts.unlocked_dyes.len() >= 16),
            ("e2i_25", has_engraved),
            ("e2i_26", self.era2.greenhouse.apiary_stock.len() >= 6),
            ("e2i_27", self.era2.greenhouse.total_fragrances_distilled >= 10),
            ("e2i_28", unlocked_zones >= 1),
            ("e2i_29", unlocked_zones >= 3),
            ("e2i_30", self.era2.greenhouse.total_greenhouse_harvests >= 20),
            ("e2i_31", self.era2.greenhouse.cold_storage_tier >= 3),
            ("e2i_32", self.era2.greenhouse.unlocked_logistics.len() >= 8),
            ("e2i_33", self.era2.workshop_overdrive_secs > 0.0),
            ("e2i_34", self.era2.commerce.max_auction_mult >= 5),
            ("e2i_35", self.era2.workforce.total_capacity >= 20),
            ("e2i_36", self.era2.manor.unlocked_rooms.len() >= 4 && !self.era2.manor.active_style_sets().is_empty()),
            ("e2i_37", self.era2.manor.all_masters_grandmaster()),
            ("e2i_38", self.era2_active_synergies_count() >= 3),
            ("e2i_39", self.era2.progression.completed_trials.iter().any(|t| t == "trial_winter")),
            ("e2i_40", all_masters_unlocked),
        ];
        for (id, cond) in checks {
            if cond && !self.era2.progression.unlocked_inspirations.iter().any(|x| x == id) {
                self.era2.progression.unlocked_inspirations.push(id.to_string());
                if let Some(def) = default_era2_inspirations().into_iter().find(|i| i.id == id) {
                    self.push_event(format!("触发时代 2 隐藏灵感【{}】！", def.name), Some("fx_tech"));
                }
            }
        }
    }

    fn era2_trials(&self) -> Vec<Era2TrialDef> {
        let done = &self.era2.progression.completed_trials;
        vec![
            Era2TrialDef {
                id: "trial_winter".into(),
                name: "试炼 1：严冬断供演习".into(),
                desc: "维持温室燃料连续运转 ≥ 3600s".into(),
                reward_desc: "全庄园产出效率永久 +25%".into(),
                completed: done.contains(&"trial_winter".to_string()),
                can_complete: self.era2.greenhouse.continuous_fuel_secs >= 3_600.0,
            },
            Era2TrialDef {
                id: "trial_noble".into(),
                name: "试炼 2：贵族大采购大考".into(),
                desc: "累计交付贵族大单 ≥ 12 且口碑 ≥ 3000".into(),
                reward_desc: "全订单银币收益永久 +20%".into(),
                completed: done.contains(&"trial_noble".to_string()),
                can_complete: self.era2.commerce.total_noble_orders_completed >= 12
                    && self.era2.reputation >= 3_000,
            },
            Era2TrialDef {
                id: "trial_pureblood".into(),
                name: "试炼 3：百兽纯血大比拼".into(),
                desc: "闪光亚种 ≥ 3 且（纯血认证 ≥ 1 或血统词条 ≥ 12）".into(),
                reward_desc: "全牧场突变与产出永久 +30%".into(),
                completed: done.contains(&"trial_pureblood".to_string()),
                can_complete: self.era2.livestock.discovered_shinies.len() >= 3
                    && (!self.era2.livestock.pureblood_certified.is_empty()
                        || self.era2.livestock.discovered_traits.len() >= 12),
            },
        ]
    }

    pub fn era2_tech_panel(&self) -> Era2TechPanelDto {
        let all_techs = default_era2_techs();
        let total_tech_count = all_techs.len();
        let unlocked_tech_count = self.era2.progression.unlocked_techs.len();
        let mut seen_unclaimed_branches: Vec<String> = Vec::new();
        let techs = all_techs
            .into_iter()
            .filter_map(|t| {
                let unlocked = self.era2.progression.unlocked_techs.contains(&t.id);
                if !unlocked {
                    if seen_unclaimed_branches.iter().any(|b| b == &t.branch) {
                        return None;
                    }
                    seen_unclaimed_branches.push(t.branch.clone());
                }
                Some(Era2TechViewDto {
                    id: t.id,
                    name: t.name,
                    branch: t.branch,
                    branch_label: t.branch_label,
                    silver_cost: t.silver_cost,
                    speed_bonus_pct: t.speed_bonus_pct,
                    unlocked,
                })
            })
            .collect::<Vec<_>>();

        let all_milestones = default_era2_milestones();
        let total_milestone_count = all_milestones.len();
        let claimed_milestone_count = self.era2.progression.claimed_milestones.len();
        let mut seen_unclaimed_metrics: Vec<String> = Vec::new();
        let milestones = all_milestones
            .into_iter()
            .filter_map(|m| {
                let prog = self.era2_milestone_progress(&m.metric);
                let claimed = self.era2.progression.claimed_milestones.contains(&m.id);
                if !claimed {
                    if seen_unclaimed_metrics.iter().any(|k| k == &m.metric) {
                        return None;
                    }
                    seen_unclaimed_metrics.push(m.metric.clone());
                }
                Some(Era2MilestoneViewDto {
                    id: m.id,
                    title: m.title,
                    progress: prog.min(m.target),
                    target: m.target,
                    reward_silver: m.reward_silver,
                    reward_rep: m.reward_rep,
                    claimed,
                    claimable: !claimed && prog >= m.target,
                })
            })
            .collect::<Vec<_>>();

        Era2TechPanelDto {
            techs,
            unlocked_tech_count,
            total_tech_count,
            inspirations: default_era2_inspirations(),
            unlocked_inspirations: self.era2.progression.unlocked_inspirations.clone(),
            milestones,
            claimed_milestone_count,
            total_milestone_count,
            tech_speed_mult_pct: (self.era2.progression.tech_multiplier() * 100.0).round() as u32,
        }
    }

    pub fn era2_compendium_panel(&self) -> Era2CompendiumPanelDto {
        let (discovered_total, total_entries) = self.era2_compendium_counts();
        let hinted_total = self.era2.progression.hinted_entries.len();
        let clues = default_era2_clues()
            .into_iter()
            .map(|(id, name)| Era2ClueDef {
                id: id.to_string(),
                name: name.to_string(),
                count: self.era2.progression.clue_counts.get(id).copied().unwrap_or(0),
            })
            .collect();
        let trials = self.era2_trials();
        let trials_done = trials.iter().filter(|t| t.completed).count();
        let rep = self.era2.reputation as usize;
        let techs = self.era2.progression.unlocked_techs.len();
        let silver_ok = self.era2.silver_coins.to_f64_clamped() >= EXPO_SILVER_COST as f64;

        let requirements = vec![
            ExpoRequirementDto {
                label: "庄园口碑".into(),
                current: rep,
                target: EXPO_REQUIRED_REP as usize,
                met: rep >= EXPO_REQUIRED_REP as usize,
            },
            ExpoRequirementDto {
                label: "时代 2 工艺科技".into(),
                current: techs,
                target: EXPO_REQUIRED_TECHS,
                met: techs >= EXPO_REQUIRED_TECHS,
            },
            ExpoRequirementDto {
                label: "时代 2 手账图鉴".into(),
                current: discovered_total,
                target: EXPO_REQUIRED_COMPENDIUM,
                met: discovered_total >= EXPO_REQUIRED_COMPENDIUM,
            },
            ExpoRequirementDto {
                label: "时代专属试炼".into(),
                current: trials_done,
                target: EXPO_REQUIRED_TRIALS,
                met: trials_done >= EXPO_REQUIRED_TRIALS,
            },
        ];
        let can_complete_expo = !self.era2.progression.expo_completed
            && requirements.iter().all(|r| r.met)
            && silver_ok;

        Era2CompendiumPanelDto {
            discovered_total,
            hinted_total,
            total_entries,
            bonus_pct: 100 + (discovered_total as u32) * 2,
            categories: self.era2_compendium_categories(),
            clues,
            trials,
            expo_completed: self.era2.progression.expo_completed,
            can_complete_expo,
            expo_silver_cost: EXPO_SILVER_COST,
            era3_ready: self.era2.progression.era3_ready,
            requirements,
        }
    }

    fn active_era_label(&self) -> &'static str {
        if self.era6.unlocked {
            "时代 6·人类文明"
        } else if self.era5.unlocked {
            "时代 5·铁血邦国"
        } else if self.era4.unlocked {
            "时代 4·商业城镇"
        } else if self.era3.unlocked {
            "时代 3·繁荣村庄"
        } else if self.era2.unlocked {
            "时代 2·自给家园"
        } else {
            "时代 1·荒野农耕"
        }
    }

    fn active_currency_label(&self) -> &'static str {
        if self.era6.unlocked {
            "全球信用点"
        } else if self.era5.unlocked {
            "国库金镑"
        } else if self.era4.unlocked {
            "商埠金币"
        } else if self.era3.unlocked {
            "村镇通宝"
        } else if self.era2.unlocked {
            "庄园银币"
        } else {
            "铜钱"
        }
    }

    pub fn is_heirloom_eligible(&self, slot_id: &str) -> bool {
        match slot_id {
            "e1_bonsai" => self.bonsai.stage >= 4,
            "e1_companion" => self.companions_state.companions.iter().any(|c| c.unlocked),
            "e1_fish_king" => self.fishing.discovered_fish.len() >= 10,
            "e1_dual_gold_crop" => self.genetics.total_breeds >= 1,
            "e2_vintage_168h" => self.era2.cellar.legendary_uncorked >= 1,
            "e2_pure_mutant" => !self.era2.livestock.discovered_shinies.is_empty(),
            "e2_gold_craft" => !self.era2.crafts.engraved_stock.is_empty(),
            "e2_grand_lord" => self.era2.progression.expo_completed,
            "e3_relic_set" => self.era3.research.repaired_relics.len() >= 6,
            "e3_steel_gear" => self.era3.metallurgy.gold_gear_count >= 1,
            "e3_pleasure_boat" => {
                self.era3.shipping.owned_ships.iter().any(|s| s == "ship_10")
                    || self.era3.shipping.owned_ships.len() >= 6
            }
            "e3_town_medal" => self.era3.militia.max_stage_cleared >= 40,
            "e4_guild_box" => self.era4.unlocked && self.era4.guilds.total_master_crafts >= 1,
            "e4_script_stele" => self.era4.unlocked && self.era4.scripting.total_triggers >= 1,
            "e4_capital_seal" => self.era4.unlocked && self.era4.prestige.reincarnation_count >= 1,
            "e4_jade_seal" => self.era4.unlocked && self.era4.progression.founding_expo_completed,
            "e5_peace_treaty" => {
                self.era5.unlocked
                    && self
                        .era5
                        .cabinet_diplomacy
                        .neighbors
                        .values()
                        .any(|n| n.assimilated)
            }
            "e5_gold_compass" => {
                self.era5.unlocked && !self.era5.voyage_frontier.discovered_islands.is_empty()
            }
            "e5_wonder_stone" => {
                self.era5.unlocked && self.era5.wonders.completed_wonders_count() >= 1
            }
            "e5_empire_badge" => {
                self.era5.unlocked && self.era5.voyage_frontier.has_unification_emblem
            }
            "e6_future_crop" => {
                self.era6.unlocked && !self.era6.farm_university.fused_super_crops.is_empty()
            }
            "e6_zero_carbon" => {
                self.era6.unlocked && self.era6.grid_compute.zero_carbon_utopia_active
            }
            "e6_spark_tower" => {
                self.era6.unlocked && self.era6.wonders_spark.spark_tower_completed()
            }
            "e6_multiverse_dial" => {
                self.era6.unlocked && self.era6.council_forces.has_multiverse_full_coords
            }
            _ => false,
        }
    }

    fn ready_heirloom_slots(&self) -> Vec<&'static crate::heirloom::HeirloomDef> {
        heirloom_catalog()
            .iter()
            .filter(|def| {
                !self.heirlooms.iter().any(|h| h.slot_id == def.slot_id)
                    && self.is_heirloom_eligible(def.slot_id)
            })
            .collect()
    }

    fn heirloom_metadata_summary(&self, slot_id: &str) -> String {
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let weather = self.weather.current.name();
        match slot_id {
            "e1_bonsai" => format!(
                "节气 {}·{} · 盆景 {} 阶",
                term.name, weather, self.bonsai.stage
            ),
            "e1_companion" => format!(
                "节气 {}·{} · 已领养 {} 位伴侣",
                term.name,
                weather,
                self.companions_state.companions.iter().filter(|c| c.unlocked).count()
            ),
            "e1_fish_king" => format!(
                "节气 {}·{} · 鱼类图鉴 {}/64",
                term.name,
                weather,
                self.fishing.discovered_fish.len()
            ),
            "e1_dual_gold_crop" => format!(
                "节气 {}·{} · 育种完成 {} 次",
                term.name, weather, self.genetics.total_breeds
            ),
            "e2_vintage_168h" => format!(
                "7阶传世孤品出窖 {} 桶 · 庄园口碑 {}",
                self.era2.cellar.legendary_uncorked, self.era2.reputation
            ),
            "e2_pure_mutant" => format!(
                "闪光异色亚种 {} 种 · 牧舍 {} 座",
                self.era2.livestock.discovered_shinies.len(),
                self.era2.livestock.barns.len()
            ),
            "e2_gold_craft" => format!(
                "工艺品累计制作 {} 件 · 双词条铭刻",
                self.era2.crafts.total_crafted
            ),
            "e2_grand_lord" => format!(
                "金秋庄园博览会通关 · 庄园口碑 {}",
                self.era2.reputation
            ),
            "e3_relic_set" => format!(
                "远古圣物修复 {} 件 · 学堂 Lv.{}",
                self.era3.research.repaired_relics.len(),
                self.era3.research.academy_level
            ),
            "e3_steel_gear" => format!(
                "锻造金词条装备 {} 件 · 最高 {} 阶",
                self.era3.metallurgy.gold_gear_count, self.era3.metallurgy.highest_equip_tier
            ),
            "e3_pleasure_boat" => format!(
                "内河船队 {}/10 艘 · 民心 {}%",
                self.era3.shipping.owned_ships.len(),
                self.era3.civic.morale_pct.round() as u32
            ),
            "e3_town_medal" => format!(
                "民兵清剿通关 {}/40 关 · 村镇人口 {}",
                self.era3.militia.max_stage_cleared, self.era3.workforce.total_capacity
            ),
            "e4_guild_box" => format!(
                "大师秘方制作 {} 件 · 六大行会均级 {:.1}",
                self.era4.guilds.total_master_crafts,
                self.era4.guilds.average_guild_level()
            ),
            "e4_script_stele" => format!(
                "极客脚本触发 {} 次 · 并发槽 {}/14",
                self.era4.scripting.total_triggers,
                self.era4.scripting.max_slots()
            ),
            "e4_capital_seal" => format!(
                "薪火传承 {} 轮 · 地形徽章 {}/6",
                self.era4.prestige.reincarnation_count,
                self.era4.prestige.completed_terrain_badges.len()
            ),
            "e4_jade_seal" => format!(
                "立国大考通关 · 城镇市民 {}",
                self.era4.workforce.total_capacity
            ),
            "e5_peace_treaty" => format!(
                "和平同化 {} 个邻国 · 软实力 {:.0}",
                self.era5
                    .cabinet_diplomacy
                    .neighbors
                    .values()
                    .filter(|n| n.assimilated)
                    .count(),
                self.era5.total_soft_power_earned
            ),
            "e5_gold_compass" => format!(
                "远洋探索 {}/40 座奇遇岛 · 远洋航次 {}",
                self.era5.voyage_frontier.discovered_islands.len(),
                self.era5.voyage_frontier.completed_voyages
            ),
            "e5_wonder_stone" => format!(
                "世界奇观落成 {}/2 · 大工程 {}/6",
                self.era5.wonders.completed_wonders_count(),
                self.era5.wonders.completed_megaprojects_count()
            ),
            "e5_empire_badge" => format!(
                "铁血边疆首通 {}/100 关 · 帝国编制 {}",
                self.era5.voyage_frontier.max_stage_cleared,
                self.era5.workforce.total_capacity
            ),
            "e6_future_crop" => format!(
                "超级基因作物 {}/30 种 · 垂直农场 {} 层",
                self.era6.farm_university.fused_super_crops.len(),
                self.era6.farm_university.vertical_farm_layers
            ),
            "e6_zero_carbon" => format!(
                "零碳乌托邦达成 · 碳捕捉塔 {} 座",
                self.era6.grid_compute.carbon_capture_towers
            ),
            "e6_spark_tower" => format!(
                "文明火种塔 {}/12 阶封顶 · 奇点冲榜 {:.0}",
                self.era6.wonders_spark.spark_tower.completed_stages,
                self.era6.wonders_spark.singularity_rank_score
            ),
            "e6_multiverse_dial" => format!(
                "150 关禁区全通 · 已破译异界坐标 {}/4",
                self.era6.wonders_spark.decoded_coordinates.len()
            ),
            _ => format!("节气 {}·{}", term.name, weather),
        }
    }

    pub fn seal_heirloom(&mut self, slot_id: &str, custom_name: &str) -> Result<String, String> {
        let Some(def) = find_heirloom_def(slot_id) else {
            return Err(format!("未知传家宝席位：{slot_id}"));
        };
        if self.heirlooms.iter().any(|h| h.slot_id == slot_id) {
            return Err(format!("【{}】已封存为传家宝", def.title));
        }
        if self.heirlooms.len() >= MAX_HEIRLOOMS {
            return Err(format!("传家宝席位已达上限 {MAX_HEIRLOOMS}/24"));
        }
        if !self.is_heirloom_eligible(slot_id) {
            return Err(format!("尚未达成【{}】封存条件：{}", def.title, def.condition_desc));
        }
        let trimmed = custom_name.trim();
        let final_name = if trimmed.is_empty() {
            def.default_name.to_string()
        } else {
            trimmed.chars().take(24).collect()
        };
        let summary = self.heirloom_metadata_summary(slot_id);
        let slot = HeirloomSlot {
            slot_id: def.slot_id.to_string(),
            era: def.era,
            custom_name: final_name.clone(),
            sealed_at_ts: self.last_tick_ms,
            metadata_summary: summary.clone(),
            resonance_tags: def.resonance_tags.iter().map(|t| (*t).to_string()).collect(),
        };
        self.heirlooms.push(slot);
        let msg = format!("✨ 永久封存时代 {} 传家宝「{}」（{}）", def.era, final_name, def.title);
        push_chronicle(
            &mut self.chronicles,
            ChronicleEntry {
                ts_ms: self.last_tick_ms,
                era: def.era,
                tag: "heirloom".to_string(),
                text: format!("{msg} · {summary}"),
            },
        );
        self.push_event(msg.clone(), Some("fx_unlock"));
        Ok(msg)
    }

    pub fn heirloom_chronicle_panel(&self) -> HeirloomChroniclePanelDto {
        let slots: Vec<HeirloomSlotViewDto> = heirloom_catalog()
            .iter()
            .map(|def| {
                if let Some(sealed) = self.heirlooms.iter().find(|h| h.slot_id == def.slot_id) {
                    HeirloomSlotViewDto {
                        slot_id: def.slot_id.to_string(),
                        era: def.era,
                        title: def.title.to_string(),
                        default_name: def.default_name.to_string(),
                        condition_desc: def.condition_desc.to_string(),
                        status: "sealed".to_string(),
                        custom_name: Some(sealed.custom_name.clone()),
                        sealed_at_ts: Some(sealed.sealed_at_ts),
                        metadata_summary: Some(sealed.metadata_summary.clone()),
                        resonance_tags: sealed.resonance_tags.clone(),
                    }
                } else {
                    let ready = self.is_heirloom_eligible(def.slot_id);
                    HeirloomSlotViewDto {
                        slot_id: def.slot_id.to_string(),
                        era: def.era,
                        title: def.title.to_string(),
                        default_name: def.default_name.to_string(),
                        condition_desc: def.condition_desc.to_string(),
                        status: if ready { "ready" } else { "locked" }.to_string(),
                        custom_name: None,
                        sealed_at_ts: None,
                        metadata_summary: None,
                        resonance_tags: def.resonance_tags.iter().map(|t| (*t).to_string()).collect(),
                    }
                }
            })
            .collect();
        let ready_to_seal_count = slots.iter().filter(|s| s.status == "ready").count();
        let resonances: Vec<HeirloomResonanceViewDto> = resonance_catalog()
            .iter()
            .map(|r| {
                let active = r
                    .required_slot_ids
                    .iter()
                    .all(|req| self.heirlooms.iter().any(|h| h.slot_id == *req));
                HeirloomResonanceViewDto {
                    id: r.id.to_string(),
                    name: r.name.to_string(),
                    inscription: r.inscription.to_string(),
                    effect_desc: r.effect_desc.to_string(),
                    required_slot_ids: r.required_slot_ids.iter().map(|s| (*s).to_string()).collect(),
                    active,
                }
            })
            .collect();
        let active_res = active_resonance_count(&self.heirlooms);
        let warm_bonus_pct = ((warm_multiplier(&self.heirlooms) - 1.0) * 100.0).round() as u32;
        HeirloomChroniclePanelDto {
            slots,
            resonances,
            active_resonance_count: active_res,
            warm_bonus_pct,
            manor_comfort_bonus: era1_manor_comfort_bonus(&self.heirlooms),
            ready_to_seal_count,
            lineages: self.companion_lineages.clone(),
            chronicles: self.chronicles.iter().rev().cloned().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_skew_negative_delta_is_clamped() {
        let mut engine = GameEngine::new(100_000);
        let report = engine.tick(50_000).expect("clock skew emits report");
        assert!(report.clock_skew_detected);
        let snap = engine.export_snapshot();
        assert_eq!(snap.last_tick_ms, 100_000);
        assert_eq!(snap.revision, 0);
    }

    #[test]
    fn offline_48h_step_runs_deterministically() {
        let mut a = GameEngine::new(0);
        let mut b = GameEngine::new(0);
        a.tick(48 * 3600 * 1000);
        b.tick(48 * 3600 * 1000);
        assert_eq!(a.export_snapshot().resources, b.export_snapshot().resources);
    }

    #[test]
    fn offline_catchup_accumulates_flux_and_perennial_age() {
        let mut engine = GameEngine::new(0);
        let report = engine
            .tick(4 * 3600 * 1000)
            .expect("4h offline must produce report");
        assert!(!report.clock_skew_detected);
        assert!((report.flux_gained_secs - 3600.0).abs() < 1e-6);
        assert_eq!(report.steps_executed, 240);
        let snap = engine.export_snapshot();
        assert!((snap.perennial_age_secs - 14400.0).abs() < 1e-6);
    }

    #[test]
    fn consume_offline_flux_boosts_resources() {
        let mut engine = GameEngine::new(0);
        engine.tick(4 * 3600 * 1000);
        let before = engine.export_snapshot().resources["wheat"].to_f64_clamped();
        engine.apply_command(GameCommand::ConsumeOfflineFlux { secs: 300.0 });
        let after = engine.export_snapshot().resources["wheat"].to_f64_clamped();
        assert!(after > before);
        assert!((engine.export_snapshot().offline_flux_secs - 3300.0).abs() < 1e-6);
    }

    #[test]
    fn farming_unlock_and_harvest_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        engine.tick(600_000);
        let res = engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(res.ok);
        assert!(engine.inventory_panel().used_count > 0);
        let sell = engine.apply_command(GameCommand::SellAll { category: None });
        assert!(sell.ok);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(1_000.0));
        let unlock = engine.apply_command(GameCommand::UnlockPlot);
        assert!(unlock.ok);
        assert!(engine.farming_panel().reclaim_active.is_some());
        engine.tick(950_000);
        assert_eq!(engine.farming_panel().plots.len(), 2);
    }

    #[test]
    fn tech_unlock_fishing_and_task_claim_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(1_800_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(2_400_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });
        let tech = engine.apply_command(GameCommand::UnlockTech {
            tech_id: "t_farm_1".into(),
        });
        assert!(tech.ok);
        assert_eq!(engine.tech_panel().unlocked_tech_count, 1);
        assert!(engine.fishing_panel().total_catches > 0);
    }

    #[test]
    fn inventory_lock_upgrade_and_l2_progressive_unlock_work() {
        let mut engine = GameEngine::new(0);
        let initial_actions: Vec<String> = engine
            .drawer_quick()
            .quick_actions
            .into_iter()
            .map(|a| a.id)
            .collect();
        assert_eq!(
            initial_actions,
            vec!["harvest_all", "irrigate_all", "sell_warehouse"]
        );

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(1_800_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(2_400_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        let inv = engine.inventory_panel();
        let first_id = inv.items[0].item_id.clone();
        assert!(engine
            .apply_command(GameCommand::ToggleItemLock {
                item_id: first_id.clone()
            })
            .ok);
        let sell_locked = engine.apply_command(GameCommand::SellItem {
            item_id: first_id.clone(),
            amount: 0,
        });
        assert!(!sell_locked.ok);
        assert!(engine
            .apply_command(GameCommand::ToggleItemLock { item_id: first_id })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SellAll { category: None })
            .ok);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(1_000.0));
        assert!(engine.apply_command(GameCommand::UpgradeWarehouse).ok);
        assert_eq!(engine.inventory_panel().capacity, 400);

        let progressed_actions: Vec<String> = engine
            .drawer_quick()
            .quick_actions
            .into_iter()
            .map(|a| a.id)
            .collect();
        assert!(progressed_actions.contains(&"claim_all_tasks".to_string()));
        assert!(progressed_actions.contains(&"open_bottle".to_string()));
    }

    #[test]
    fn offline_48h_performance_under_250ms() {
        let mut engine = GameEngine::new(0);
        let start = std::time::Instant::now();
        engine.tick(48 * 3600 * 1000);
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 250,
            "48h offline simulation took too long: {elapsed:?}"
        );
    }

    #[test]
    fn balance_14_day_curve_stays_within_target_band() {
        let mut engine = GameEngine::new(0);
        let mut now_ms: i64 = 0;
        let mut day1_techs = 0usize;

        for day in 1..=14 {
            for _ in 0..8 {
                engine.apply_command(GameCommand::UpgradeHousing);
                engine.apply_command(GameCommand::FillWorkforce {
                    node_id: "farming".into(),
                });
                engine.apply_command(GameCommand::PulseFocus { active_secs: 60.0 });
                now_ms += 3_600 * 1000;
                engine.tick(now_ms);
                engine.apply_command(GameCommand::HarvestAll {
                    node_group: "farming".into(),
                });
                engine.apply_command(GameCommand::SellAll { category: None });
                engine.apply_command(GameCommand::IrrigateAll);
                engine.apply_command(GameCommand::OpenBottle);
                for t in engine.progression_panel().tasks {
                    if t.claimable {
                        engine.apply_command(GameCommand::ClaimTask { task_id: t.task_id });
                    }
                }
                if engine.farming_panel().can_unlock_more {
                    engine.apply_command(GameCommand::UnlockPlot);
                }
                engine.apply_command(GameCommand::ReclaimIdleWorkforce);
                if engine.farming_panel().reclaim_active.is_some() {
                    engine.apply_command(GameCommand::FillWorkforce {
                        node_id: "reclaim".into(),
                    });
                }
                engine.apply_command(GameCommand::FillWorkforce {
                    node_id: "farming".into(),
                });
                for s in engine.fishing_panel().spots {
                    if !s.unlocked {
                        engine.apply_command(GameCommand::SelectFishingSpot { spot_id: s.id });
                    }
                }
                for tech in engine.progression_panel().techs {
                    if !tech.unlocked {
                        engine.apply_command(GameCommand::UnlockTech { tech_id: tech.id });
                    }
                }
            }
            now_ms += 16 * 3_600 * 1000;
            engine.tick(now_ms);
            engine.apply_command(GameCommand::ConsumeOfflineFlux { secs: 1800.0 });
            if day == 1 {
                day1_techs = engine.progression_panel().unlocked_tech_count;
            }
        }

        let prog = engine.progression_panel();
        let rate = engine.current_rate_f64();
        assert!(day1_techs < 80, "Day 1 should not finish all 80 techs: {day1_techs}");
        assert!(rate.is_finite() && rate >= 500.0 && rate <= 500_000.0, "unexpected Day 14 rate: {rate}");
        assert!(prog.mastery_global_level >= 5 && prog.mastery_global_level <= 95, "unexpected mastery lv: {}", prog.mastery_global_level);
    }

    #[test]
    fn drawer_quick_caps_events_at_five() {
        let mut engine = GameEngine::new(1_000);
        for _ in 0..7 {
            engine.apply_command(GameCommand::HarvestAll {
                node_group: "farming".into(),
            });
        }
        engine.apply_command(GameCommand::ToggleAutoReplant);
        engine.apply_command(GameCommand::ActivateFocusOverdrive);
        let drawer = engine.drawer_quick();
        assert_eq!(drawer.recent_events.len(), 5);
        assert!(!drawer.auto_replant);
        assert_eq!(drawer.hud.focus_pct, 100);
    }

    #[test]
    fn m1_land_tier_intercrop_weather_defense_and_insects_work() {
        let mut engine = GameEngine::new(0);
        assert_eq!(engine.farming_panel().catalog.len(), 42);
        assert_eq!(engine.ecology_panel().total_count, 40);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(7_200_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });

        // Build weather defense & upgrade plot 1 tier to 熟地, then enable 稻田养鱼
        assert!(engine
            .apply_command(GameCommand::BuildWeatherDefense {
                defense_id: "reservoir".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::UpgradePlotTier { plot_id: 1 })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetIntercrop {
                plot_id: 1,
                intercrop: "rice_fish".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ApplyGreenManure { plot_id: 1 })
            .ok);

        engine.tick(7_800_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(engine.ecology_panel().rice_fish_harvests >= 1);
    }

    #[test]
    fn m2_baits_foraging_and_companions_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        assert_eq!(engine.fishing_panel().spots.len(), 7);
        assert_eq!(engine.fishing_panel().total_fish_count, 64);
        assert_eq!(engine.fishing_panel().baits.len(), 10);
        assert_eq!(engine.foraging_panel().zones.len(), 6);
        assert_eq!(engine.foraging_panel().total_item_count, 54);
        assert_eq!(engine.companions_panel().companions.len(), 3);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(600_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "foraging".into(),
        });
        engine.tick(1_200_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(5_000.0));

        assert!(engine
            .apply_command(GameCommand::ApplyBait {
                bait_id: "corn_mash".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::UnlockCompanion {
                companion_id: "farm_dog".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::FeedCompanion {
                companion_id: "farm_dog".into(),
            })
            .ok);
        assert!(engine.foraging_panel().total_forages > 0);
        assert_eq!(engine.companions_panel().companions[0].level, 2);
    }

    #[test]
    fn m3_tools_totems_and_tea_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        let craft0 = engine.craft_panel();
        assert_eq!(craft0.tools.tools.len(), 6);
        assert_eq!(craft0.totem_grid.totems.len(), 12);
        assert_eq!(craft0.tea.teas.len(), 16);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(7_200_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "forging".into(),
        });

        assert!(engine
            .apply_command(GameCommand::UpgradeTool {
                tool_id: "hoe".into(),
            })
            .ok);
        engine.tick(7_350_000); // finish 120s forge queue
        assert_eq!(engine.craft_panel().tools.tools[0].tier, 1);
        assert!(engine
            .apply_command(GameCommand::ReforgeTool {
                tool_id: "hoe".into(),
            })
            .ok);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(5_000.0));
        assert!(engine
            .apply_command(GameCommand::UnlockTotem {
                totem_id: "sun_totem".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::PlaceTotem {
                slot: 4,
                totem_id: Some("sun_totem".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BrewTea {
                tea_id: "calm_offline_tea".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BrewTea {
                tea_id: "green_tea".into(),
            })
            .ok);
        let craft1 = engine.craft_panel();
        assert_eq!(craft1.tea.active_tea_name.as_deref(), Some("安神离线茶"));
        assert_eq!(craft1.tea.second_tea_name.as_deref(), Some("清心绿茶"));

        assert!(engine.apply_command(GameCommand::BuildInsectTrap).ok);
        engine.tick(4_500_000);
        if let Some(first_ins) = engine
            .ecology_panel()
            .insects
            .into_iter()
            .find(|i| i.discovered)
        {
            assert!(engine
                .apply_command(GameCommand::EquipInsectAura {
                    slot: 0,
                    insect_id: Some(first_ins.id),
                })
                .ok);
        }
    }

    #[test]
    fn m4_genetics_bonsai_and_events_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        let wonder0 = engine.wonder_panel();
        assert_eq!(wonder0.genetics.genes.len(), 24);

        assert!(engine
            .apply_command(GameCommand::StartBreeding {
                parent_a: "wheat".into(),
                parent_b: "soybean".into(),
            })
            .ok);
        // 0 workers on breeding: progress remains 0.
        engine.tick(300_000);
        assert_eq!(engine.wonder_panel().genetics.progress_pct, 0);

        // Allocate 1 worker to breeding -> completes breeding after ticking.
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "breeding".into(),
                delta: 1,
            })
            .ok);
        engine.tick(1_000_000);
        assert!(engine.apply_command(GameCommand::ClaimBreeding).ok);
        assert_eq!(engine.wonder_panel().genetics.unlocked_count, 1);

        assert!(engine
            .apply_command(GameCommand::PlaceWeatherGuess {
                weather_kind: "hint".into(),
            })
            .ok);
        assert!(engine.wonder_panel().events.guessed_weather_name.is_some());

        // 3-slot pure companionship bonsai (free nurture, 0 coin cost)
        assert_eq!(engine.wonder_panel().bonsai.slots.len(), 3);
        assert_eq!(engine.wonder_panel().bonsai.nurture_cost, 0);
        assert!(engine.apply_command(GameCommand::NurtureBonsai).ok);

        // Tree grafting
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(20_000.0));
        assert!(engine
            .apply_command(GameCommand::GraftTrees {
                tree_a: "apple_tree".into(),
                tree_b: "peach_tree".into(),
            })
            .ok);
        assert_eq!(engine.wonder_panel().genetics.grafts.len(), 1);

        // Clue reveal & overflow conversion
        engine.compendium_state.add_clue("clue_farm", 1);
        assert!(engine
            .apply_command(GameCommand::UseClue {
                clue_id: "clue_farm".into(),
            })
            .ok);
        assert!(engine.compendium_endgame_panel().compendium.hinted_total >= 1);
    }

    #[test]
    fn m5_inspirations_milestones_compendium_and_festival_work() {
        let mut engine = GameEngine::new(0);
        assert_eq!(engine.tech_panel().total_tech_count, 80);
        assert_eq!(engine.tech_panel().inspirations.len(), 20);
        assert_eq!(engine.tasks_panel().milestones.len(), 8);
        assert_eq!(engine.tasks_panel().total_milestones_count, 80);
        assert_eq!(engine.compendium_endgame_panel().compendium.total_entries, 264);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(1_800_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(2_400_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(engine
            .tech_panel()
            .inspirations
            .iter()
            .any(|i| i.id == "insp_first_harvest" && i.unlocked));
        assert!(engine.apply_command(GameCommand::ClaimAllMilestones).ok);
    }

    #[test]
    fn v01_minimal_snapshot_migrates_cleanly_to_v02() {
        let legacy_json = r#"{
            "schema_version": 1,
            "revision": 12,
            "last_tick_ms": 100000,
            "focus_energy": 45.0,
            "offline_flux_secs": 300.0,
            "auto_replant": true,
            "skin_id": "ime",
            "unlocked_techs": ["t_farm_1"],
            "resources": {}
        }"#;
        let snap: SaveSnapshot = serde_json::from_str(legacy_json).expect("legacy v0.1 json parses");
        let mut engine = GameEngine::from_snapshot(snap).expect("legacy snapshot loads");
        engine.tick(160_000);
        assert_eq!(engine.tech_panel().unlocked_tech_count, 1);
        assert_eq!(engine.farming_panel().catalog.len(), 42);
    }

    #[test]
    fn v02_snapshot_migrates_cleanly_to_v021() {
        let v02_json = r#"{
            "schema_version": 1,
            "revision": 42,
            "last_tick_ms": 500000,
            "focus_energy": 85.0,
            "offline_flux_secs": 600.0,
            "auto_replant": true,
            "skin_id": "game",
            "unlocked_techs": ["t_farm_1", "t_soil_1"],
            "companions": {
                "companions": [
                    { "id": "farm_dog", "unlocked": true, "level": 3, "fetch_progress_secs": 10.0, "total_fetches": 2 },
                    { "id": "barn_cat", "unlocked": false, "level": 1, "fetch_progress_secs": 0.0, "total_fetches": 0 },
                    { "id": "crane", "unlocked": true, "level": 4, "fetch_progress_secs": 25.0, "total_fetches": 5 }
                ]
            },
            "tools": {
                "tools": [
                    { "id": "hoe", "tier": 2, "sharpness": 90.0, "affixes": ["sharp"], "locked_affixes": [] }
                ]
            },
            "bonsai": {
                "stage": 3,
                "exp": 120.0,
                "age_secs": 3600.0,
                "winter_immunity": false
            },
            "resources": {}
        }"#;
        let snap: SaveSnapshot = serde_json::from_str(v02_json).expect("v0.2 json parses");
        let mut engine = GameEngine::from_snapshot(snap).expect("v0.2 snapshot loads");
        engine.tick(560_000);

        let wf = engine.drawer_quick().workforce;
        assert!(wf.total_capacity >= 1);
        assert!(wf.allocated_total <= wf.total_capacity);

        let comp = engine.companions_panel();
        let heiyu = comp
            .companions
            .iter()
            .find(|c| c.id == "pigeon_heiyu")
            .expect("legacy crane migrates to pigeon_heiyu");
        assert!(heiyu.unlocked);
        assert_eq!(heiyu.level, 4);

        let wonder = engine.wonder_panel();
        assert_eq!(wonder.bonsai.slots.len(), 3);
        assert_eq!(wonder.bonsai.nurture_cost, 0);

        let cmp = engine.compendium_endgame_panel();
        assert!(!cmp.compendium.entries.is_empty());
        assert_eq!(cmp.compendium.clues.len(), 5);

        let farm = engine.farming_panel();
        assert_eq!(farm.irrigation_tier, 0);
        assert_eq!(farm.max_plots, 16);
    }

    #[test]
    fn all_six_era1_config_files_exist_and_parse() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("configs");
        let files = [
            "e1_population_housing.json",
            "e1_crops_trees.json",
            "e1_fishing.json",
            "e1_foraging_pets.json",
            "e1_tools_totems_tea.json",
            "e1_tasks_events.json",
            "e1_tech_compendium.json",
        ];
        for f in files {
            let text = std::fs::read_to_string(root.join(f))
                .unwrap_or_else(|e| panic!("missing config {f}: {e}"));
            let parsed: serde_json::Value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("invalid json {f}: {e}"));
            assert!(parsed.is_object(), "{f} must be a JSON object");
        }
    }

    #[test]
    fn focus_buffer_condensation_and_four_workflow_interfaces() {
        let mut engine = GameEngine::new(100_000);

        // Pulse focus to 100% (500s * 0.20 = 100%) and verify 1-minute buffer prevents decay.
        engine.apply_command(GameCommand::PulseFocus { active_secs: 500.0 });
        assert_eq!(engine.hud_summary().focus_pct, 100);

        // Step 40s (< 60s buffer): focus stays 100% and condenses workflow energy.
        engine.tick(140_000);
        let hud1 = engine.hud_summary();
        assert_eq!(hud1.focus_pct, 100);
        assert!(hud1.workflow_energy >= 1);

        // Advance another 140s (remaining 60s buffer expires and decays at 15%/min).
        engine.tick(280_000);
        let hud2 = engine.hud_summary();
        assert!(hud2.focus_pct <= 85, "expected focus decay <= 85, got {}", hud2.focus_pct);

        // Test 10-energy free tool reforge & 15-energy full tool enchant & 20-energy overdrive.
        for i in 1..=35 {
            engine.apply_command(GameCommand::PulseFocus { active_secs: 500.0 });
            engine.tick(280_000 + i * 120_000);
        }
        assert_eq!(engine.hud_summary().workflow_energy, 100);

        assert!(engine
            .apply_command(GameCommand::FocusReforgeTool {
                tool_id: "hoe".into()
            })
            .ok);
        assert!(engine.apply_command(GameCommand::FocusEnchantTools).ok);
        assert!(engine.drawer_quick().tool_enchant_secs > 0);
        assert!(engine.apply_command(GameCommand::ActivateFocusOverdrive).ok);
        assert!(engine.hud_summary().overdrive_secs > 0);
    }

    #[test]
    fn workforce_allocation_and_housing_upgrade_work_in_engine() {
        let mut engine = GameEngine::new(100_000);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(2_000.0));

        assert_eq!(engine.hud_summary().workforce_capacity, 1);
        assert_eq!(engine.hud_summary().workforce_idle, 1);

        assert!(engine.apply_command(GameCommand::UpgradeHousing).ok);
        assert_eq!(engine.hud_summary().workforce_capacity, 2);

        assert!(engine
            .apply_command(GameCommand::FillWorkforce {
                node_id: "farming".into()
            })
            .ok);
        assert_eq!(engine.hud_summary().workforce_allocated, 2);
        assert_eq!(engine.hud_summary().workforce_idle, 0);

        assert!(engine.apply_command(GameCommand::ReclaimIdleWorkforce).ok);
        assert_eq!(engine.hud_summary().workforce_allocated, 0);
        assert_eq!(engine.hud_summary().workforce_idle, 2);
    }

    #[test]
    fn reclaim_pause_resumes_with_progress_irrigation_and_seeds_work() {
        let mut engine = GameEngine::new(0);
        engine.plots.push(PlotState {
            plot_id: 2,
            ..PlotState::default()
        });
        engine.plots.push(PlotState {
            plot_id: 3,
            ..PlotState::default()
        });
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(10_000_000.0));

        // Start reclaiming plot #4 (300s base, 1 worker auto-assigned)
        assert!(engine.apply_command(GameCommand::UnlockPlot).ok);
        engine.tick(150_000);
        let mid_pct = engine
            .farming_panel()
            .reclaim_active
            .expect("reclaim in progress")
            .progress_pct;
        assert!(mid_pct >= 45 && mid_pct < 100);

        // Withdraw worker -> progress pauses without losing elapsed time
        assert!(engine.apply_command(GameCommand::ReclaimIdleWorkforce).ok);
        engine.tick(250_000);
        assert_eq!(
            engine.farming_panel().reclaim_active.unwrap().progress_pct,
            mid_pct
        );

        // Re-assign worker -> completes plot #4
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "reclaim".into(),
                delta: 1
            })
            .ok);
        engine.tick(450_000);
        assert_eq!(engine.farming_panel().plots.len(), 4);

        // Upgrade irrigation to water well (tier 1) -> keeps moisture >= 65%
        assert!(engine.apply_command(GameCommand::UpgradeIrrigation).ok);
        assert_eq!(engine.farming_panel().irrigation_tier, 1);

        // Free radish seed fallback & market buy seed
        assert!(engine
            .apply_command(GameCommand::BuySeed {
                crop_id: "radish".into(),
                qty: 5
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuySeed {
                crop_id: "apple_tree".into(),
                qty: 2
            })
            .ok);
        assert_eq!(engine.inventory_panel().sapling_stock, 3);
    }

    #[test]
    fn fishing_and_foraging_require_allocated_workforce() {
        let mut engine = GameEngine::new(0);
        // 0 workers allocated to fishing/foraging: ticking 600s produces no progress or drops.
        engine.tick(600_000);
        assert_eq!(engine.fishing_panel().total_catches, 0);
        assert_eq!(engine.fishing_panel().cast_progress_pct, 0);
        assert_eq!(engine.foraging_panel().total_forages, 0);
        assert_eq!(engine.foraging_panel().progress_pct, 0);

        // Allocate 1 worker to fishing -> advances & catches fish.
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "fishing".into(),
                delta: 1,
            })
            .ok);
        engine.tick(1_200_000);
        assert!(engine.fishing_panel().total_catches > 0);
        assert_eq!(engine.foraging_panel().total_forages, 0);

        // Reclaim & allocate 1 worker to foraging -> advances & gathers items.
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "foraging".into(),
                delta: 1,
            })
            .ok);
        engine.tick(1_800_000);
        assert!(engine.foraging_panel().total_forages > 0);
    }

    #[test]
    fn harvest_plot_and_progressive_tabs_work() {
        let mut engine = GameEngine::new(0);
        let d0 = engine.drawer_quick();
        assert_eq!(d0.unlocked_tabs, vec!["farming", "inventory", "compendium"]);
        assert!(d0
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("任务旅人与竞猜")));
        assert!(!d0.era1_unlock_roadmap.is_empty());

        // Fresh save has 1 starter plot (#1). Reclaim plot #2 (30 coins, 30s) to test per-plot harvest.
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(200.0));
        assert!(engine.apply_command(GameCommand::UnlockPlot).ok);
        assert!(engine
            .apply_command(GameCommand::FillWorkforce {
                node_id: "reclaim".into(),
            })
            .ok);
        engine.tick(300_000);
        let farm0 = engine.farming_panel();
        assert_eq!(farm0.plots.len(), 2);
        assert!(farm0.plots[0].ready_count > 0);
        assert!(farm0.plots[1].ready_count > 0);

        // Harvest only plot #1; plot #2 remains ready.
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 1 }).ok);
        let farm1 = engine.farming_panel();
        assert_eq!(farm1.plots[0].ready_count, 0);
        assert!(farm1.plots[1].ready_count > 0);

        // Section 2.5 AND-lock: 1 harvest keeps "tasks" locked until total_harvests >= 15.
        let d1 = engine.drawer_quick();
        assert!(!d1.unlocked_tabs.contains(&"tasks".to_string()));
        assert!(d1
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("任务旅人与竞猜") && h.contains("1/15")));
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 2 }).ok);
        engine.total_harvests = 15;
        let d2 = engine.drawer_quick();
        assert!(d2.unlocked_tabs.contains(&"tasks".to_string()));
        assert!(!d2.unlocked_tabs.contains(&"fishing".to_string()));
        assert!(d2
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("溪畔垂钓")));
        engine.workforce.total_capacity = 2;
        engine.lifetime_coins_earned = 500.0;
        let d2b = engine.drawer_quick();
        assert!(!d2b.unlocked_tabs.contains(&"fishing".to_string()));
        engine.lifetime_coins_earned = 2_500.0;
        let d3 = engine.drawer_quick();
        assert!(d3.unlocked_tabs.contains(&"fishing".to_string()));
        assert!(d3
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("农学科技")));
    }

    #[test]
    fn farming_workforce_tending_and_auto_harvest_work() {
        let mut engine = GameEngine::new(0);
        // Add plots #2 and #3 so 1 worker tends 2 plots and leaves #3 untended.
        engine.plots.push(PlotState {
            plot_id: 2,
            ..PlotState::default()
        });
        engine.plots.push(PlotState {
            plot_id: 3,
            ..PlotState::default()
        });
        // 0 workers on farming: plots grow 1 cycle and stop at ready_count == 1 waiting for manual harvest.
        engine.tick(300_000);
        let f0 = engine.farming_panel();
        assert_eq!(f0.tend_capacity, 0);
        assert_eq!(f0.tended_plots_count, 0);
        for p in &f0.plots {
            assert_eq!(p.ready_count, 1);
            assert_eq!(p.progress_pct, 0);
            assert!(!p.tended);
        }

        // Manual harvest works instantly with 0 workers and resets only plot #1.
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 1 }).ok);
        assert_eq!(engine.farming_panel().plots[0].ready_count, 0);
        assert_eq!(engine.farming_panel().plots[1].ready_count, 1);

        // Allocate 1 worker to farming -> tends 2 plots (#1 & #2) and auto-harvests them over time.
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "farming".into(),
                delta: 1,
            })
            .ok);
        let f1 = engine.farming_panel();
        assert_eq!(f1.tend_capacity, 2);
        assert_eq!(f1.tended_plots_count, 2);
        assert!(f1.plots[0].tended && f1.plots[1].tended && !f1.plots[2].tended);

        let used_before = engine.inventory_panel().used_count;
        engine.tick(600_000);
        assert!(engine.inventory_panel().used_count > used_before);
        // Plot #3 remains untended and capped at ready_count == 1.
        assert_eq!(engine.farming_panel().plots[2].ready_count, 1);
    }

    #[test]
    fn early_travelers_gated_and_progressive_milestones_and_tech_prereqs_work() {
        let mut engine = GameEngine::new(0);
        // Travelers must NOT spawn before "tasks" tab is unlocked.
        engine.tick(3_600_000);
        assert!(engine.events_state.pending_traveler.is_none());
        assert!(!engine
            .drawer_quick()
            .quick_actions
            .iter()
            .any(|a| a.id == "resolve_traveler"));

        // Fresh rolling tasks never roll fishing or tech before unlocked.
        for t in &engine.active_tasks {
            assert!(!matches!(
                t.kind,
                MiniTaskKind::FishCount | MiniTaskKind::OpenBottleCount | MiniTaskKind::UnlockTechCount
            ));
        }

        // Progressive milestones: 8 metric chains => initially 8 visible (tier 1 only), total 80.
        let tp = engine.tasks_panel();
        assert_eq!(tp.total_milestones_count, 80);
        assert_eq!(tp.milestones.len(), 8);
        assert!(tp.milestones.iter().all(|m| m.id.ends_with("_1")));

        // Progressive techs: t_farm_2 hidden until t_farm_1 is unlocked, and cannot bypass prereq.
        let tech0 = engine.tech_panel();
        assert!(tech0.techs.iter().any(|t| t.id == "t_farm_1"));
        assert!(!tech0.techs.iter().any(|t| t.id == "t_farm_2"));
        assert!(!engine
            .apply_command(GameCommand::UnlockTech {
                tech_id: "t_farm_2".into(),
            })
            .ok);

        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(10_000.0));
        let base_before = engine.stats.evaluate("farming", 10.0);
        assert!(engine
            .apply_command(GameCommand::UnlockTech {
                tech_id: "t_farm_1".into(),
            })
            .ok);
        assert!(engine.tech_panel().techs.iter().any(|t| t.id == "t_farm_2"));
        assert!(engine
            .apply_command(GameCommand::UnlockTech {
                tech_id: "t_farm_2".into(),
            })
            .ok);
        // Additive stacking: +30% + 45% = +75% => 10.0 * 1.75 = 17.5
        let base_after = engine.stats.evaluate("farming", 10.0);
        assert!((base_after - base_before * 1.75).abs() < 1e-6);

        // Acyclic unlock order: craft unlocks before foraging (which needs stone hoe from craft).
        let roadmap = engine.era1_unlock_roadmap();
        let craft_idx = roadmap.iter().position(|r| r.tab_id == "craft").unwrap();
        let forage_idx = roadmap.iter().position(|r| r.tab_id == "foraging").unwrap();
        assert!(craft_idx < forage_idx);
    }

    #[test]
    fn v022_snapshot_migrates_cleanly_to_v03_era2() {
        let snap = SaveSnapshot::default();
        let mut val = serde_json::to_value(&snap).unwrap();
        val.as_object_mut().unwrap().remove("era2");
        let parsed: SaveSnapshot = serde_json::from_value(val).unwrap();
        let engine = GameEngine::from_snapshot(parsed).unwrap();
        assert!(!engine.era2_overview_panel().unlocked);
    }

    #[test]
    fn enter_era2_converts_silver_and_releases_workforce() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(10_000_000.0));
        snap.workforce.total_capacity = 10;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();

        let res = engine.apply_command(GameCommand::EnterEra2);
        assert!(res.ok);
        let ov = engine.era2_overview_panel();
        assert!(ov.unlocked);
        assert!(ov.silver_raw > 0.0 && ov.silver_raw <= ERA2_STARTING_SILVER_CAP);
        assert_eq!(ov.workforce.total_capacity, 10);
        assert!(engine.endgame.farm_manager_enabled);
    }

    #[test]
    fn era2_trusteeship_ratios_and_manure_feedback_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(2_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        assert!(!engine
            .apply_command(GameCommand::SetTrusteeshipRatios {
                feed_pct: 50,
                cellar_pct: 30,
                market_pct: 10,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetTrusteeshipRatios {
                feed_pct: 60,
                cellar_pct: 25,
                market_pct: 15,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetTrusteeshipSafetyFloor { floor: 15 })
            .ok);

        engine.tick(660_000);
        let tp = engine.era2_trusteeship_panel();
        assert_eq!(tp.feed_ratio_pct, 60);
        assert_eq!(tp.safety_stock_floor, 15);
        assert!(tp.manure_buff_active);
        assert!(tp.total_manure_cycles >= 1);
        assert_eq!(engine.farming_panel().plots[0].fertility_pct, 100);
    }

    #[test]
    fn era2_livestock_barns_tending_breeding_and_master_aniu_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // 0 pasture workers -> barn #1 stops at ready_count == 1 waiting for manual harvest
        engine.tick(180_000);
        let lp0 = engine.era2_livestock_panel();
        assert_eq!(lp0.tend_capacity, 0);
        assert_eq!(lp0.barns[0].ready_count, 1);
        assert!(engine.apply_command(GameCommand::HarvestBarn { barn_id: 1 }).ok);
        assert!(!engine.era2_livestock_panel().goods.is_empty());

        // Allocate 1 pasture worker -> tends up to 4 barns & auto-harvests
        assert!(engine
            .apply_command(GameCommand::AllocateEra2Workforce {
                node_id: "pasture".into(),
                delta: 1,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuildOrUpgradeBarn {
                barn_id: None,
                target_tier: 1,
            })
            .ok);
        engine.tick(300_000);
        let lp1 = engine.era2_livestock_panel();
        assert_eq!(lp1.barns.len(), 2);
        assert_eq!(lp1.tended_barns_count, 2);

        // Unlock Master Aniu (0 workforce cost)
        assert!(engine.apply_command(GameCommand::UnlockMasterAniu).ok);
        assert!(engine.era2_livestock_panel().master_aniu_enabled);

        // Level up species mastery to >= 10 via ticks, then breed & claim
        engine.tick(1_200_000);
        assert!(engine
            .apply_command(GameCommand::StartAnimalBreeding {
                species_id: "free_range_chicken".into(),
                use_catalyst: false,
            })
            .ok);
        engine.tick(5_400_000);
        assert!(engine.apply_command(GameCommand::ClaimAnimalBreeding).ok);
        let lp2 = engine.era2_livestock_panel();
        assert!(lp2.traits_discovered_count >= 1);
        assert!(engine.era2_overview_panel().reputation >= 25);
    }

    #[test]
    fn era2_craftsmanship_energy_and_focus_interfaces_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(2_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Pulse focus to >= 80% and tick to condense craftsmanship_energy
        for i in 0..8 {
            engine.apply_command(GameCommand::PulseFocus { active_secs: 60.0 });
            engine.tick((i + 1) * 500_000);
        }
        engine.era2.craftsmanship_energy = 120.0;
        assert!(engine.apply_command(GameCommand::Era2FocusOverdrive).ok);
        assert!(engine.apply_command(GameCommand::Era2FocusCellarWarp).ok);
        assert!(engine.apply_command(GameCommand::Era2FocusShinyCatalyst).ok);
        assert!(engine.apply_command(GameCommand::Era2FocusCraftEngrave).ok);
        let ov = engine.era2_overview_panel();
        assert_eq!(ov.craftsmanship_energy, 15);
        assert!(ov.workshop_overdrive_secs > 0);
        assert!(ov.breeding_shiny_catalyst_active);
        assert_eq!(ov.craft_engrave_charges, 1);
        assert_eq!(ov.cellar_warp_count, 1);
    }

    #[test]
    fn era2_workshops_84_recipes_and_oil_cake_return_work() {
        assert_eq!(default_workshop_recipes().len(), 84);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Allocate 2 workshop workers -> powers Mill Q1 & OilPress Q1
        assert!(engine
            .apply_command(GameCommand::AllocateEra2Workforce {
                node_id: "workshops".into(),
                delta: 2,
            })
            .ok);
        engine.era2.craftsmanship_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era2FocusOverdrive).ok);

        let feed_before = engine.era2_trusteeship_panel().raw_feed_supply_pool;
        engine.tick(300_000);
        let wp = engine.era2_workshops_panel();
        assert!(wp.total_batches >= 2);
        assert!(wp.perfect_batches >= 1);
        assert!(wp.total_oil_cake_returned >= 2);
        assert!(engine.era2_trusteeship_panel().raw_feed_supply_pool >= feed_before);

        assert!(engine
            .apply_command(GameCommand::UpgradeWorkshopQueues {
                workshop_id: "mill".into(),
            })
            .ok);
        assert_eq!(engine.era2_workshops_panel().buildings[0].unlocked_queues, 2);
    }

    #[test]
    fn era2_cellar_42_recipes_aging_warp_and_master_brewer_work() {
        assert_eq!(default_cellar_recipes().len(), 42);
        assert_eq!(default_barrel_types().len(), 6);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        assert!(engine
            .apply_command(GameCommand::AllocateEra2Workforce {
                node_id: "cellar".into(),
                delta: 1,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::LoadCellarSlot {
                slot_id: 1,
                recipe_id: "cellar_01".into(),
                barrel_id: None,
                target_tier: Some(2),
            })
            .ok);

        // Warp +3h -> reaches Tier 2 (10x / 3.0x) immediately
        engine.era2.craftsmanship_energy = 60.0;
        assert!(engine.apply_command(GameCommand::Era2FocusCellarWarp).ok);
        let cp = engine.era2_cellar_panel();
        assert!(cp.slots[0].current_tier >= 2);
        assert!(cp.slots[0].ready_to_uncork);

        let silver_before = engine.era2_overview_panel().silver_raw;
        assert!(engine.apply_command(GameCommand::UncorkCellarSlot { slot_id: 1 }).ok);
        assert!(engine.era2_overview_panel().silver_raw > silver_before);

        // Unlock Master Brewer (0 workforce cost; requires >= 5 uncorked)
        engine.era2.cellar.total_uncorked = 5;
        assert!(engine.apply_command(GameCommand::UnlockMasterBrewer).ok);
        assert!(engine.era2_cellar_panel().master_brewer_enabled);
    }

    #[test]
    fn era2_kitchen_68_dishes_12_combos_and_master_chef_work() {
        assert_eq!(default_dishes().len(), 68);
        assert_eq!(default_combo_sets().len(), 12);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Cook & eat dish_23 + dish_38 to trigger combo_03 (冬日暖胃宴 1.7x, no tea needed)
        engine.era2.kitchen.total_cooked = 15;
        assert!(engine.apply_command(GameCommand::UnlockMasterChef).ok);
        assert!(engine
            .apply_command(GameCommand::SelectKitchenDish {
                dish_id: "dish_23".into(),
            })
            .ok);
        engine.tick(300_000);
        assert!(engine
            .apply_command(GameCommand::SelectKitchenDish {
                dish_id: "dish_38".into(),
            })
            .ok);
        engine.tick(600_000);
        assert!(engine
            .apply_command(GameCommand::EatKitchenDish {
                slot: 1,
                dish_id: "dish_23".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::EatKitchenDish {
                slot: 2,
                dish_id: "dish_38".into(),
            })
            .ok);
        let kp = engine.era2_kitchen_panel();
        assert_eq!(kp.active_combo_name.as_deref(), Some("冬日暖胃宴"));
        assert!((kp.active_combo_mult - 1.7).abs() < 1e-6);
    }

    #[test]
    fn era2_crafts_16_dyes_48_items_engrave_and_master_embroiderer_work() {
        assert_eq!(default_natural_dyes().len(), 16);
        assert_eq!(default_craft_recipes().len(), 48);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        engine.era2.crafts.total_crafted = 12;
        assert!(engine.apply_command(GameCommand::UnlockMasterEmbroiderer).ok);
        assert!(engine
            .apply_command(GameCommand::UnlockNaturalDye {
                dye_id: "dye_01".into(),
            })
            .ok);
        engine.tick(300_000);
        let cp0 = engine.era2_crafts_panel();
        assert!(cp0.total_crafted >= 1);

        engine.era2.craftsmanship_energy = 30.0;
        assert!(engine.apply_command(GameCommand::Era2FocusCraftEngrave).ok);
        assert!(engine
            .apply_command(GameCommand::EngraveCraftGood {
                item_id: "craft_textile_01".into(),
            })
            .ok);
        let silver_before = engine.era2_overview_panel().silver_raw;
        assert!(engine.apply_command(GameCommand::SellAllCraftGoods).ok);
        assert!(engine.era2_overview_panel().silver_raw > silver_before);
    }

    #[test]
    fn era2_greenhouse_38_crops_14_honey_26_fragrances_and_auras_work() {
        assert_eq!(default_greenhouse_crops().len(), 38);
        assert_eq!(default_honey_products().len(), 14);
        assert_eq!(default_fragrances().len(), 26);
        assert_eq!(default_manor_auras().len(), 10);
        assert_eq!(default_logistics_facilities().len(), 8);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.era2.reputation = 100;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(100_000.0);
        engine.era2.reputation = 500;

        assert!(engine
            .apply_command(GameCommand::UnlockGreenhouseZone {
                zone_id: "tropical".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::UnlockGreenhouseZone {
                zone_id: "mediterranean".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleManorAura {
                aura_id: "aura_04".into(),
            })
            .ok);
        assert!(engine.apply_command(GameCommand::UnlockMasterFlorist).ok);

        engine.tick(7_800_000);
        let gp = engine.era2_greenhouse_panel();
        assert!(gp.total_greenhouse_harvests >= 1);
        assert!(gp.total_fragrances_distilled >= 2);
        assert!(gp.total_stock_count >= 3);
    }

    #[test]
    fn era2_cold_storage_logistics_and_daily_coffee_refill_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.era2.reputation = 100;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(10_000.0);

        assert!(engine.apply_command(GameCommand::UpgradeColdStorage).ok);
        assert!(engine
            .apply_command(GameCommand::BuildLogisticsFacility {
                facility_id: "log_01".into(),
            })
            .ok);
        assert_eq!(engine.era2_greenhouse_panel().cold_storage_tier, 1);
        assert_eq!(engine.era2_greenhouse_panel().logistics_speed_pct, 6);

        engine.era2.greenhouse.greenhouse_stock.insert("gh_coffee".into(), 1);
        assert!(engine.apply_command(GameCommand::DrinkGreenhouseCoffee).ok);
        assert_eq!(engine.hud_summary().focus_pct, 100);
        assert!(!engine.apply_command(GameCommand::DrinkGreenhouseCoffee).ok);
    }

    #[test]
    fn era2_commerce_120_orders_36_nobles_salons_and_auctions_work() {
        assert_eq!(crate::era2::commerce::default_order_templates().len(), 120);
        assert_eq!(crate::era2::commerce::default_noble_orders().len(), 36);
        assert_eq!(default_vips().len(), 12);
        assert_eq!(default_salon_themes().len(), 8);
        assert_eq!(default_auction_themes().len(), 12);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(10_000.0);
        engine.era2.trusteeship.raw_craft_supply_pool = 100.0;

        assert!(engine
            .apply_command(GameCommand::CompleteEra2Order {
                order_id: "ord_init_1".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::CompleteNobleOrder {
                order_id: "nob_01".into(),
            })
            .ok);
        engine.era2.commerce.total_orders_completed = 6;
        engine.era2.reputation = 40;
        assert!(engine.apply_command(GameCommand::StartTastingSalon).ok);
        assert!(engine.apply_command(GameCommand::StartPrivateAuction).ok);
        engine.era2.commerce.total_noble_orders_completed = 5;
        assert!(engine.apply_command(GameCommand::UnlockMasterAccountant).ok);

        let cp = engine.era2_commerce_panel();
        assert_eq!(cp.salons_completed, 1);
        assert_eq!(cp.auctions_completed, 1);
        assert!(!cp.last_auction_log.is_empty());
        assert!(cp.master_accountant_enabled);
    }

    #[test]
    fn era2_manor_8_rooms_52_furniture_48_rules_and_9_synergies_work() {
        assert_eq!(default_rooms().len(), 8);
        assert_eq!(default_style_sets().len(), 8);
        assert_eq!(default_furniture().len(), 52);
        assert_eq!(default_automation_rules().len(), 48);
        assert_eq!(default_partner_synergies().len(), 9);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(50_000.0);

        assert!(engine
            .apply_command(GameCommand::BuyFurniture {
                furniture_id: "furn_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::PromoteMaster {
                master_id: "aniu".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleMasterRule {
                rule_id: "rule_aniu_1".into(),
            })
            .ok);
        let mp = engine.era2_manor_panel();
        assert!(mp.comfort_total >= 12);
        assert_eq!(mp.masters[0].rank, 1);
        assert_eq!(mp.enabled_rules.len(), 1);
    }

    #[test]
    fn era2_tech_180_compendium_500_trials_and_manor_expo_work() {
        assert_eq!(default_era2_techs().len(), 180);
        assert_eq!(default_era2_inspirations().len(), 40);
        assert_eq!(default_era2_milestones().len(), 160);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(2_000_000_000.0);

        let first_tech = default_era2_techs()[0].id.clone();
        assert!(engine
            .apply_command(GameCommand::UnlockEra2Tech { tech_id: first_tech })
            .ok);
        engine.era2.progression.add_clue("e2_clue_vet", 1);
        assert!(engine
            .apply_command(GameCommand::UseEra2Clue {
                clue_id: "e2_clue_vet".into(),
            })
            .ok);
        let cp0 = engine.era2_compendium_panel();
        assert!(cp0.total_entries >= 500);
        assert_eq!(cp0.hinted_total, 1);

        // Satisfy Expo requirements & complete Manor Expo
        engine.era2.reputation = EXPO_REQUIRED_REP;
        engine.era2.greenhouse.continuous_fuel_secs = 4_000.0;
        engine.era2.commerce.total_noble_orders_completed = 12;
        engine.era2.livestock.discovered_shinies =
            (1..=4).map(|i| format!("s_{i}")).collect();
        engine.era2.livestock.pureblood_certified =
            (1..=3).map(|i| format!("p_{i}")).collect();
        for tid in ["trial_winter", "trial_noble", "trial_pureblood"] {
            assert!(engine
                .apply_command(GameCommand::CompleteEra2Trial {
                    trial_id: tid.into(),
                })
                .ok);
        }
        for t in default_era2_techs().into_iter().take(EXPO_REQUIRED_TECHS) {
            let _ = engine.apply_command(GameCommand::UnlockEra2Tech { tech_id: t.id });
        }
        engine.era2.workshops.total_batches = 84;
        engine.era2.cellar.total_uncorked = 42;
        engine.era2.crafts.total_crafted = 48;
        engine.era2.greenhouse.total_greenhouse_harvests = 38;

        assert!(engine.apply_command(GameCommand::CompleteManorExpo).ok);
        let cp1 = engine.era2_compendium_panel();
        assert!(cp1.expo_completed);
        assert!(cp1.era3_ready);
    }

    #[test]
    fn era2_auras_trials_style_sets_flux_and_inspirations_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(500_000.0);

        // 1. aura_05 & style_03 boost dish buff duration (1.30 * 1.12)
        engine.era2.greenhouse.active_auras = vec!["aura_05".into(), "aura_08".into(), "aura_09".into(), "aura_10".into()];
        for room_id in ["room_02", "room_03", "room_04", "room_05", "room_06", "room_07", "room_08"] {
            let _ = engine.apply_command(GameCommand::UnlockManorRoom { room_id: room_id.into() });
        }
        // furn_03, furn_11, furn_19, furn_27 share style_03
        for fid in ["furn_03", "furn_11", "furn_19", "furn_27"] {
            assert!(engine.apply_command(GameCommand::BuyFurniture { furniture_id: fid.into() }).ok);
        }
        assert!(engine.era2.manor.has_style_set("style_03"));
        let mp = engine.era2_manor_panel();
        assert!(mp.comfort_total > engine.era2.manor.comfort_total()); // aura_10 +15%

        engine.era2.kitchen.cooked_stock.insert("dish_01".into(), 1);
        assert!(engine.apply_command(GameCommand::EatKitchenDish { slot: 1, dish_id: "dish_01".into() }).ok);
        let base_dur = find_dish("dish_01").unwrap().buff_duration_secs;
        let actual_dur = engine.era2.kitchen.active_slot_1.as_ref().unwrap().remaining_secs;
        assert!(actual_dur > base_dur * 1.40);

        // 2. aura_08 boosts craft sell silver (+20%)
        engine.era2.crafts.craft_stock.insert("craft_wood_01".into(), 1);
        let s0 = engine.era2.silver_coins.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::SellCraftGood { item_id: "craft_wood_01".into(), amount: 1 }).ok);
        let gained = engine.era2.silver_coins.to_f64_clamped() - s0;
        let expected_base = crate::era2::crafts::find_craft_recipe("craft_wood_01").unwrap().base_silver_price as f64;
        assert!((gained - expected_base * 1.20).abs() < 1e-3);

        // 3. aura_09 boosts dairy sell silver (+25%)
        engine.era2.goods.insert("fresh_milk".into(), 1);
        let s1 = engine.era2.silver_coins.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::SellEra2Good { good_id: "fresh_milk".into(), amount: 1 }).ok);
        let milk_gained = engine.era2.silver_coins.to_f64_clamped() - s1;
        assert!((milk_gained - 240.0 * 1.25).abs() < 1e-3);

        // 4. trial_noble boosts order silver (+20%)
        engine.era2.commerce.total_noble_orders_completed = 12;
        engine.era2.reputation = 3_000;
        assert!(engine.apply_command(GameCommand::CompleteEra2Trial { trial_id: "trial_noble".into() }).ok);
        engine.era2.trusteeship.raw_craft_supply_pool = 100.0;
        let ord_silver = engine.era2.commerce.active_orders[0].silver_reward as f64;
        let ord_id = engine.era2.commerce.active_orders[0].order_id.clone();
        let s2 = engine.era2.silver_coins.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::CompleteEra2Order { order_id: ord_id }).ok);
        assert!(((engine.era2.silver_coins.to_f64_clamped() - s2) - ord_silver * 1.20).abs() < 1e-3);

        // 5. Offline flux uses comfort_flux_multiplier & expanded inspirations trigger
        engine.era2.livestock.total_animal_harvests = 10;
        engine.era2.greenhouse.cold_storage_tier = 3;
        engine.tick(120_000);
        assert!(engine.era2.progression.unlocked_inspirations.contains(&"e2i_02".to_string()));
        assert!(engine.era2.progression.unlocked_inspirations.contains(&"e2i_31".to_string()));

        let flux_before = engine.offline_flux_secs;
        let expected_flux_gain = 3600.0 * 0.25 * engine.era2.manor.comfort_flux_multiplier();
        engine.tick(120_000 + 3_600_000);
        assert!((engine.offline_flux_secs - flux_before - expected_flux_gain).abs() < 1.0);
    }

    #[test]
    fn era2_warehouse_overflow_auto_lock_and_compat_work() {
        let mut engine = GameEngine::new(0);
        engine.era2.unlocked = true;
        engine.era2.greenhouse.cold_storage_tier = 2; // 1.8x cold chain

        // Old save compatibility: warehouse_auto_lock defaults to true
        let legacy_json = serde_json::json!({
            "unlocked": true,
            "reputation": 10
        });
        let legacy_state: Era2State = serde_json::from_value(legacy_json).expect("legacy Era2State");
        assert!(legacy_state.warehouse_auto_lock);

        // Seed inventory:
        // 1) "egg" saturated to <= 50% (sluggish, should be skipped)
        engine.era2.goods.insert("egg".into(), 10);
        engine.era2.market_sales_count.insert("egg".into(), 10_000);
        // 2) "fresh_milk" healthy saturation, but active order locks it if raw_craft_supply_pool < req
        engine.era2.goods.insert("fresh_milk".into(), 5);
        engine.era2.commerce.active_orders = vec![crate::era2::commerce::ActiveOrder {
            order_id: "o1".into(),
            title: "t".into(),
            is_urgent: false,
            req_qty: 20,
            silver_reward: 100,
            rep_reward: 1,
            remaining_secs: 100.0,
        }];
        // 3) Engraved craft item (always reserved for auction/VIP)
        engine.era2.crafts.engraved_stock.insert("craft_01".into(), 2);
        // 4) Greenhouse item (cold chain applies, not locked)
        engine.era2.greenhouse.greenhouse_stock.insert("gh_coffee".into(), 3);

        let wh0 = engine.era2_warehouse_panel();
        assert!(wh0.auto_lock);
        assert!(wh0.items.iter().any(|i| i.item_id == "egg" && i.saturation_pct <= 50));
        assert!(wh0.items.iter().any(|i| i.item_id == "fresh_milk" && i.locked_for_orders));

        let s0 = engine.era2.silver_coins.to_f64_clamped();
        let res0 = engine.apply_command(GameCommand::SellAllEra2Overflow);
        assert!(res0.ok);
        // egg & fresh_milk & engraved craft_01 must remain, gh_coffee sold
        assert_eq!(engine.era2.goods.get("egg").copied().unwrap_or(0), 10);
        assert_eq!(engine.era2.goods.get("fresh_milk").copied().unwrap_or(0), 5);
        assert_eq!(engine.era2.crafts.engraved_stock.get("craft_01").copied().unwrap_or(0), 2);
        assert_eq!(engine.era2.greenhouse.greenhouse_stock.get("gh_coffee").copied().unwrap_or(0), 0);
        assert!(engine.era2.silver_coins.to_f64_clamped() > s0);

        // Disable auto-lock -> fresh_milk can now be sold as overflow, while sluggish egg still skipped
        assert!(engine.apply_command(GameCommand::SetEra2WarehouseAutoLock { enabled: false }).ok);
        let res1 = engine.apply_command(GameCommand::SellAllEra2Overflow);
        assert!(res1.ok);
        assert_eq!(engine.era2.goods.get("fresh_milk").copied().unwrap_or(0), 0);
        assert_eq!(engine.era2.goods.get("egg").copied().unwrap_or(0), 10);
    }

    #[test]
    fn era2_strict_and_lock_and_harvest_all_barns_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(20_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Even with max starting silver (5,000), only initial 4 tabs (incl. compendium) are unlocked
        let dq0 = engine.drawer_quick();
        assert_eq!(
            dq0.era2_unlocked_tabs,
            vec!["trusteeship", "livestock", "warehouse", "e2_compendium"]
        );
        assert!(!dq0.era2_unlock_roadmap.is_empty());
        // Progressive tech & milestone reveal + branch prerequisite check
        let e2_tp0 = engine.era2_tech_panel();
        assert_eq!(e2_tp0.total_tech_count, 180);
        assert_eq!(e2_tp0.techs.len(), 5);
        assert_eq!(e2_tp0.milestones.len(), 8);
        assert_eq!(e2_tp0.total_milestone_count, 160);
        assert!(!engine
            .apply_command(GameCommand::UnlockEra2Tech {
                tech_id: "e2t_livestock_02".into(),
            })
            .ok);
        assert!(dq0
            .era2_next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("四系加工坊")));
        assert_eq!(
            dq0.quick_actions.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            vec!["e2_harvest_barns", "e2_sell_overflow"]
        );

        // HarvestAllBarns works
        engine.era2.livestock.barns[0].ready_count = 3;
        assert!(engine.apply_command(GameCommand::HarvestAllBarns).ok);
        assert_eq!(engine.era2.livestock.barns[0].ready_count, 0);
        assert!(engine.era2.livestock.total_animal_harvests >= 1);

        // Unlock workshops only when ALL 3 AND conditions are met (including 15k new silver)
        engine.era2.livestock.barns.push(engine.era2.livestock.barns[0].clone());
        engine.era2.livestock.total_animal_harvests = 60;
        engine.era2.add_silver(2_000.0);
        let dq_low = engine.drawer_quick();
        assert!(!dq_low.era2_unlocked_tabs.contains(&"workshops".to_string()));
        engine.era2.add_silver(13_000.0);
        let dq1 = engine.drawer_quick();
        assert!(dq1.era2_unlocked_tabs.contains(&"workshops".to_string()));
        assert!(!dq1.era2_unlocked_tabs.contains(&"e2_tech".to_string()));
        assert!(dq1.quick_actions.iter().any(|a| a.id == "e2_overdrive"));

        // Commerce requires total_uncorked >= 3 AND tier2_plus_uncorked >= 1 AND earned >= 250k
        engine.era2.cellar.total_uncorked = 3;
        engine.era2.add_silver(250_000.0);
        assert!(!engine.era2.unlocked_tabs().contains(&"commerce".to_string()));
        engine.era2.cellar.tier2_plus_uncorked = 1;
        assert!(engine.era2.unlocked_tabs().contains(&"commerce".to_string()));
    }

    #[test]
    fn enter_era3_converts_coins_and_keeps_snapshot_compat() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.silver_coins = BigNumber::from_f64(5_000_000.0);
        let mut engine = GameEngine::from_snapshot(snap).unwrap();

        // Must fail before Manor Expo is completed
        assert!(!engine.apply_command(GameCommand::EnterEra3).ok);

        engine.era2.progression.expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        let ov = engine.era3_overview_panel();
        assert!(ov.unlocked);
        assert_eq!(ov.town_coins_raw, ERA3_STARTING_TOWN_COINS_CAP);
        assert_eq!(ov.era3_earned_display, "0");
        assert_eq!(ov.workforce.total_capacity, 30);
        assert_eq!(ov.unlocked_tabs, vec!["wilderness", "market_warehouse", "e3_compendium"]);
        assert!(!engine.drawer_quick().era3_unlock_roadmap.is_empty());

        // Backward compat: JSON without `era3` field must deserialize cleanly
        let full_snap = engine.export_snapshot();
        let mut json_val = serde_json::to_value(&full_snap).unwrap();
        json_val.as_object_mut().unwrap().remove("era3");
        let parsed: SaveSnapshot = serde_json::from_value(json_val).unwrap();
        assert!(!parsed.era3.unlocked);
        assert_eq!(parsed.era3.workforce.total_capacity, 30);
    }

    #[test]
    fn era3_wilderness_maps_milestones_and_collect_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);

        // Assign 10 miners so map_01 & map_02 progress
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "miner".into(),
                delta: 10,
            })
            .ok);
        engine.tick(300_000);
        let wp = engine.era3_wilderness_panel();
        assert!(wp.total_cycles > 0);
        assert!(wp.total_pending_goods > 0);
        assert!(engine.apply_command(GameCommand::CollectEra3AllOutputs).ok);
        assert_eq!(engine.era3_wilderness_panel().total_pending_goods, 0);
        assert!(!engine.era3.goods.is_empty());
    }

    #[test]
    fn era3_metallurgy_queues_gold_forge_and_era2_jar_link_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(20_000.0);
        engine.era3.collective_flow_energy = 60.0;

        assert!(engine
            .apply_command(GameCommand::UpgradeEra3WorkshopQueues {
                workshop_id: "blacksmith".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "blacksmith".into(),
                delta: 4,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "potter".into(),
                delta: 2,
            })
            .ok);
        assert!(engine.apply_command(GameCommand::Era3FocusGoldForge).ok);

        // e3_rec_25 = blacksmith equip_tier 1; e3_rec_53 = kiln ceramic aging jar (feeds_era2_cellar)
        assert!(engine
            .apply_command(GameCommand::SetEra3WorkshopRecipe {
                workshop_id: "blacksmith".into(),
                queue_idx: 0,
                recipe_id: "e3_rec_25".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetEra3WorkshopRecipe {
                workshop_id: "kiln".into(),
                queue_idx: 0,
                recipe_id: "e3_rec_53".into(),
            })
            .ok);

        engine.tick(400_000);
        let mp = engine.era3_metallurgy_panel();
        assert!(mp.total_batches >= 2);
        assert!(mp.gold_gear_count >= 1);
        assert!(mp.ceramic_jars_fed_to_era2 >= 1);
        assert!(
            engine
                .era2
                .goods
                .get("ceramic_aging_jar")
                .copied()
                .unwrap_or(0)
                >= 1
        );
    }

    #[test]
    fn era3_shipping_routes_loss_reduction_and_fishing_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(200_000.0);

        assert!(engine
            .apply_command(GameCommand::BuildEra3Ship {
                ship_id: "ship_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "river_fisher".into(),
                delta: 3,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleEra3Route {
                route_id: "route_01".into(),
            })
            .ok);
        engine.tick(300_000);
        let sp = engine.era3_shipping_panel();
        assert_eq!(sp.active_route_map_ids, vec!["map_01"]);
        assert!(sp.total_catches >= 1);
    }

    #[test]
    fn era3_market_overflow_auto_lock_and_mystery_box_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);

        // Seed goods: 15 of map_01_r01 (5 overflow), 5 of map_01_r02 (locked), 20 of map_02_r01 (sluggish)
        engine.era3.goods.insert("map_01_r01".into(), 15);
        engine.era3.goods.insert("map_01_r02".into(), 5);
        engine.era3.goods.insert("map_02_r01".into(), 20);
        engine.era3.market.sales_count.insert("map_02_r01".into(), 150);

        assert!(engine.apply_command(GameCommand::SellAllEra3Overflow).ok);
        assert_eq!(engine.era3.goods.get("map_01_r01").copied().unwrap_or(0), 10);
        assert_eq!(engine.era3.goods.get("map_01_r02").copied().unwrap_or(0), 5);
        assert_eq!(engine.era3.goods.get("map_02_r01").copied().unwrap_or(0), 20);

        // Unlock metallurgy -> merchant tier 1 -> open mystery box
        engine.era3.workforce.total_capacity = 40;
        engine.era3.wilderness.maps.get_mut("map_01").unwrap().explore_pct = 25.0;
        engine.era3.wilderness.maps.get_mut("map_02").unwrap().explore_pct = 25.0;
        engine.era3.add_town_coins(20_000.0);
        engine.era3.sync_m2_metrics();
        assert!(engine
            .apply_command(GameCommand::OpenEra3MysteryBox {
                box_id: "mbox_01".into(),
            })
            .ok);
        assert_eq!(engine.era3_market_panel().boxes_opened, 1);
    }

    #[test]
    fn era3_hydro_seasonal_flywheel_and_priority_shedding_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(500_000.0);

        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "brewer_weaver".into(),
                delta: 5,
            })
            .ok);

        // Build 2 vertical wooden waterwheels (60kW each -> 120kW base; spring 1.5x = 180kW)
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_01".into(),
            })
            .ok);
        // Build hydro_06 (forge hammer, 95kW, pri 1) and hydro_10 (rice mill, 35kW, pri 5) -> demand 130kW
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_06".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_10".into(),
            })
            .ok);

        // Unlock dam & flywheel gate (300kW, 15 techs, 180k coins) -> build flywheel
        for i in 1..=15 {
            engine
                .era3
                .progression
                .unlocked_techs
                .push(format!("e3_tech_{i:03}"));
        }
        for _ in 0..2 {
            assert!(engine
                .apply_command(GameCommand::BuildEra3Hydro {
                    facility_id: "hydro_02".into(),
                })
                .ok);
        }
        assert!(engine.era3.secondary_gates().dam_flywheel_unlocked);
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_12".into(),
            })
            .ok);

        // Charge flywheel in spring, then verify winter shedding if output < demand
        engine.era3.hydro.step(3600.0, "spring", 5);
        assert!(engine.era3_hydro_panel().flywheel_stored_kwh > 0.0);

        // Force deficit in winter with 0 flywheel reserve -> 180kW * 0.6 = 108kW powers pri-1 hydro_06 (95kW), sheds pri-5 hydro_10 (35kW)
        engine.era3.hydro.flywheel_stored_kwh = 0.0;
        engine.era3.hydro.facilities.get_mut("hydro_02").unwrap().count = 0;
        engine.era3.hydro.facilities.get_mut("hydro_01").unwrap().count = 3;
        engine.era3.hydro.step(60.0, "winter", 5);
        let hp = engine.era3_hydro_panel();
        let hammer = hp.facilities.iter().find(|f| f.id == "hydro_06").unwrap();
        let mill = hp.facilities.iter().find(|f| f.id == "hydro_10").unwrap();
        assert_eq!(hammer.load_pct, 100);
        assert_eq!(mill.load_pct, 0);
    }

    #[test]
    fn era3_civic_morale_tavern_era2_vintage_and_clinic_tonics_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        snap.era2.goods.insert("cellar_01".into(), 5);
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(50_000.0);

        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "public_chef".into(),
                delta: 4,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "tavern_server".into(),
                delta: 2,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "herbalist".into(),
                delta: 4,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::StartEra3TavernEvent {
                event_id: "tav_01".into(),
            })
            .ok);
        assert_eq!(engine.era2.goods.get("cellar_01").copied().unwrap_or(0), 4);

        // Select battle heal tonic (tonic_04) and tick 400s
        assert!(engine
            .apply_command(GameCommand::SelectEra3Tonic {
                tonic_id: "tonic_04".into(),
            })
            .ok);
        engine.tick(400_000);
        let cp = engine.era3_civic_panel();
        assert!(cp.morale_pct > 100.0);
        assert!(cp.morale_output_multiplier > 1.0);
        assert!(cp.total_tonics_brewed >= 1);
        assert!(cp.battle_heal_charges >= 1);
        assert_eq!(cp.wanderers_attracted, 1);
    }

    #[test]
    fn era3_research_academy_topics_and_36_relic_sets_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(200_000.0);
        engine.era3.workforce.total_capacity = 120;

        assert!(engine.apply_command(GameCommand::UpgradeEra3Academy).ok);
        assert!(engine.apply_command(GameCommand::UpgradeEra3Academy).ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "scholar".into(),
                delta: 10,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "archaeologist".into(),
                delta: 5,
            })
            .ok);
        engine.tick(3_600_000);
        assert!(engine.era3_overview_panel().science_points > 0.0);
        assert!(engine.era3_research_panel().completed_topics.contains(&"topic_01".to_string()));

        // Seed archaeology secondary gate (academy >= 2, map_07 unlocked, 4 completed topics)
        engine.era3.wilderness.unlock_map("map_07");
        engine.era3.research.completed_topics = vec![
            "topic_01".into(),
            "topic_02".into(),
            "topic_03".into(),
            "topic_04".into(),
        ];
        engine.era3.research.fragments_total = 20;
        engine.era3.collective_flow_energy = 60.0;
        assert!(engine.apply_command(GameCommand::Era3FocusRelicAccelerate).ok);
        assert!(engine
            .apply_command(GameCommand::StartEra3RelicRepair {
                relic_id: "relic_01".into(),
            })
            .ok);
        engine.tick(7_200_000);
        assert!(engine
            .era3_research_panel()
            .repaired_relics
            .contains(&"relic_01".to_string()));
    }

    #[test]
    fn era3_militia_40_stages_clinic_instant_heal_and_no_loss_retreat_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(50_000.0);
        engine.era3.workforce.total_capacity = 60;
        engine.era3.metallurgy.highest_equip_tier = 4;
        engine.era3.civic.battle_heal_charges = 2;

        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "militia".into(),
                delta: 20,
            })
            .ok);
        assert!(engine.apply_command(GameCommand::UpgradeEra3Defense).ok);
        engine.tick(600_000);

        let mp = engine.era3_militia_panel();
        assert!(mp.max_stage_cleared >= 5);
        assert!(mp.pending_loot_coins > 0.0);
        assert!(engine.apply_command(GameCommand::ClaimEra3BattleLoot).ok);
        assert_eq!(engine.era3_militia_panel().pending_loot_coins, 0.0);

        // Verify instant heal charge when retreating from an unbeatable stage
        engine.era3.militia.current_stage = 40;
        engine.era3.militia.battle_progress_secs = 60.0;
        engine.tick(60_000);
        assert!(!engine.era3_militia_panel().recovering_in_clinic);
        assert_eq!(engine.era3.metallurgy.highest_equip_tier, 4);
    }

    #[test]
    fn era3_policies_3_slots_presets_and_festivals_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(500_000.0);

        assert!(engine
            .apply_command(GameCommand::SetEra3PolicySlot {
                slot: 0,
                policy_id: Some("pol_01".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetEra3PolicySlot {
                slot: 1,
                policy_id: Some("pol_02".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetEra3PolicySlot {
                slot: 2,
                policy_id: Some("pol_03".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SaveEra3PolicyPreset {
                name: "科研流".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ApplyEra3PolicyPreset {
                name: "科研流".into(),
            })
            .ok);

        engine.era3.civic.peak_morale_pct = 160.0;
        engine.era3.sync_m2_metrics();
        assert!(engine
            .apply_command(GameCommand::StartEra3Festival {
                festival_id: "fest_01".into(),
            })
            .ok);
        assert!(engine.era3_militia_panel().active_festival.is_some());
    }

    #[test]
    fn era3_governance_60_rules_auto_actions_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);

        // Enable population & hydro_prod rules
        assert!(engine
            .apply_command(GameCommand::ToggleEra3GovernanceRule {
                rule_id: "e3_rule_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleEra3GovernanceRule {
                rule_id: "e3_rule_16".into(),
            })
            .ok);

        engine.tick(120_000);
        let gp = engine.era3_governance_panel();
        assert_eq!(gp.total_rules_count, 60);
        assert!(gp.total_auto_actions >= 1);
        assert!(engine.era3.workforce.allocated_on("miner") >= 1);
    }

    #[test]
    fn era3_progression_180_techs_520_compendium_clues_trials_and_town_charter_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(10_000_000.0);
        engine.era3.add_science(5_000.0);

        // Unlock tech & use clue
        assert!(engine
            .apply_command(GameCommand::UnlockEra3Tech {
                tech_id: "e3_tech_001".into(),
            })
            .ok);
        *engine.era3.clues.entry("clue_hunter".into()).or_insert(0) += 1;
        assert!(engine
            .apply_command(GameCommand::UseEra3Clue {
                clue_id: "clue_hunter".into(),
            })
            .ok);
        let pp0 = engine.era3_progression_panel();
        assert_eq!(pp0.unlocked_techs_count, 1);
        assert_eq!(pp0.hinted_compendium_count, 1);
        assert_eq!(pp0.total_techs_count, 180);
        assert_eq!(pp0.total_compendium_count, 520);

        // Seed all 6 hard conditions for Town Charter
        engine.era3.workforce.total_capacity = 300;
        engine.era3.hydro.effective_output_kw = 300;
        engine.era3.militia.max_stage_cleared = 40;
        engine.era3.metallurgy.total_batches = 120;
        for i in 2..=90 {
            engine
                .era3
                .progression
                .unlocked_techs
                .push(format!("e3_tech_{i:03}"));
        }
        for i in 1..=18 {
            engine
                .era3
                .research
                .repaired_relics
                .push(format!("relic_{i:02}"));
        }

        // Complete 3 trials
        for tid in ["trial_flood", "trial_bandit", "trial_infra"] {
            assert!(engine
                .apply_command(GameCommand::CompleteEra3Trial {
                    trial_id: tid.into(),
                })
                .ok);
        }

        // Pass Town Charter
        assert!(engine.apply_command(GameCommand::CompleteEra3TownCharter).ok);
        let pp1 = engine.era3_progression_panel();
        assert!(pp1.town_charter_completed);
        assert!(pp1.armillary_relic_owned);
        assert!(pp1.era4_gate_lit);
    }

    #[test]
    fn offline_digest_triggers_at_15m_with_era_highlights_and_dismiss() {
        let mut engine = GameEngine::new(0);
        // 5 minutes (< 15m): macro report generated, but show_digest == false
        let r_short = engine.tick(300_000).expect("5m offline report");
        assert!(!r_short.show_digest);
        assert!(engine.hud_summary().offline_digest_pending_label.is_none());

        // 16 hours (>= 15m): show_digest == true with highlights & pending label
        let r_long = engine.tick(300_000 + 16 * 3600 * 1000).expect("16h offline report");
        assert!(r_long.show_digest);
        assert!(!r_long.highlights.is_empty());
        assert_eq!(r_long.era_label, "时代 1·荒野农耕");
        assert!(engine
            .hud_summary()
            .offline_digest_pending_label
            .as_deref()
            .is_some_and(|s| s.contains("16h")));

        // Dismiss clears pending digest
        assert!(engine.apply_command(GameCommand::DismissOfflineDigest).ok);
        assert!(engine.hud_summary().offline_digest_pending_label.is_none());
        assert!(!engine.drawer_quick().last_offline_report.unwrap().show_digest);
    }

    #[test]
    fn heirloom_seal_lineage_resonance_and_chronicle_work() {
        let mut engine = GameEngine::new(10_000);
        // Not eligible before bonsai stage 4
        assert!(!engine
            .apply_command(GameCommand::SealHeirloom {
                slot_id: "e1_bonsai".into(),
                custom_name: "加班小松".into(),
            })
            .ok);

        // Make bonsai & companion eligible, seal e1_bonsai
        engine.bonsai.stage = 4;
        engine.companions_state.companions[0].unlocked = true;
        assert!(engine
            .apply_command(GameCommand::SealHeirloom {
                slot_id: "e1_bonsai".into(),
                custom_name: "加班小松".into(),
            })
            .ok);

        // Rename companion lineage
        assert!(engine
            .apply_command(GameCommand::RenameCompanionLineage {
                companion_id: "dog".into(),
                family_name: "阿财".into(),
            })
            .ok);

        // Advance to Era 2 -> Era 1 heirloom gives +25 manor comfort, lineage advances to gen 2
        engine.endgame.festival_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        assert!(engine.era2_manor_panel().comfort_total >= 25);

        let hc2 = engine.heirloom_chronicle_panel();
        assert_eq!(hc2.slots.len(), 24);
        assert_eq!(hc2.manor_comfort_bonus, 25);
        assert_eq!(
            hc2.lineages
                .iter()
                .find(|l| l.companion_id == "dog")
                .map(|l| (l.family_name.as_str(), l.generation)),
            Some(("阿财", 2))
        );

        // Seal e2_vintage_168h -> activates 《时间的朋友》 (+5% warm bonus)
        engine.era2.cellar.legendary_uncorked = 1;
        assert!(engine
            .apply_command(GameCommand::SealHeirloom {
                slot_id: "e2_vintage_168h".into(),
                custom_name: "周一救命冰酒".into(),
            })
            .ok);
        let hc3 = engine.heirloom_chronicle_panel();
        assert_eq!(hc3.active_resonance_count, 1);
        assert_eq!(hc3.warm_bonus_pct, 5);
        assert!(hc3.chronicles.len() >= 3);

        // Backward compat: JSON without P1 fields deserializes cleanly
        let full_snap = engine.export_snapshot();
        let mut json_val = serde_json::to_value(&full_snap).unwrap();
        let obj = json_val.as_object_mut().unwrap();
        obj.remove("heirlooms");
        obj.remove("chronicles");
        obj.remove("companion_lineages");
        let parsed: SaveSnapshot = serde_json::from_value(json_val).unwrap();
        let restored = GameEngine::from_snapshot(parsed).unwrap();
        assert_eq!(restored.heirloom_chronicle_panel().lineages.len(), 3);
    }

    #[test]
    fn enter_era4_gate_starting_gold_isolation_and_v04_snapshot_compat() {
        let mut engine = GameEngine::new(1000);
        // Blocked before town_charter_completed
        let blocked = engine.apply_command(GameCommand::EnterEra4);
        assert!(!blocked.ok);

        engine.era3.unlocked = true;
        engine.era3.unlock_metrics.town_charter_completed = true;
        engine.era3.add_town_coins(50_000_000.0);

        let res = engine.apply_command(GameCommand::EnterEra4);
        assert!(res.ok);
        let ov = engine.era4_overview_panel();
        assert!(ov.unlocked);
        assert_eq!(ov.grid_size, 8);
        assert_eq!(ov.workforce.total_capacity, 500);
        assert!((ov.guild_gold_raw - ERA4_STARTING_GUILD_GOLD_CAP).abs() < 1e-6);
        assert_eq!(ov.era4_earned_display, "0");
        assert_eq!(
            ov.unlocked_tabs,
            vec![
                "city_grid".to_string(),
                "trade_warehouse".to_string(),
                "e4_compendium".to_string()
            ]
        );
        assert!(!engine.drawer_quick().era4_unlock_roadmap.is_empty());

        // Place building via GameCommand & verify grid panel
        let place = engine.apply_command(GameCommand::PlaceEra4Building {
            x: 0,
            y: 0,
            building_id: "commerce_plaza".to_string(),
        });
        assert!(place.ok);
        let gp = engine.era4_grid_panel();
        assert_eq!(gp.built_count, 1);

        // Backward compat: v0.4 snapshot without "era4" field deserializes cleanly
        let full_snap = engine.export_snapshot();
        let mut json_val = serde_json::to_value(&full_snap).unwrap();
        json_val.as_object_mut().unwrap().remove("era4");
        let parsed: SaveSnapshot = serde_json::from_value(json_val).unwrap();
        let restored = GameEngine::from_snapshot(parsed).unwrap();
        assert!(!restored.era4_overview_panel().unlocked);
    }

    #[test]
    fn era4_m2_commands_and_overclock_powers_work_end_to_end() {
        let mut engine = GameEngine::new(1000);
        engine.era3.unlocked = true;
        engine.era3.unlock_metrics.town_charter_completed = true;
        engine.era3.add_town_coins(10_000_000.0);
        assert!(engine.apply_command(GameCommand::EnterEra4).ok);
        engine.era4.add_starting_guild_gold(500_000.0);
        engine.era4.overclock_energy = 200.0;

        // Build steam_fertilizer -> boosts Era 1 farm feedback x10
        assert!(
            engine
                .apply_command(GameCommand::BuildEra4SteamFactory {
                    factory_id: "steam_fertilizer".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era4_steam_panel().era1_farm_feedback_mult, 10.0);
        assert!(engine.apply_command(GameCommand::Era4FocusSteamOverclock).ok);
        assert!(engine.era4_overview_panel().steam_overclock_secs > 0);

        // Caravan warp & collect profits
        assert!(
            engine
                .apply_command(GameCommand::BuyEra4Caravan {
                    caravan_id: "caravan_01".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::AssignEra4CaravanRoute {
                    caravan_id: "caravan_01".to_string(),
                    origin_city_id: "salt_lake".to_string(),
                    target_city_id: "anvil_fort".to_string(),
                    insured: true,
                })
                .ok
        );
        assert!(engine.apply_command(GameCommand::Era4FocusCaravanWarp).ok);
        assert!(engine.era4_trade_panel().pending_caravan_gold > 0.0);
        assert!(engine.apply_command(GameCommand::CollectEra4CaravanProfits).ok);

        // Bank 12h deposit + 4h warp
        assert!(
            engine
                .apply_command(GameCommand::Era4BankOpenTermDeposit {
                    tier_id: "term_12h".to_string(),
                    amount: 50_000.0,
                })
                .ok
        );
        assert!(engine.apply_command(GameCommand::Era4FocusBankTimeWarp).ok);
        let bank_p = engine.era4_bank_panel();
        assert_eq!(bank_p.term_deposits.len(), 1);
        assert!(bank_p.term_deposits[0].accrued_interest > 0.0);
    }

    #[test]
    fn era4_prestige_48_blueprints_and_strict_whitelist_reincarnation() {
        let mut engine = GameEngine::new(1000);
        engine.era3.unlocked = true;
        engine.era3.unlock_metrics.town_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra4).ok);

        // Populate whitelist items across Eras 1-4
        engine.genetics.unlocked_genes.push("gene_frost".to_string());
        engine.era2.livestock.discovered_shinies.push("shiny_cow".to_string());
        engine.era3.research.repaired_relics.push("relic_01".to_string());
        engine.era3.progression.discovered_compendium.push("comp_01".to_string());
        engine.era4.add_starting_guild_gold(20_000.0);
        engine.era4.hire_notable("notable_01").unwrap();
        engine.era4.progression.discover_entry("comp_e4_01");
        engine.era4.scripting.set_rule(
            0,
            "保留脚本".to_string(),
            true,
            "cond_04".to_string(),
            5.0,
            None,
            None,
            0.0,
            "act_01".to_string(),
        ).unwrap();
        let chronicles_before = engine.chronicles.len();

        // Populate run state that MUST be reset
        engine.era4.add_guild_gold(500_000.0);
        engine.era4.place_building(0, 0, "commerce_plaza").unwrap();
        engine.era4.goods.insert("steam_fertilizer".to_string(), 99);
        engine.resources.insert("coin".into(), BigNumber::from_f64(123_456.0));

        // Execute Tier-1 Prestige
        let res = engine.apply_command(GameCommand::ExecuteEra4Reincarnation {
            terrain_id: "canal_city".to_string(),
        });
        assert!(res.ok);

        // Verify reset items are cleared
        assert_eq!(engine.era4.era4_total_guild_gold_earned.to_f64_clamped(), 0.0);
        assert_eq!(engine.era4.grid.tiles.len(), 0);
        assert!(engine.era4.goods.is_empty());
        assert_eq!(engine.resources.get("coin").unwrap().to_f64_clamped(), 0.0);

        // Verify whitelist items are 100% preserved
        assert!(engine.genetics.unlocked_genes.contains(&"gene_frost".to_string()));
        assert!(engine.era2.livestock.discovered_shinies.contains(&"shiny_cow".to_string()));
        assert!(engine.era3.research.repaired_relics.contains(&"relic_01".to_string()));
        assert!(engine.era3.progression.discovered_compendium.contains(&"comp_01".to_string()));
        assert_eq!(engine.era4_notables_panel().hired_count, 1);
        assert_eq!(engine.era4_progression_panel().discovered_compendium_count, 1);
        assert_eq!(engine.era4_scripting_panel().slots.len(), 1);

        // Seal e4_capital_seal after reincarnation
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_capital_seal".into(),
                    custom_name: "运河迁都印信".into(),
                })
                .ok
        );
        // Seal e4_guild_box after master craft
        engine.era4.guilds.total_master_crafts = 1;
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_guild_box".into(),
                    custom_name: "皇家典藏礼盒".into(),
                })
                .ok
        );
        // Seal e4_script_stele after script trigger
        engine.era4.scripting.total_triggers = 1;
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_script_stele".into(),
                    custom_name: "极客金石碑".into(),
                })
                .ok
        );
        // Seal e4_jade_seal after founding expo
        engine.era4.progression.founding_expo_completed = true;
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_jade_seal".into(),
                    custom_name: "传国立国玉玺".into(),
                })
                .ok
        );
        assert_eq!(engine.heirlooms.len(), 4);
        assert!(engine.chronicles.len() > chronicles_before);

        // Verify Legacy Points earned & blueprint node unlock works
        let pp = engine.era4_prestige_panel();
        assert_eq!(pp.reincarnation_count, 1);
        assert!(pp.current_legacy_points >= 10.0);
        assert_eq!(pp.active_terrain_id.as_deref(), Some("canal_city"));
        assert_eq!(pp.completed_badges_count, 1);
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra4BlueprintNode {
                    node_id: "bp_rush_01".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era4_prestige_panel().unlocked_blueprints_count, 1);
    }

    #[test]
    fn e5_all_six_config_tables_parse_and_meet_capacity() {
        use crate::era5::catalog::{
            cabinet_diplomacy_catalog, futures_industry_catalog, provinces_railways_catalog,
            tech_compendium_catalog, voyage_frontier_catalog, wonders_governors_catalog,
        };

        let pr = provinces_railways_catalog();
        assert_eq!(pr.provinces.len(), 6);
        let total_specs: usize = pr.provinces.iter().map(|p| p.specialties.len()).sum();
        assert_eq!(total_specs, 60);
        assert_eq!(pr.railways.len(), 12);
        assert_eq!(pr.train_types.len(), 8);
        assert_eq!(pr.imperial_professions.len(), 12);
        assert_eq!(pr.workforce_presets.len(), 4);

        let fi = futures_industry_catalog();
        assert_eq!(fi.futures_contracts.len(), 16);
        assert_eq!(fi.petrochemical_recipes.len(), 32);
        assert_eq!(fi.rare_metal_recipes.len(), 30);
        assert_eq!(fi.ordnance_recipes.len(), 28);
        assert!(fi
            .petrochemical_recipes
            .iter()
            .any(|r| r.id == "synthetic_fertilizer" && r.era1_farm_mult == Some(20.0)));

        let cd = cabinet_diplomacy_catalog();
        assert_eq!(cd.regimes.len(), 4);
        assert_eq!(cd.policies.len(), 48);
        assert_eq!(cd.notables.len(), 24);
        assert_eq!(cd.cabinet_synergies.len(), 20);
        assert_eq!(cd.neighbors.len(), 6);
        assert_eq!(cd.spy_missions.len(), 12);
        assert_eq!(cd.museum_wings.len(), 8);

        let vf = voyage_frontier_catalog();
        assert_eq!(vf.ships.len(), 12);
        assert_eq!(vf.seas.len(), 5);
        assert_eq!(vf.islands.len(), 40);
        assert_eq!(vf.army_units.len(), 12);
        assert_eq!(vf.frontier_theaters.len(), 10);

        let wg = wonders_governors_catalog();
        assert_eq!(wg.megaprojects.len(), 6);
        assert_eq!(wg.wonders.len(), 2);
        assert_eq!(wg.governor_templates.len(), 8);

        let tc = tech_compendium_catalog();
        assert_eq!(tc.techs.len(), 220);
        assert_eq!(tc.inspirations.len(), 40);
        assert_eq!(tc.milestones.len(), 200);
        assert_eq!(tc.clues.len(), 5);
        assert!(tc.compendium.len() >= 650);
        assert_eq!(tc.trials.len(), 3);

        // Verify every tech's prereq_id exists if Some.
        let tech_ids: std::collections::HashSet<&str> =
            tc.techs.iter().map(|t| t.id.as_str()).collect();
        for t in &tc.techs {
            if let Some(pid) = &t.prereq_id {
                assert!(tech_ids.contains(pid.as_str()), "missing prereq {pid}");
            }
        }
    }

    #[test]
    fn e5_enter_gate_starting_pounds_isolation_and_save_compat() {
        let mut engine = GameEngine::new(1_000);
        // Blocked before Era 4 founding expo.
        let blocked = engine.apply_command(GameCommand::EnterEra5);
        assert!(!blocked.ok);

        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        engine.era4.guild_gold = BigNumber::from_f64(25_000_000.0); // 1000:1 -> 25,000, clamped to 10,000

        let res = engine.apply_command(GameCommand::EnterEra5);
        assert!(res.ok);
        assert!(engine.era5.unlocked);
        assert_eq!(
            engine.era5.treasury_pounds.to_f64_clamped().round() as u64,
            10_000
        );
        // Starting pounds MUST NOT count toward era5_total_pounds_earned!
        assert_eq!(engine.era5.era5_total_pounds_earned.to_f64_clamped(), 0.0);
        assert_eq!(engine.era5.workforce.total_capacity, 100); // 50 base + 25 (plains lv1) + 25 (rainforest lv1)

        // Legacy snapshot JSON without `era5` field must deserialize cleanly.
        let mut snap_val = serde_json::to_value(engine.export_snapshot()).unwrap();
        snap_val.as_object_mut().unwrap().remove("era5");
        let legacy_snap: SaveSnapshot = serde_json::from_value(snap_val).unwrap();
        assert!(!legacy_snap.era5.unlocked);
        let restored = GameEngine::from_snapshot(legacy_snap).unwrap();
        assert!(!restored.era5.unlocked);
    }

    #[test]
    fn e5_workforce_presets_zero_idle_and_cap_guard() {
        let mut engine = GameEngine::new(2_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        for preset_id in ["balanced", "heavy_ind", "frontier_war", "research_ocean"] {
            let res = engine.apply_command(GameCommand::ApplyEra5WorkforcePreset {
                preset_id: preset_id.to_string(),
            });
            assert!(res.ok, "preset {preset_id} failed: {}", res.message);
            assert_eq!(
                engine.era5.workforce.idle_count(),
                0,
                "preset {preset_id} left idle workforce"
            );
            assert_eq!(
                engine.era5.workforce.allocated_total(),
                engine.era5.workforce.total_capacity
            );
        }

        // Cannot over-allocate past total capacity.
        let over = engine.apply_command(GameCommand::AllocateEra5Workforce {
            node_id: "prof_great_plains".to_string(),
            delta: 1,
        });
        assert!(!over.ok);
    }

    #[test]
    fn e5_provinces_lifecycle_and_debuff_mitigation() {
        let mut engine = GameEngine::new(3_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        engine.era4.guild_gold = BigNumber::from_f64(10_000_000.0);
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        let panel0 = engine.era5_provinces_panel();
        assert_eq!(panel0.opened_count, 2);
        assert_eq!(panel0.total_count, 6);

        // Desert is gated before plains tier 3 + railway tech.
        assert!(
            !engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "golden_desert".to_string(),
                })
                .ok
        );

        // Upgrade plains to tier 3 & unlock railway tech gate.
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5Province {
                    province_id: "great_plains".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5Province {
                    province_id: "great_plains".to_string(),
                })
                .ok
        );
        engine.era5.unlock_metrics.railway_tech_unlocked = true;
        assert!(
            engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "golden_desert".to_string(),
                })
                .ok
        );

        // Desert has debuff until counter facility is built.
        let before_rate = {
            engine.era5.advance_m1(10.0, 0.0);
            engine.era5.last_pounds_rate_per_sec
        };
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5ProvinceFacility {
                    province_id: "golden_desert".to_string(),
                })
                .ok
        );
        engine.era5.advance_m1(10.0, 85.0);
        let after_rate = engine.era5.last_pounds_rate_per_sec;
        assert!(after_rate > before_rate);
        assert!(engine.era5.executive_energy > 0.0);
        assert!(engine.era5.era5_total_pounds_earned.to_f64_clamped() > 0.0);
    }

    #[test]
    fn e5_acyclic_11_tab_dag_and_roadmap() {
        let mut engine = GameEngine::new(4_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        let tabs0 = engine.era5.unlocked_tabs();
        assert_eq!(tabs0, vec!["provinces", "imperial_warehouse", "e5_compendium"]);
        let roadmap0 = engine.era5.unlock_roadmap();
        assert_eq!(roadmap0.len(), 8);
        assert!(engine.era5.next_unlock_hint().is_some());

        // Step-by-step verify wonders unlocks before ocean_voyage (acyclic §2.5 order).
        engine.era5.add_pounds(2_000_000.0);
        engine.era5.workforce.total_capacity = 400;
        engine.era5.unlock_metrics.great_plains_tier = 3;
        engine.era5.unlock_metrics.rainforest_tier = 2;
        engine.era5.unlock_metrics.heavy_industry_batches = 45;
        engine.era5.unlock_metrics.futures_profitable_closes = 5;
        engine.era5.unlock_metrics.desert_opened = true;
        engine.era5.unlock_metrics.unlocked_techs_count = 30;
        engine.era5.unlock_metrics.railways_built_count = 3;
        engine.era5.unlock_metrics.governors_assigned_count = 2;
        engine.era5.unlock_metrics.ordnance_sets_produced = 25;
        engine.era5.unlock_metrics.frontier_stage_cleared = 35;
        engine.era5.unlock_metrics.active_policy_slots_count = 4;
        engine.era5.unlock_metrics.opened_provinces_count = 4;
        engine.era5.unlock_metrics.polar_opened = true;

        let tabs_mid = engine.era5.unlocked_tabs();
        assert!(tabs_mid.contains(&"wonders".to_string()));
        assert!(!tabs_mid.contains(&"ocean_voyage".to_string()));

        // Complete Canal stage 2 -> Azure -> Museum 2 -> Tech 45 => all 11 tabs unlocked!
        engine.era5.unlock_metrics.azure_opened = true;
        engine.era5.unlock_metrics.museum_wings_displayed = 2;
        engine.era5.unlock_metrics.unlocked_techs_count = 45;
        let tabs_all = engine.era5.unlocked_tabs();
        assert_eq!(tabs_all.len(), 11);
        assert!(engine.era5.next_unlock_hint().is_none());
    }

    #[test]
    fn e5_m2_warehouse_saturation_autolock_and_futures_principal_isolation() {
        let mut engine = GameEngine::new(5_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        engine.era4.guild_gold = BigNumber::from_f64(10_000_000.0);
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        // Seed 25 units of gp_winter_wheat in warehouse.
        engine.era5.goods.insert("gp_winter_wheat".to_string(), 25);
        let p0 = engine.era5_futures_warehouse_panel();
        assert!(p0.auto_lock_materials);
        assert_eq!(p0.warehouse_items[0].locked_qty, 5);
        assert_eq!(p0.warehouse_items[0].sellable_qty, 20);

        assert!(engine.apply_command(GameCommand::SellAllEra5Overflow).ok);
        assert_eq!(engine.era5.goods.get("gp_winter_wheat").copied(), Some(5));
        assert!(
            engine
                .era5
                .futures_warehouse
                .saturation_of("gp_winter_wheat")
                < 100
        );

        // Activate insider lock with 35 executive energy -> 0 fees.
        engine.era5.executive_energy = 40.0;
        assert!(
            engine
                .apply_command(GameCommand::Era5FocusFuturesInsiderLock)
                .ok
        );
        assert_eq!(engine.era5.futures_warehouse.insider_lock_secs, 600.0);

        // Open a futures position; earned pounds should still reflect only warehouse sale so far.
        let earned_before = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(
            engine
                .apply_command(GameCommand::OpenEra5Futures {
                    contract_id: "fut_wheat".to_string(),
                    is_long: true,
                    leverage: 3,
                    margin_pounds: 1_000.0,
                    take_profit_pct: None,
                    stop_loss_pct: None,
                })
                .ok
        );
        let pos_id = engine.era5.futures_warehouse.positions[0].id;
        // Simulate price rising +20% and close.
        let entry = engine.era5.futures_warehouse.positions[0].entry_price;
        engine
            .era5
            .futures_warehouse
            .prices
            .insert("fut_wheat".to_string(), entry * 1.20);
        assert!(
            engine
                .apply_command(GameCommand::CloseEra5Futures { position_id: pos_id })
                .ok
        );
        // Profit = 1000 * 3 * 0.20 = 600. Principal (1000) must NOT be added to era5_total_pounds_earned.
        let earned_after = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!((earned_after - earned_before - 600.0).abs() < 1e-3);
        assert_eq!(engine.era5.futures_warehouse.profitable_closes, 1);
    }

    #[test]
    fn e5_m2_heavy_industry_90_recipes_and_era1_fertilizer_x20_feedback() {
        let mut engine = GameEngine::new(6_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(500_000.0);

        assert_eq!(
            engine
                .era5
                .industry_railway
                .era1_farm_feedback_multiplier(),
            1.0
        );
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5IndustryQueues {
                    line_id: "petrochemical".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::SetEra5IndustryRecipe {
                    line_id: "petrochemical".to_string(),
                    queue_idx: 1,
                    recipe_id: "synthetic_fertilizer".to_string(),
                })
                .ok
        );

        // Assign workforce & advance enough time for synthetic_fertilizer (420s base).
        assert!(
            engine
                .apply_command(GameCommand::FillEra5Workforce {
                    node_id: "prof_heavy_industry".to_string(),
                })
                .ok
        );
        engine.era5.advance_era5(600.0, 80.0);
        let panel = engine.era5_heavy_industry_panel();
        assert!(panel.synthetic_fertilizer_batches >= 1);
        assert_eq!(panel.era1_farm_feedback_mult, 20.0);
        assert!(panel.ordnance_sets_produced >= 1);
    }

    #[test]
    fn e5_m2_railways_12_trains_8_and_governors_zero_workforce() {
        let mut engine = GameEngine::new(7_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(200_000.0);

        let cap_before = engine.era5.workforce.total_capacity;
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5Railway {
                    railway_id: "rail_capital_plains".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5Railway {
                    railway_id: "rail_plains_rainforest".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.workforce.total_capacity, cap_before + 30);

        assert!(
            engine
                .apply_command(GameCommand::BuyEra5Train {
                    train_id: "train_cold_chain".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.industry_railway.cold_chain_guard_pct(), 20);

        // Assign governors with 0 workforce cost.
        let idle_before = engine.era5.workforce.idle_count();
        assert!(
            engine
                .apply_command(GameCommand::AssignEra5Governor {
                    province_id: "great_plains".to_string(),
                    template_id: "gov_max_grain".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::AssignEra5Governor {
                    province_id: "equatorial_rainforest".to_string(),
                    template_id: "gov_eco_balance".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.workforce.idle_count(), idle_before);
        assert_eq!(engine.era5.unlock_metrics.governors_assigned_count, 2);

        let rg_panel = engine.era5_railways_governors_panel();
        assert_eq!(rg_panel.built_railways_count, 2);
        assert_eq!(rg_panel.owned_trains_count, 1);
        assert_eq!(rg_panel.province_governors.len(), 2);
    }

    #[test]
    fn e5_m3_regimes_policies_presets_and_24_notables_zero_workforce() {
        let mut engine = GameEngine::new(8_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(1_000_000.0);
        engine.era5.add_soft_power(2_000.0);

        // Switch regime & unlock + equip policies
        assert!(
            engine
                .apply_command(GameCommand::SwitchEra5Regime {
                    regime_id: "industrial_empire".to_string(),
                })
                .ok
        );
        for pid in ["pol_fiscal_1", "pol_industry_1", "pol_military_1", "pol_academy_1"] {
            assert!(
                engine
                    .apply_command(GameCommand::UnlockEra5Policy {
                        policy_id: pid.to_string(),
                    })
                    .ok
            );
            assert!(
                engine
                    .apply_command(GameCommand::EquipEra5Policy {
                        policy_id: pid.to_string(),
                        equip: true,
                    })
                    .ok
            );
        }
        assert_eq!(engine.era5.unlock_metrics.active_policy_slots_count, 4);

        // Save day preset, switch regime, and restore preset
        assert!(
            engine
                .apply_command(GameCommand::SaveEra5RegimePreset {
                    slot: 0,
                    name: "夜间重工".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::SwitchEra5Regime {
                    regime_id: "iron_autocracy".to_string(),
                })
                .ok
        );
        assert!(engine.apply_command(GameCommand::ApplyEra5RegimePreset { slot: 0 }).ok);
        assert_eq!(
            engine.era5.cabinet_diplomacy.active_regime_id,
            "industrial_empire"
        );

        // Hire notables (0 workforce cost) and appoint to cabinet to trigger synergy
        let idle_before = engine.era5.workforce.idle_count();
        assert!(
            engine
                .apply_command(GameCommand::HireEra5Notable {
                    notable_id: "notable_agriculture_1".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::HireEra5Notable {
                    notable_id: "notable_industry_2".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.workforce.idle_count(), idle_before);
        assert!(
            engine
                .apply_command(GameCommand::AppointEra5Minister {
                    ministry: "agriculture".to_string(),
                    notable_id: "notable_agriculture_1".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::AppointEra5Minister {
                    ministry: "industry".to_string(),
                    notable_id: "notable_industry_2".to_string(),
                })
                .ok
        );
        let cp = engine.era5_cabinet_policy_panel();
        assert_eq!(cp.hired_notables_count, 2);
        assert!(cp.active_synergies_count >= 1);
        assert!(cp.global_output_mult > 1.5);
    }

    #[test]
    fn e5_m3_diplomacy_peaceful_assimilation_spy_lightning_and_8_museum_wings() {
        let mut engine = GameEngine::new(9_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(500_000.0);

        // Seed Era 1 fish & insects and display 2 museum wings -> soft power burst
        engine.fishing.discovered_fish.push("fish_01".to_string());
        engine.ecology.discovered_insects.push("ins_01".to_string());
        assert!(
            engine
                .apply_command(GameCommand::DisplayEra5MuseumWing {
                    wing_id: "wing_aquatic".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::DisplayEra5MuseumWing {
                    wing_id: "wing_insect".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.unlock_metrics.museum_wings_displayed, 2);

        // Boost soft power and assimilate nei_academic_fed (threshold 900)
        engine.era5.add_soft_power(1_000.0);
        for _ in 0..3 {
            assert!(
                engine
                    .apply_command(GameCommand::Era5DiplomacyAction {
                        neighbor_id: "nei_academic_fed".to_string(),
                        action: "envoy".to_string(),
                    })
                    .ok
            );
        }
        assert!(
            engine
                .apply_command(GameCommand::Era5DiplomacyAction {
                    neighbor_id: "nei_academic_fed".to_string(),
                    action: "assimilate".to_string(),
                })
                .ok
        );

        // Allocate intelligence workforce, start 2 spy missions, and execute lightning complete (30 energy)
        assert!(
            engine
                .apply_command(GameCommand::AllocateEra5Workforce {
                    node_id: "prof_intelligence".to_string(),
                    delta: 5,
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::StartEra5SpyMission {
                    mission_id: "spy_futures_insider".to_string(),
                    neighbor_id: "nei_maritime".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::StartEra5SpyMission {
                    mission_id: "spy_sabotage_boss".to_string(),
                    neighbor_id: "nei_polar_kingdom".to_string(),
                })
                .ok
        );
        engine.era5.executive_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era5FocusSpyLightning).ok);
        let dm = engine.era5_diplomacy_museum_panel();
        assert_eq!(dm.completed_spy_missions, 2);
        assert_eq!(dm.futures_insider_steals, 1);
        assert!(dm.boss_hp_debuff_active);
        assert_eq!(dm.assimilated_neighbors_count, 1);
    }

    #[test]
    fn e5_m4_ocean_voyage_fleets_surge_and_40_islands_discovery() {
        let mut engine = GameEngine::new(10_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(500_000.0);

        // Allocate ocean fleet workforce & build paddle frigate (power 120 >= sea_emerald min 80)
        assert!(
            engine
                .apply_command(GameCommand::AllocateEra5Workforce {
                    node_id: "prof_ocean_fleet".to_string(),
                    delta: 10,
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5Ship {
                    ship_id: "ship_paddle_frigate".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::DispatchEra5Fleet {
                    ship_id: "ship_paddle_frigate".to_string(),
                    sea_id: "sea_emerald".to_string(),
                })
                .ok
        );

        let rem_before = engine.era5.voyage_frontier.active_fleets[0].remaining_secs;
        engine.era5.executive_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era5FocusFleetSurge).ok);
        let rem_after = engine.era5.voyage_frontier.active_fleets[0].remaining_secs;
        assert!((rem_after - rem_before * 0.5).abs() < 1e-3);

        // Advance offline to finish voyage and discover island 1
        engine.era5.advance_era5(4_000.0, 0.0);
        let vp = engine.era5_ocean_voyage_panel();
        assert_eq!(vp.completed_voyages, 1);
        assert_eq!(vp.discovered_islands_count, 1);
        assert!(vp.pending_voyage_pounds > 0.0);

        let earned_before = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::CollectEra5VoyageRewards).ok);
        assert!(engine.era5.era5_total_pounds_earned.to_f64_clamped() > earned_before);
        assert_eq!(engine.era5_museum_counts().era5_voyage_count, 1);
    }

    #[test]
    fn e5_m4_frontier_100_stages_retreat_zero_loss_barrage_and_emblem() {
        let mut engine = GameEngine::new(11_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(5_000_000.0);
        engine.era5.workforce.total_capacity = 400;

        // With 0 army units, pushing stage 1 triggers zero-loss medical retreat
        engine.era5.advance_era5(50.0, 0.0);
        assert_eq!(engine.era5.voyage_frontier.retreats_healed_count, 1);
        assert_eq!(engine.era5.voyage_frontier.max_stage_cleared, 0);

        // Recruit strong modern army, switch to iron_autocracy, allocate army workforce, activate barrage
        assert!(
            engine
                .apply_command(GameCommand::SwitchEra5Regime {
                    regime_id: "iron_autocracy".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::FillEra5Workforce {
                    node_id: "prof_frontier_army".to_string(),
                })
                .ok
        );
        for _ in 0..8 {
            for uid in [
                "unit_breech_artillery",
                "unit_steam_tank",
                "unit_rail_gun",
                "unit_marines",
                "unit_ski_jaeger",
                "unit_balloon_recon",
            ] {
                assert!(
                    engine
                        .apply_command(GameCommand::RecruitEra5ArmyUnit {
                            unit_id: uid.to_string(),
                        })
                        .ok
                );
            }
        }
        engine.era5.executive_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era5FocusArmyBarrage).ok);

        // Advance enough time with focus >= 70% to clear all 100 stages
        engine.era5.advance_era5(2_500.0, 80.0);
        let fp = engine.era5_frontier_panel();
        assert_eq!(fp.max_stage_cleared, 100);
        assert!(fp.has_unification_emblem);
        assert!(engine.era5.unlock_metrics.has_unification_emblem);
        assert!(fp.pending_frontier_pounds > 0.0);
        assert!(engine.apply_command(GameCommand::CollectEra5FrontierRewards).ok);
    }

    #[test]
    fn e5_m5_megaprojects_canal_unlocks_azure_wonders_and_40_energy_rush() {
        let mut engine = GameEngine::new(12_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(50_000_000.0);

        // Azure archipelago is blocked until transcontinental_canal reaches stage 2
        assert!(
            !engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "azure_archipelago".to_string(),
                })
                .ok
        );

        // Build 2 stages of transcontinental_canal using 40-energy rush (2h warp)
        for _ in 0..2 {
            assert!(
                engine
                    .apply_command(GameCommand::StartEra5MegaprojectStage {
                        project_id: "transcontinental_canal".to_string(),
                    })
                    .ok
            );
            engine.era5.executive_energy = 50.0;
            assert!(engine.apply_command(GameCommand::Era5FocusWonderRush).ok);
        }
        assert_eq!(engine.era5_wonders_panel().canal_stage, 2);
        assert!(
            engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "azure_archipelago".to_string(),
                })
                .ok
        );

        // World wonders require 3 completed megaprojects + grand_architecture + 1.5M earned pounds
        assert!(
            !engine
                .apply_command(GameCommand::StartEra5WonderStage {
                    wonder_id: "hanging_gardens".to_string(),
                })
                .ok
        );
        for pid in [
            "transcontinental_canal",
            "continental_rail_hub",
            "royal_academy",
        ] {
            if let Some(rt) = engine.era5.wonders.megaprojects.get_mut(pid) {
                rt.completed_stages = 5;
                rt.in_progress = false;
            }
        }
        engine
            .era5
            .progression
            .unlocked_techs
            .push("e5_grand_architecture".to_string());
        engine.era5.add_pounds(2_000_000.0);
        engine.era5.sync_province_metrics();

        assert!(
            engine
                .apply_command(GameCommand::StartEra5WonderStage {
                    wonder_id: "hanging_gardens".to_string(),
                })
                .ok
        );
        if let Some(rt) = engine.era5.wonders.wonders.get_mut("hanging_gardens") {
            rt.completed_stages = 10;
            rt.in_progress = false;
        }
        assert!(engine.era5_wonders_panel().hanging_gardens_completed);
    }

    #[test]
    fn e5_m5_progressive_220_techs_200_milestones_clues_trials_and_electrification_expo() {
        let mut engine = GameEngine::new(13_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(100_000_000.0);
        engine.era5.progression.research_points = 1_000_000_000.0;
        engine.era5.progression.culture_points = 1_000_000_000.0;

        // Progressive tech & milestone reveal: initially only 5 branch roots and 10 category step-1s
        let tp0 = engine.era5_tech_panel();
        assert_eq!(tp0.total_techs_count, 220);
        assert_eq!(tp0.techs.len(), 5);
        assert_eq!(tp0.total_milestones_count, 200);
        assert_eq!(tp0.milestones.len(), 10);

        // Cannot skip prereq in branch
        assert!(
            !engine
                .apply_command(GameCommand::UnlockEra5Tech {
                    tech_id: "e5t_provinces_rail_02".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra5Tech {
                    tech_id: "e5t_provinces_rail_01".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra5Tech {
                    tech_id: "e5t_provinces_rail_02".to_string(),
                })
                .ok
        );

        // Milestone gating: cannot claim before target reached
        assert!(
            !engine
                .apply_command(GameCommand::ClaimEra5Milestone {
                    milestone_id: "e5m_pounds_earned_01".to_string(),
                })
                .ok
        );
        engine.era5.add_pounds(2_000.0);
        // Claim milestone step 1 -> reveals step 2
        assert!(
            engine
                .apply_command(GameCommand::ClaimEra5Milestone {
                    milestone_id: "e5m_pounds_earned_01".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5_tech_panel().milestones.len(), 11);

        // Use clue -> prioritizes Fog -> Hinted
        engine.era5.clues.insert("clue_geology".to_string(), 1);
        assert!(
            engine
                .apply_command(GameCommand::UseEra5Clue {
                    clue_id: "clue_geology".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5_compendium_panel().hinted_count, 1);

        // Complete trial
        assert!(
            engine
                .apply_command(GameCommand::CompleteEra5Trial {
                    trial_id: "global_financial_crisis".to_string(),
                })
                .ok
        );

        // Electrification Expo hard-gated until all 6 conditions met
        assert!(
            !engine
                .apply_command(GameCommand::CompleteEra5ElectrificationExpo)
                .ok
        );
        for p in &mut engine.era5.provinces.provinces {
            p.unlocked = true;
            p.tier = 6;
        }
        for t in &crate::era5::catalog::tech_compendium_catalog().techs {
            if engine.era5.progression.unlocked_techs.len() >= 110 {
                break;
            }
            if !engine.era5.progression.unlocked_techs.contains(&t.id) {
                engine.era5.progression.unlocked_techs.push(t.id.clone());
            }
        }
        engine.era5.voyage_frontier.has_unification_emblem = true;
        for rt in engine.era5.wonders.megaprojects.values_mut() {
            rt.completed_stages = 5;
        }
        if let Some(rt) = engine.era5.wonders.wonders.get_mut("great_library") {
            rt.completed_stages = 10;
        }
        assert!(
            engine
                .apply_command(GameCommand::CompleteEra5ElectrificationExpo)
                .ok
        );
        assert!(engine.era5.progression.electrification_charter_completed);
        assert!(engine.era5.progression.era6_ready);
        assert_eq!(engine.era5.unlocked_tabs().len(), 11);
    }

    #[test]
    fn e5_audit_fixes_no_double_count_milestone_gate_governor_bonus_and_wonders_rules() {
        let mut engine = GameEngine::new(14_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(5_000_000.0);

        // 1. Province advance credits pounds directly without double-counting on HarvestEra5Provinces
        engine.era5.advance_era5(120.0, 0.0);
        let earned_after_tick = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(earned_after_tick > 0.0);
        assert!(engine.apply_command(GameCommand::HarvestEra5Provinces).ok);
        let earned_after_harvest = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(
            (earned_after_harvest - earned_after_tick).abs() < 1e-6,
            "HarvestEra5Provinces must not double-count province pounds"
        );
        assert!(!engine.era5.goods.is_empty(), "Specialty goods harvested into warehouse");

        // 2. Governor bonus increases province rate without consuming workforce
        let rate_before_gov = engine.era5.last_pounds_rate_per_sec;
        assert!(
            engine
                .apply_command(GameCommand::AssignEra5Governor {
                    province_id: "great_plains".to_string(),
                    template_id: "gov_max_grain".to_string(),
                })
                .ok
        );
        engine.era5.advance_era5(10.0, 0.0);
        assert!(engine.era5.last_pounds_rate_per_sec > rate_before_gov);

        // 3. Polar icebreaker port removes polar freeze debuff and doubles aurora research (+160%)
        if let Some(p) = engine.era5.provinces.instance_mut("polar_tundra") {
            p.unlocked = true;
            p.tier = 1;
        }
        if let Some(mp) = engine
            .era5
            .wonders
            .megaprojects
            .get_mut("polar_icebreaker_port")
        {
            mp.completed_stages = 5;
        }
        assert_eq!(engine.era5_provinces_panel().active_research_bonus_pct, 160);

        // 4. Hanging Gardens protects Era 1 plots from Drought & Winter (matches Clear weather)
        engine.weather.current = crate::weather::WeatherKind::Drought;
        let mut engine_no_garden = GameEngine::new(14_000);
        engine_no_garden.weather.current = crate::weather::WeatherKind::Drought;
        engine_no_garden.step(60.0);
        let drought_no_garden_m = engine_no_garden.plots[0].moisture;

        if let Some(w) = engine.era5.wonders.wonders.get_mut("hanging_gardens") {
            w.completed_stages = 10;
        }
        engine.step(60.0);
        assert!(
            engine.plots[0].moisture > drought_no_garden_m,
            "Hanging Gardens should prevent drought moisture penalty"
        );

        // 5. Compendium auto-discovers goods/railways & geology clues drop on province upgrade
        let clues_before = engine.era5.clues.get("clue_geology").copied().unwrap_or(0);
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5Province {
                    province_id: "great_plains".to_string(),
                })
                .ok
        );
        assert_eq!(
            engine.era5.clues.get("clue_geology").copied().unwrap_or(0),
            clues_before + 1
        );
        assert!(engine.era5_compendium_panel().discovered_count >= 1);

        // 6. L2 quick_actions includes Era 5 actions
        let dq = engine.drawer_quick();
        assert!(dq.quick_actions.iter().any(|a| a.id == "e5_harvest_provinces"));
        assert!(dq.quick_actions.iter().any(|a| a.id == "e5_sell_overflow"));
        assert!(dq.quick_actions.iter().any(|a| a.id == "e5_futures_lock"));
    }

    #[test]
    fn e6_enter_gate_starting_credits_isolation_and_save_compat() {
        let mut engine = GameEngine::new(15_000);

        // Cannot enter Era 6 before Era 5 electrification charter is completed
        let blocked = engine.apply_command(GameCommand::EnterEra6);
        assert!(!blocked.ok);

        engine.era5.unlocked = true;
        engine.era5.add_starting_pounds(5_000_000.0);
        engine.era5.progression.electrification_charter_completed = true;

        let res = engine.apply_command(GameCommand::EnterEra6);
        assert!(res.ok);
        assert!(engine.era6.unlocked);
        // 5,000,000 / 1000 = 5,000 starting credits (capped at 10,000)
        assert_eq!(engine.era6.global_credits.to_f64_clamped(), 5_000.0);
        // Starting credits MUST NOT count toward era6_total_credits_earned
        assert_eq!(
            engine.era6.era6_total_credits_earned.to_f64_clamped(),
            0.0
        );
        assert_eq!(engine.era6.workforce.total_capacity, 100);
        assert!(engine.chronicles.iter().any(|c| c.era == 6));

        // Backward compatibility: a v0.6.0-like JSON snapshot without `era6` field deserializes cleanly
        let snap = engine.export_snapshot();
        let mut val = serde_json::to_value(&snap).unwrap();
        val.as_object_mut().unwrap().remove("era6");
        let legacy_snap: SaveSnapshot = serde_json::from_value(val).unwrap();
        assert!(!legacy_snap.era6.unlocked);
        assert_eq!(legacy_snap.era6.workforce.total_capacity, 100);
    }

    #[test]
    fn e6_acyclic_11_tab_dag_and_roadmap() {
        let mut engine = GameEngine::new(16_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);

        // Day 71 initial 3 tabs open
        assert_eq!(
            engine.era6.unlocked_tabs(),
            vec!["grid_fusion", "central_bank", "e6_compendium"]
        );
        let dq = engine.drawer_quick();
        assert_eq!(dq.era6_unlock_roadmap.len(), 8);
        assert!(dq.era6_next_unlock_hint.is_some());

        // Step-by-step AND-gated DAG progression
        engine.era6.unlock_metrics.power_redundancy_pct = 115.0;
        engine.era6.workforce.total_capacity = 180;
        engine.era6.add_credits(80_000.0);
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"compute_scripts".to_string()));

        engine.era6.unlock_metrics.compute_tier = 2;
        engine.era6.unlock_metrics.derivatives_profitable_closes = 3;
        assert!(engine.era6.unlocked_tabs().contains(&"e6_tech".to_string()));

        engine.era6.unlock_metrics.unlocked_techs_count = 12;
        engine.era6.workforce.total_capacity = 400;
        engine.era6.add_credits(600_000.0);
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"reincarnation_challenges".to_string()));

        engine.era6.unlock_metrics.clean_energy_pct = 75.0;
        engine.era6.unlock_metrics.unlocked_techs_count = 24;
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"vertical_farm_genetics".to_string()));

        engine.era6.unlock_metrics.vertical_farm_layers = 20;
        engine.era6.unlock_metrics.super_crops_fused_count = 3;
        engine.era6.workforce.total_capacity = 800;
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"university_frontier".to_string()));

        engine.era6.unlock_metrics.frontier_topics_completed = 4;
        engine.era6.unlock_metrics.zero_carbon_utopia_active = true;
        engine.era6.add_credits(2_500_000.0);
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"council_expedition".to_string()));

        engine.era6.unlock_metrics.covenants_passed_count = 5;
        engine.era6.unlock_metrics.expedition_stage_cleared = 30;
        engine.era6.unlock_metrics.unlocked_techs_count = 55;
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"wonders_spark".to_string()));

        engine.era6.unlock_metrics.compute_tier = 4;
        engine.era6.unlock_metrics.completed_mid_final_wonders_count = 4;
        engine.era6.unlock_metrics.challenges_completed_count = 1;
        assert_eq!(engine.era6.unlocked_tabs().len(), 11);
    }

    #[test]
    fn e6_grid_superconduct_utopia_compute_scripts_and_pulse() {
        let mut engine = GameEngine::new(17_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(50_000_000.0);

        // Apply preset -> 0 idle
        assert!(
            engine
                .apply_command(GameCommand::ApplyEra6WorkforcePreset {
                    preset_id: "energy_compute".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era6.workforce.idle_count(), 0);

        // Plant perennial apple tree in Era 1 plot -> boosts Era 6 carbon sink
        engine.plots[0].crop_id = "apple_tree".to_string();
        assert!(engine.era1_orchard_carbon_units() >= 5);

        assert!(
            engine
                .apply_command(GameCommand::BuildEra6PowerPlant {
                    plant_id: "desert_solar".to_string(),
                })
                .ok
        );
        let gc = engine.era6_grid_compute_panel();
        assert!(gc.superconduct_active);
        assert!(gc.era1_orchard_carbon_sink > 0.0);

        // Advance 10 minutes with focus >= 80% -> Zero Carbon Utopia x2 & 60 Singularity Pulse
        engine.focus_energy = 85.0;
        engine.step(600.0);
        assert!(engine.era6.grid_compute.zero_carbon_utopia_active);
        assert!(engine.era6.singularity_pulse >= 59.0);

        // Use Singularity Pulse operations
        assert!(engine.apply_command(GameCommand::Era6FocusSynchronousWarp).ok);
        assert!(engine.era6.warp_total_secs >= 10_800.0);
    }

    #[test]
    fn e6_m2_central_bank_warehouse_derivatives_and_cycles() {
        let mut engine = GameEngine::new(18_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(500_000.0);

        // Add goods to global warehouse, verify auto-lock reserves 5 and SellAllEra6Overflow sells excess
        engine
            .era6
            .bank_warehouse
            .add_good("sc_01", "永生黄金麦", "super_crop", 5_000.0, 20);
        let earned_before = engine.era6.era6_total_credits_earned.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::SellAllEra6Overflow).ok);
        assert_eq!(engine.era6.bank_warehouse.goods.get("sc_01").copied(), Some(5));
        assert!(engine.era6.era6_total_credits_earned.to_f64_clamped() > earned_before);

        // Set interest rate 8.5% -> treasury compound works; open & close derivative -> principal isolated
        assert!(
            engine
                .apply_command(GameCommand::SetEra6InterestRate { rate_pct: 8.5 })
                .ok
        );
        assert_eq!(engine.era6.bank_warehouse.base_interest_rate_pct, 8.5);

        let earned_before_deriv = engine.era6.era6_total_credits_earned.to_f64_clamped();
        assert!(
            engine
                .apply_command(GameCommand::OpenEra6Derivative {
                    derivative_id: "deriv_nasdaq_tech".to_string(),
                    is_long: true,
                    leverage: 5,
                    margin_credits: 10_000.0,
                    take_profit_pct: None,
                    stop_loss_pct: None,
                })
                .ok
        );
        // Simulate price jump -> close derivative -> principal NOT counted in era6_total_credits_earned
        engine
            .era6
            .bank_warehouse
            .prices
            .insert("deriv_nasdaq_tech".to_string(), 2_200.0);
        assert!(
            engine
                .apply_command(GameCommand::CloseEra6Derivative { position_id: 1 })
                .ok
        );
        assert_eq!(engine.era6.bank_warehouse.profitable_closes, 1);
        let earned_after_deriv = engine.era6.era6_total_credits_earned.to_f64_clamped();
        assert!(earned_after_deriv > earned_before_deriv);
        assert!(earned_after_deriv - earned_before_deriv < 10_000.0);

        // Economic cycle rotates after 600s
        let cycle_before = engine.era6.bank_warehouse.current_cycle_idx;
        engine.step(600.0);
        assert_ne!(engine.era6.bank_warehouse.current_cycle_idx, cycle_before);

        // L2 quick actions expose Era 6 sell initially, and warp once wonders_spark unlocks
        let dq = engine.drawer_quick();
        assert!(dq.quick_actions.iter().any(|a| a.id == "e6_sell_overflow"));
        assert!(!dq.quick_actions.iter().any(|a| a.id == "e6_synchronous_warp"));
        engine.era6.unlock_metrics.covenants_passed_count = 5;
        engine.era6.unlock_metrics.expedition_stage_cleared = 30;
        engine.era6.unlock_metrics.unlocked_techs_count = 55;
        let dq_wonders = engine.drawer_quick();
        assert!(dq_wonders
            .quick_actions
            .iter()
            .any(|a| a.id == "e6_synchronous_warp"));
    }

    #[test]
    fn e6_m2_vertical_farm_gene_fusion_era2_feedback_and_university_matrices() {
        let mut engine = GameEngine::new(19_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(50_000_000.0);

        // Expand vertical farm to 10+ layers
        for _ in 0..10 {
            assert!(engine.apply_command(GameCommand::ExpandEra6VerticalFarm).ok);
        }
        assert_eq!(engine.era6.farm_university.vertical_farm_layers, 10);

        // Fuse a super crop with 4 affixes -> claim -> Era 2 culinary/cellar multiplier becomes x5
        assert_eq!(engine.era6.farm_university.era2_culinary_cellar_multiplier(), 1.0);
        assert!(
            engine
                .apply_command(GameCommand::StartEra6GeneFusion {
                    crop_id: "sc_01".to_string(),
                    affix_ids: vec![
                        "affix_golden_yield".to_string(),
                        "affix_zero_carbon".to_string(),
                        "affix_quantum_growth".to_string(),
                        "affix_era2_synergy".to_string(),
                    ],
                })
                .ok
        );
        engine.step(700.0);
        assert!(engine.apply_command(GameCommand::ClaimEra6GeneFusion).ok);
        assert_eq!(engine.era6.farm_university.era2_culinary_cellar_multiplier(), 5.0);

        // Start & complete bio_genetics frontier topic -> notable level cap breaks Lv.100
        engine.era6.research_points = 50_000.0;
        assert!(
            engine
                .apply_command(GameCommand::StartEra6FrontierTopic {
                    topic_id: "ft_bio_genetics_01".to_string(),
                })
                .ok
        );
        engine.step(8_000.0);
        let fu = engine.era6_farm_university_panel();
        assert!(fu.completed_topics_count >= 1);
        assert!(fu.notable_level_cap > 100);
    }

    #[test]
    fn e6_m3_tier2_reincarnation_challenges_and_parallel_timelines() {
        let mut engine = GameEngine::new(20_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);

        // Populate whitelist items across Eras 1-5
        engine.genetics.unlocked_genes.push("gene_test".to_string());
        engine.era2.livestock.discovered_traits.push("trait_test".to_string());
        engine.era4.prestige.unlocked_blueprint_ids.push("bp_test".to_string());
        engine.era4.prestige.completed_terrain_badges.push("ter_test".to_string());
        engine.era4.notables.notables.insert(
            "notable_e4".to_string(),
            crate::era4::notables::NotableRuntime {
                hired: true,
                stationed: false,
                level: 10,
                exp: 0.0,
                equip_slots: Vec::new(),
            },
        );
        engine.era5.wonders.ensure_initialized();
        engine.era5.wonders.wonders.get_mut("hanging_gardens").unwrap().completed_stages = 10;
        engine.era5.cabinet_diplomacy.hired_notables.push("notable_e5".to_string());

        // Select a challenge and earn enough credits for Tier-2 reincarnation
        assert!(
            engine
                .apply_command(GameCommand::ToggleEra6Challenge {
                    challenge_id: "ch_isolated_island".to_string(),
                    selected: true,
                })
                .ok
        );
        // Active ch_isolated_island blocks derivative trading
        engine.era6.add_credits(250_000.0);
        let blocked_deriv = engine.apply_command(GameCommand::OpenEra6Derivative {
            derivative_id: "deriv_nasdaq_tech".to_string(),
            is_long: true,
            leverage: 2,
            margin_credits: 1_000.0,
            take_profit_pct: None,
            stop_loss_pct: None,
        });
        assert!(!blocked_deriv.ok);

        // Execute Tier-2 Reincarnation with doctrine
        let reinc = engine.apply_command(GameCommand::ReincarnateEra6 {
            doctrine_id: "compute_polis".to_string(),
        });
        assert!(reinc.ok);
        assert_eq!(engine.era6.prestige_timelines.reincarnation_count, 1);
        assert!(engine.era6.civilization_genes >= 12);
        assert_eq!(
            engine.era6.prestige_timelines.active_doctrine_id.as_deref(),
            Some("compute_polis")
        );
        // Challenge star awarded
        assert_eq!(
            engine
                .era6
                .prestige_timelines
                .challenge_stars
                .get("ch_isolated_island")
                .copied(),
            Some(1)
        );
        // Era 1-5 conventional & Tier-1 prestige reset, whitelist preserved
        assert!(!engine.era4.unlocked);
        assert!(engine.era4.prestige.unlocked_blueprint_ids.is_empty());
        assert!(engine
            .genetics
            .unlocked_genes
            .contains(&"gene_test".to_string()));
        assert!(engine
            .era2
            .livestock
            .discovered_traits
            .contains(&"trait_test".to_string()));
        assert!(engine
            .era4
            .prestige
            .completed_terrain_badges
            .contains(&"ter_test".to_string()));
        assert!(engine
            .era4
            .notables
            .notables
            .contains_key("notable_e4"));
        assert_eq!(
            engine.era5.wonders.wonders.get("hanging_gardens").unwrap().completed_stages,
            10
        );
        assert!(engine
            .era5
            .cabinet_diplomacy
            .hired_notables
            .contains(&"notable_e5".to_string()));

        // Unlock 60-node gene tree node
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra6GeneNode {
                    node_id: "gene_compute_01".to_string(),
                })
                .ok
        );

        // Unlock timelines tab & run parallel sub-timeline + 3h Singularity Pulse warp
        engine.era6.unlock_metrics.compute_tier = 4;
        engine.era6.unlock_metrics.completed_mid_final_wonders_count = 4;
        engine.era6.grid_compute.flops_reserve = 10_000_000.0;
        engine.era6.civilization_genes += 50;
        assert!(
            engine
                .apply_command(GameCommand::StartEra6SubTimeline {
                    slot: 1,
                    doctrine_id: "agri_utopia".to_string(),
                })
                .ok
        );
        engine.step(10.0);
        assert!(engine.era6.prestige_timelines.timelines[0].elapsed_secs >= 10.0);
        engine.era6.add_singularity_pulse(60.0);
        assert!(engine.apply_command(GameCommand::Era6FocusSynchronousWarp).ok);
        assert!(engine.era6.prestige_timelines.timelines[0].elapsed_secs >= 10_810.0);
    }

    #[test]
    fn e6_m4_council_covenants_and_150_stage_expedition() {
        let mut engine = GameEngine::new(21_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(1e10);
        engine.era6.soft_power = 50_000.0;

        // Pass 10 global covenants
        for i in 1..=10 {
            let cid = format!("cov_compute_share_{i:02}");
            assert!(
                engine
                    .apply_command(GameCommand::PassEra6Covenant { covenant_id: cid })
                    .ok
            );
        }
        assert_eq!(engine.era6.council_forces.active_covenant_ids.len(), 10);

        // Recruit defense units, push expedition, and verify zero-loss retreat on insufficient power
        assert!(
            engine
                .apply_command(GameCommand::RecruitEra6DefenseUnit {
                    unit_id: "u_main_battle_tank".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::ToggleEra6ExpeditionPush { enabled: true })
                .ok
        );
        engine.step(25.0);
        assert_eq!(engine.era6.council_forces.max_stage_cleared, 0);
        assert!(engine.era6.council_forces.last_battle_retreated);
        // Unit count is preserved (zero-loss retreat)
        assert_eq!(
            engine
                .era6
                .council_forces
                .unit_counts
                .get("u_main_battle_tank")
                .copied(),
            Some(1)
        );

        // Recruit overwhelming orbital forces + orbital strike -> clear 150 stages & drop multiverse coords
        for _ in 0..400 {
            assert!(
                engine
                    .apply_command(GameCommand::RecruitEra6DefenseUnit {
                        unit_id: "u_orbital_cannon".to_string(),
                    })
                    .ok
            );
        }
        engine.era6.add_singularity_pulse(50.0);
        assert!(engine.apply_command(GameCommand::Era6FocusOrbitalStrike).ok);
        assert!(
            engine
                .apply_command(GameCommand::ToggleEra6ExpeditionPush { enabled: true })
                .ok
        );
        engine.step(3_100.0);
        assert_eq!(engine.era6.council_forces.max_stage_cleared, 150);
        assert!(engine.era6.council_forces.has_multiverse_full_coords);
        assert!(engine.apply_command(GameCommand::CollectEra6ExpeditionRewards).ok);
    }

    #[test]
    fn e6_m5_wonders_spark_tech_compendium_trials_and_endgame() {
        let mut engine = GameEngine::new(22_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(1e15);
        engine.era6.research_points = 1e9;
        engine.era6.culture_points = 1e9;
        engine.era6.grid_compute.flops_reserve = 1e9;

        // Tech ladder prerequisite check
        let blocked_t2 = engine.apply_command(GameCommand::UnlockEra6Tech {
            tech_id: "e6t_grid_fusion_02".to_string(),
        });
        assert!(!blocked_t2.ok);
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra6Tech {
                    tech_id: "e6t_grid_fusion_01".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra6Tech {
                    tech_id: "e6t_grid_fusion_02".to_string(),
                })
                .ok
        );

        // Final wonders blocked before mid wonders + 90 expedition + 2000 workforce
        let blocked_final = engine.apply_command(GameCommand::StartEra6WonderStage {
            wonder_id: "large_hadron_collider".to_string(),
        });
        assert!(!blocked_final.ok);

        // Complete mid 3 wonders
        for wid in [
            "world_expo_pavilion",
            "global_free_trade_port",
            "doomsday_seed_gene_vault",
        ] {
            for _ in 0..10 {
                assert!(
                    engine
                        .apply_command(GameCommand::StartEra6WonderStage {
                            wonder_id: wid.to_string(),
                        })
                        .ok
                );
                engine.step(10_000.0);
            }
        }
        assert_eq!(engine.era6.wonders_spark.completed_mid_wonders_count(), 3);

        // Satisfy secondary gate & complete final 3 wonders + Era 5 2 wonders
        engine.era6.workforce.total_capacity = 3_200;
        engine.era6.council_forces.max_stage_cleared = 150;
        engine.era6.council_forces.has_multiverse_full_coords = true;
        engine.era5.wonders.ensure_initialized();
        for w in engine.era5.wonders.wonders.values_mut() {
            w.completed_stages = 10;
        }
        engine.era6.sync_metrics_with_era5_wonders(0, 2);

        for wid in [
            "large_hadron_collider",
            "deep_space_radio_array",
            "human_civilization_museum",
        ] {
            for _ in 0..10 {
                assert!(
                    engine
                        .apply_command(GameCommand::StartEra6WonderStage {
                            wonder_id: wid.to_string(),
                        })
                        .ok
                );
                engine.step(15_000.0);
            }
        }

        // Complete 12-stage Spark Tower
        for _ in 0..12 {
            assert!(engine.apply_command(GameCommand::StartEra6SparkTowerStage).ok);
            engine.step(20_000.0);
        }
        assert!(engine.era6.wonders_spark.spark_tower_completed());

        // Unlock >= 130 techs & >= 2 challenges -> complete Spark Endgame & decode multiverse coords
        for t in &crate::era6::catalog::tech_compendium_catalog().techs {
            if engine.era6.progression.unlocked_techs.len() >= 135 {
                break;
            }
            if !engine.era6.progression.unlocked_techs.contains(&t.id) {
                engine.era6.progression.unlocked_techs.push(t.id.clone());
            }
        }
        engine
            .era6
            .prestige_timelines
            .challenge_stars
            .insert("ch_eternal_winter".to_string(), 1);
        engine
            .era6
            .prestige_timelines
            .challenge_stars
            .insert("ch_isolated_island".to_string(), 1);
        assert!(engine.apply_command(GameCommand::CompleteEra6SparkEndgame).ok);
        assert!(engine.era6.progression.multiverse_endgame_completed);
        assert!(engine.era6.wonders_spark.multiverse_gateway_active);

        // Clue usage & overflow + Trial
        engine
            .era6
            .progression
            .clues
            .insert("clue_quantum_chip".to_string(), 1);
        assert!(
            engine
                .apply_command(GameCommand::UseEra6Clue {
                    clue_id: "clue_quantum_chip".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era6_compendium_panel().hinted_count, 1);

        engine.era6.grid_compute.zero_carbon_utopia_active = true;
        assert!(
            engine
                .apply_command(GameCommand::CompleteEra6Trial {
                    trial_id: "trial_carbon_countdown".to_string(),
                })
                .ok
        );

        // Decode multiverse coordinate via Singularity Pulse
        engine.era6.add_singularity_pulse(50.0);
        assert!(
            engine
                .apply_command(GameCommand::DecodeEra6MultiverseCoord {
                    coord_id: "coord_cultivation".to_string(),
                })
                .ok
        );
    }

    #[test]
    fn e6_heirlooms_and_cross_era_resonances() {
        let mut engine = GameEngine::new(23_000);
        engine.genetics.total_breeds = 1;
        engine.era5.unlocked = true;
        engine.era5.wonders.ensure_initialized();
        engine.era5.wonders.wonders.get_mut("hanging_gardens").unwrap().completed_stages = 10;

        engine.era6.unlocked = true;
        engine
            .era6
            .farm_university
            .fused_super_crops
            .insert("sc_01".to_string(), 1);
        engine.era6.grid_compute.zero_carbon_utopia_active = true;
        engine.era6.wonders_spark.spark_tower.completed_stages = 12;
        engine.era6.council_forces.has_multiverse_full_coords = true;

        // Seal e1_dual_gold_crop + e6_future_crop -> radish_to_tower resonance
        // Seal e5_wonder_stone + e6_spark_tower -> human_stars resonance
        for slot in [
            "e1_dual_gold_crop",
            "e5_wonder_stone",
            "e6_future_crop",
            "e6_zero_carbon",
            "e6_spark_tower",
            "e6_multiverse_dial",
        ] {
            let res = engine.seal_heirloom(slot, "");
            assert!(res.is_ok(), "failed sealing {slot}: {:?}", res);
        }
        assert!(active_resonance_count(&engine.heirlooms) >= 2);
    }
}
