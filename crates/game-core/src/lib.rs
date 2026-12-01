pub mod bignum;
pub mod bonsai;
pub mod capability;
pub mod command;
pub mod companions;
pub mod compendium;
pub mod ecology;
pub mod endgame;
pub mod events;
pub mod farming;
pub mod fishing;
pub mod foraging;
pub mod genetics;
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
    CommandResult, DrawerQuickDto, EventLogItem, GameCommand, HudSummaryDto, OfflineReportDto,
    QuickActionItemDto,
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
    default_inspirations, default_milestones, default_techs, inspiration_multiplier, roll_task,
    tech_to_modifier, ActiveTaskState, InspirationDef, InspirationViewDto, MasteryState,
    MilestoneDef, MilestoneMetric, MilestoneViewDto, MiniTaskKind, ProgressionPanelDto,
    TaskViewDto, TasksPanelDto, TechDef, TechPanelDto, TechViewDto,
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
        while active_tasks.len() < 3 {
            active_tasks.push(roll_task(task_seq, &mut rng));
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

            let flux_before = self.offline_flux_secs;
            let (_, _, _, tea_flux_mult) = active_tea_multipliers(&self.tea, &self.tea_defs);
            self.offline_flux_secs = (self.offline_flux_secs + delta_secs * 0.25 * tea_flux_mult)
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
            let report = OfflineReportDto {
                elapsed_secs: delta_secs,
                flux_gained_secs,
                wheat_gained_display: BigNumber::from_f64(approx_gain).format_short(),
                steps_executed: steps + u64::from(rem > 0.0),
                clock_skew_detected: false,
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
    }

    fn market_saturation_active(&self) -> bool {
        self.plots.len() >= 4 || self.discovered_crops.len() >= 4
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

    fn step(&mut self, dt_secs: f64) {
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
        let (weather_speed_mult, weather_moisture_delta, weather_fertility_delta) =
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

        let rate = self.current_rate_f64();
        let gain = BigNumber::from_f64(rate * dt_secs);
        let entry = self
            .resources
            .entry("wheat".to_string())
            .or_insert_with(BigNumber::zero);
        *entry = entry.add(gain);

        let speed_mult = self.focus_tier_multiplier()
            * if self.overdrive_secs > 0.0 { 2.0 } else { 1.0 }
            * if self.irrigation_tier == 1 { 0.85 } else { 1.0 };
        let eff_weather_moisture = match (self.weather.current, self.irrigation_tier) {
            (WeatherKind::Drought, 2) => weather_moisture_delta * 0.5,
            (WeatherKind::Drought, 3) => 0.0,
            _ => weather_moisture_delta,
        };
        let tend_cap = self.farm_tend_capacity();
        for (idx, plot) in self.plots.iter_mut().enumerate() {
            if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                advance_plot(
                    plot,
                    crop,
                    &term,
                    speed_mult,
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
        if advance_bonsai(&mut self.bonsai, dt_secs, self.focus_energy, term.season == "冬") {
            self.push_event(
                format!("案头盆景晋升至 Lv.{}!", self.bonsai.stage),
                Some("fx_bonsai"),
            );
        }
        let traveler_dt = if self.companions_state.is_pigeon_unlocked() {
            dt_secs * 1.35
        } else {
            dt_secs
        };
        if let Some(tr_ev) = advance_events(&mut self.events_state, &self.travelers, traveler_dt, &mut self.rng) {
            self.push_event(tr_ev, Some("fx_traveler"));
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

        self.check_inspirations();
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
        self.events.push_front(EventLogItem {
            ts_ms: self.last_tick_ms,
            text,
            fx_event: fx_event.map(ToString::to_string),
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
                    let next = roll_task(self.task_seq, &mut self.rng);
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
                while self.active_tasks.len() < 3 {
                    let next = roll_task(self.task_seq, &mut self.rng);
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

        HudSummaryDto {
            skin_id: self.skin_id.clone(),
            season_label: term.name.clone(),
            rate_display: format!("{}/s", rate.format_short()),
            focus_pct: self.focus_energy.round() as u8,
            pending_count,
            coin_display: coin.format_short(),
            solar_remaining_secs,
            warehouse_used: self.inventory.used_count(),
            warehouse_capacity: self.inventory.capacity,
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
                enabled: true,
            },
            QuickActionItemDto {
                id: "irrigate_all".to_string(),
                label: "一键灌溉".to_string(),
                badge: None,
                enabled: true,
            },
            QuickActionItemDto {
                id: "sell_warehouse".to_string(),
                label: "出售仓库".to_string(),
                badge: (sellable_count > 0)
                    .then(|| BigNumber::from_f64(wh_val).format_short()),
                enabled: sellable_count > 0,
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
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("钓到首条渔获解锁「拆漂流瓶」".to_string());
        }

        if self.plots.len() >= 4 || self.unlocked_techs.len() >= 2 || self.focus_energy >= 20.0 {
            quick_actions.push(QuickActionItemDto {
                id: "focus_overdrive".to_string(),
                label: "专注过载".to_string(),
                badge: Some(format!("{}%", hud.focus_pct)),
                enabled: self.focus_energy < 99.0,
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("专注达 20% 或开垦第 4 块地解锁「专注过载」".to_string());
        }

        if self.offline_flux_secs >= 60.0 {
            quick_actions.push(QuickActionItemDto {
                id: "consume_flux".to_string(),
                label: "沙漏加速".to_string(),
                badge: Some(format!("{}m", (self.offline_flux_secs / 60.0).floor() as u64)),
                enabled: true,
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
                badge: tea_badge,
                enabled: true,
            });
        }

        if let Some(tr) = &self.events_state.pending_traveler {
            quick_actions.push(QuickActionItemDto {
                id: "resolve_traveler".to_string(),
                label: "接待旅人".to_string(),
                badge: Some(tr.name.clone()),
                enabled: true,
            });
        }

        if self.total_harvests >= 2 && self.events_state.guess.guessed_weather.is_none() {
            quick_actions.push(QuickActionItemDto {
                id: "weather_guess".to_string(),
                label: "气象竞猜".to_string(),
                badge: Some(self.events_state.guess.hint_weather.name().to_string()),
                enabled: true,
            });
        }

        let coin_f64 = self
            .resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero)
            .to_f64_clamped();
        let mut unlocked_tabs = vec!["farming".to_string(), "inventory".to_string()];
        if self.total_harvests >= 1 || self.completed_tasks >= 1 {
            unlocked_tabs.push("tasks".to_string());
        }
        if self.total_harvests >= 2
            || coin_f64 >= 60.0
            || self.fishing.total_catches > 0
            || self.workforce.allocated_on("fishing") > 0
        {
            unlocked_tabs.push("fishing".to_string());
        }
        if self.total_harvests >= 4 || !self.unlocked_techs.is_empty() || self.plots.len() >= 4 {
            unlocked_tabs.push("tech".to_string());
        }
        if self.unlocked_techs.len() >= 2
            || self.workforce.housing_level >= 1
            || self.foraging.total_forages > 0
            || self.workforce.allocated_on("foraging") > 0
        {
            unlocked_tabs.push("foraging".to_string());
        }
        if self.unlocked_techs.len() >= 3
            || self.plots.len() >= 4
            || self.tools.tools.iter().any(|t| t.tier > 0)
        {
            unlocked_tabs.push("craft".to_string());
        }
        if self.compendium_discovered_total() >= 5 || self.unlocked_techs.len() >= 3 {
            unlocked_tabs.push("compendium".to_string());
        }
        if self.unlocked_techs.len() >= 6 || self.plots.len() >= 6 {
            unlocked_tabs.push("wonder".to_string());
        }

        let tab_unlock_hint = if !unlocked_tabs.iter().any(|t| t == "tasks") {
            Some("收获 1 次解锁「任务旅人与竞猜」".to_string())
        } else if !unlocked_tabs.iter().any(|t| t == "fishing") {
            Some("收获 2 次或持有 60 铜钱解锁「溪畔垂钓」".to_string())
        } else if !unlocked_tabs.iter().any(|t| t == "tech") {
            Some("收获 4 次或开垦第 4 块地解锁「农学科技」".to_string())
        } else if !unlocked_tabs.iter().any(|t| t == "foraging") {
            Some("研发 2 项科技或扩建居所解锁「荒野采集与伴侣」".to_string())
        } else if !unlocked_tabs.iter().any(|t| t == "craft") {
            Some("研发 3 项科技或开垦第 4 块地解锁「工具晒茶与生态」".to_string())
        } else if !unlocked_tabs.iter().any(|t| t == "compendium") {
            Some("图鉴点亮 5 项或研发 3 项科技解锁「线索图鉴与丰收祭」".to_string())
        } else if !unlocked_tabs.iter().any(|t| t == "wonder") {
            Some("研发 6 项科技或开垦第 6 块地解锁「育种嫁接与盆景」".to_string())
        } else {
            None
        };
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
        let milestones: Vec<MilestoneViewDto> = self
            .milestones
            .iter()
            .map(|m| {
                let prog = self.milestone_progress(m.metric);
                let claimed = self.claimed_milestones.contains(&m.id);
                MilestoneViewDto {
                    id: m.id.clone(),
                    title: m.title.clone(),
                    progress: prog.min(m.target),
                    target: m.target,
                    reward_coins: m.reward_coins,
                    claimable: !claimed && prog >= m.target,
                    claimed,
                }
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
        }
    }

    pub fn tech_panel(&self) -> TechPanelDto {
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
        assert_eq!(engine.farming_panel().plots.len(), 4);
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
        engine.tick(300_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(600_000);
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
        engine.tick(300_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(600_000);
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
        engine.tick(1_200_000);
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

        engine.tick(1_500_000);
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
        engine.tick(3_600_000);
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
        engine.tick(3_750_000); // finish 120s forge queue
        assert_eq!(engine.craft_panel().tools.tools[0].tier, 1);
        assert!(engine
            .apply_command(GameCommand::ReforgeTool {
                tool_id: "hoe".into(),
            })
            .ok);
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
        assert_eq!(engine.tasks_panel().milestones.len(), 80);
        assert_eq!(engine.compendium_endgame_panel().compendium.total_entries, 264);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(300_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(600_000);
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
        assert_eq!(d0.unlocked_tabs, vec!["farming", "inventory"]);
        assert!(d0
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("任务旅人与竞猜")));

        engine.tick(300_000);
        let farm0 = engine.farming_panel();
        assert!(farm0.plots[0].ready_count > 0);
        assert!(farm0.plots[1].ready_count > 0);

        // Harvest only plot #1; plot #2 remains ready.
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 1 }).ok);
        let farm1 = engine.farming_panel();
        assert_eq!(farm1.plots[0].ready_count, 0);
        assert!(farm1.plots[1].ready_count > 0);

        // After 1st harvest, "tasks" unlocks and next hint points to "溪畔垂钓".
        let d1 = engine.drawer_quick();
        assert!(d1.unlocked_tabs.contains(&"tasks".to_string()));
        assert!(d1
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("溪畔垂钓")));
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 2 }).ok);
        let d2 = engine.drawer_quick();
        assert!(d2.unlocked_tabs.contains(&"fishing".to_string()));
        assert!(d2
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("农学科技")));
    }

    #[test]
    fn farming_workforce_tending_and_auto_harvest_work() {
        let mut engine = GameEngine::new(0);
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
        engine.tick(480_000);
        assert!(engine.inventory_panel().used_count > used_before);
        // Plot #3 remains untended and capped at ready_count == 1.
        assert_eq!(engine.farming_panel().plots[2].ready_count, 1);
    }
}
