pub mod engine;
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
use rand_core::SeedableRng;

use crate::bignum::BigNumber;
use crate::bonsai::{BonsaiPanelDto, BonsaiState};
use crate::command::{EventLogItem, FocusSensorMode, OfflineReportDto};
use crate::compendium::{CompendiumPanelDto, CompendiumState};
use crate::ecology::{default_insects, EcologyState, InsectDef};
use crate::endgame::{EndgamePanelDto, EndgameState};
use crate::era2::Era2State;
use crate::era3::Era3State;
use crate::era4::Era4State;
use crate::era5::Era5State;
use crate::era6::Era6State;
use crate::events::{default_travelers, EventsPanelDto, EventsState, TravelerDef};
use crate::farming::{
    default_crops, default_solar_terms, starter_plots, CropDef, PlotState, ReclaimQueueState,
    SolarTermDef,
};
use crate::fishing::{default_baits, default_fish, default_spots, BaitDef, FishDef, FishingSpotDef, FishingState};
use crate::foraging::{default_forage_items, default_forage_zones, ForageItemDef, ForageZoneDef, ForagingState};
use crate::genetics::{default_genes, GeneDef, GeneticsPanelDto, GeneticsState};
use crate::heirloom::{normalize_lineages, push_chronicle, ChronicleEntry, CompanionLineage, HeirloomSlot};
use crate::inventory::InventoryState;
use crate::modifier::StatCache;
use crate::progression::{
    default_inspirations, default_milestones, default_techs, roll_task_filtered, tech_to_modifier,
    ActiveTaskState, InspirationDef, MasteryState, MilestoneDef, TechDef,
};
use crate::snapshot::{migrate_snapshot, SaveSnapshot, SnapshotError};
use crate::tea::{default_teas, TeaDef, TeaPanelDto, TeaState};
use crate::tools::{default_affixes, AffixDef, ToolDef, ToolsPanelDto, ToolsState, default_tools};
use crate::totem_grid::{default_totems, TotemDef, TotemGridPanelDto, TotemGridState};
use crate::weather::WeatherState;
use crate::workforce::WorkforcePool;
use crate::companions::{default_companions, CompanionDef, CompanionsState};

pub(crate) const MAX_OFFLINE_SECS: f64 = 604_800.0; // 7 days safety clamp
pub(crate) const MAX_OFFLINE_FLUX_SECS: f64 = 57_600.0; // 16 hours cap
pub(crate) const MACRO_STEP_SECS: f64 = 60.0;
pub(crate) const MAX_EVENT_LOG_LEN: usize = 20;
pub(crate) const FOCUS_DECAY_BUFFER_SECS: f64 = 60.0;
pub(crate) const FOCUS_GENTLE_DECAY_END_SECS: f64 = 300.0;
pub(crate) const FOCUS_GAIN_PER_ACTIVE_SEC: f64 = 0.20; // 12%/min: ~8.3m active to full
pub(crate) const FOCUS_GENTLE_DECAY_PER_SEC: f64 = 3.0 / 60.0; // -3%/min during 60-300s reading/meeting inertia
pub(crate) const FOCUS_FAST_DECAY_PER_SEC: f64 = 12.0 / 60.0; // -12%/min after 300s idle
pub(crate) const POMODORO_STEADY_FOCUS_PCT: f64 = 75.0;
pub(crate) const MAX_WORKFLOW_ENERGY: f64 = 100.0;
pub(crate) const OVERDRIVE_DURATION_SECS: f64 = 600.0;
pub(crate) const TOOL_ENCHANT_DURATION_SECS: f64 = 3600.0;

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
    pub revision: u64,
    pub last_tick_ms: i64,
    pub rng_seed: [u8; 32],
    pub rng: ChaCha8Rng,
    pub focus_energy: f64,
    pub offline_flux_secs: f64,
    pub perennial_age_secs: f64,
    pub world_time_secs: f64,
    pub skin_id: String,
    pub resources: HashMap<String, BigNumber>,
    pub plots: Vec<PlotState>,
    pub crops: Vec<CropDef>,
    pub solar_terms: Vec<SolarTermDef>,
    pub fishing: FishingState,
    pub spots: Vec<FishingSpotDef>,
    pub fish: Vec<FishDef>,
    pub baits: Vec<BaitDef>,
    pub foraging: ForagingState,
    pub forage_zones: Vec<ForageZoneDef>,
    pub forage_items: Vec<ForageItemDef>,
    pub companions_state: CompanionsState,
    pub companion_defs: Vec<CompanionDef>,
    pub tools: ToolsState,
    pub tool_defs: Vec<ToolDef>,
    pub affixes: Vec<AffixDef>,
    pub totem_grid: TotemGridState,
    pub totem_defs: Vec<TotemDef>,
    pub tea: TeaState,
    pub tea_defs: Vec<TeaDef>,
    pub genetics: GeneticsState,
    pub genes: Vec<GeneDef>,
    pub bonsai: BonsaiState,
    pub events_state: EventsState,
    pub travelers: Vec<TravelerDef>,
    pub techs: Vec<TechDef>,
    pub unlocked_techs: Vec<String>,
    pub inspirations: Vec<InspirationDef>,
    pub unlocked_inspirations: Vec<String>,
    pub milestones: Vec<MilestoneDef>,
    pub claimed_milestones: Vec<String>,
    pub discovered_crops: Vec<String>,
    pub endgame: EndgameState,
    pub mastery: MasteryState,
    pub active_tasks: Vec<ActiveTaskState>,
    pub task_seq: u64,
    pub stats: StatCache,
    pub inventory: InventoryState,
    pub weather: WeatherState,
    pub ecology: EcologyState,
    pub insects: Vec<InsectDef>,
    pub total_harvests: u64,
    pub completed_tasks: u64,
    pub auto_replant: bool,
    pub boss_hidden: bool,
    pub last_offline_report: Option<OfflineReportDto>,
    pub events: VecDeque<EventLogItem>,
    pub workforce: WorkforcePool,
    pub focus_buffer_secs: f64,
    pub focus_idle_secs: f64,
    pub focus_sensor_mode: FocusSensorMode,
    pub workflow_energy: f64,
    pub overdrive_secs: f64,
    pub tool_enchant_secs: f64,
    pub breeding_catalyst_active: bool,
    pub irrigation_tier: u8,
    pub reclaim_queue: ReclaimQueueState,
    pub last_solar_index: usize,
    pub compendium_state: CompendiumState,
    pub farm_auto_harvest_accum_secs: f64,
    pub era2: Era2State,
    pub era3: Era3State,
    pub era4: Era4State,
    pub era5: Era5State,
    pub era6: Era6State,
    pub lifetime_coins_earned: f64,
    pub heirlooms: Vec<HeirloomSlot>,
    pub chronicles: Vec<ChronicleEntry>,
    pub companion_lineages: Vec<CompanionLineage>,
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
            focus_idle_secs: snap.focus_idle_secs.max(0.0),
            focus_sensor_mode: snap.focus_sensor_mode,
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
            focus_idle_secs: self.focus_idle_secs,
            focus_sensor_mode: self.focus_sensor_mode,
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

}
