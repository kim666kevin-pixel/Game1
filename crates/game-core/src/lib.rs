pub mod bignum;
pub mod command;
pub mod farming;
pub mod fishing;
pub mod modifier;
pub mod progression;
pub mod snapshot;

use std::collections::{HashMap, VecDeque};

use rand_chacha::ChaCha8Rng;
use rand_core::{RngCore, SeedableRng};

use crate::bignum::{softcap, BigNumber};
use crate::command::{
    CommandResult, DrawerQuickDto, EventLogItem, GameCommand, HudSummaryDto, OfflineReportDto,
};
use crate::farming::{
    advance_plot, current_solar_term, default_crops, default_solar_terms, find_crop,
    next_plot_unlock_cost, starter_plots, switch_plot_crop, CropCatalogItemDto, CropCategory,
    CropDef, FarmingPanelDto, PlotState, PlotViewDto, SolarTermDef, MAX_PLOTS,
};
use crate::fishing::{
    advance_fishing, default_fish, default_spots, FishDef, FishingPanelDto, FishingSpotDef,
    FishingSpotViewDto, FishingState,
};
use crate::modifier::StatCache;
use crate::progression::{
    default_techs, roll_task, tech_to_modifier, ActiveTaskState, MasteryState, MiniTaskKind,
    ProgressionPanelDto, TaskViewDto, TechDef, TechViewDto,
};
use crate::snapshot::{migrate_snapshot, SaveSnapshot, SnapshotError};

const MAX_OFFLINE_SECS: f64 = 604_800.0; // 7 days safety clamp
const MAX_OFFLINE_FLUX_SECS: f64 = 57_600.0; // 16 hours cap
const MACRO_STEP_SECS: f64 = 60.0;
const MAX_EVENT_LOG_LEN: usize = 20;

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
    techs: Vec<TechDef>,
    unlocked_techs: Vec<String>,
    mastery: MasteryState,
    active_tasks: Vec<ActiveTaskState>,
    task_seq: u64,
    stats: StatCache,
    auto_replant: bool,
    boss_hidden: bool,
    last_offline_report: Option<OfflineReportDto>,
    events: VecDeque<EventLogItem>,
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
            techs,
            unlocked_techs: snap.unlocked_techs,
            mastery: snap.mastery,
            active_tasks,
            task_seq,
            stats,
            auto_replant: snap.auto_replant,
            boss_hidden: false,
            last_offline_report: None,
            events,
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
            self.offline_flux_secs =
                (self.offline_flux_secs + delta_secs * 0.25).min(MAX_OFFLINE_FLUX_SECS);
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

    fn focus_multiplier(&mut self) -> f64 {
        let focus_tech = self.stats.evaluate("focus", 1.0);
        1.0 + softcap((self.focus_energy / 50.0) * focus_tech, 2.0, 0.55)
    }

    fn current_rate_f64(&mut self) -> f64 {
        let base_rate = self.stats.evaluate("farming", 1.2) * (self.plots.len().max(1) as f64 / 3.0);
        let focus_mult = self.focus_multiplier();
        let mastery_mult = self.mastery.global_multiplier();
        base_rate * focus_mult * self.perennial_multiplier() * mastery_mult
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

        let rate = self.current_rate_f64();
        let gain = BigNumber::from_f64(rate * dt_secs);
        let entry = self
            .resources
            .entry("wheat".to_string())
            .or_insert_with(BigNumber::zero);
        *entry = entry.add(gain);

        let speed_mult = 1.0 + softcap(self.focus_energy / 60.0, 1.5, 0.55);
        for plot in &mut self.plots {
            if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                advance_plot(plot, crop, &term, speed_mult, dt_secs);
            }
        }

        let fish_speed = self.stats.evaluate("fishing", 1.0);
        let catches = advance_fishing(
            &mut self.fishing,
            &self.spots,
            &self.fish,
            fish_speed,
            self.focus_energy,
            dt_secs,
            &mut self.rng,
        );
        if !catches.is_empty() {
            let mut total_fish_coins = 0.0;
            for c in &catches {
                total_fish_coins += c.value;
                self.mastery.add_xp(&c.fish_id, 15.0);
                if c.newly_discovered {
                    self.push_event(format!("垂钓解锁新图鉴: {}", c.fish_name), Some("fx_fish"));
                }
            }
            let coin = self
                .resources
                .entry("coin".to_string())
                .or_insert_with(BigNumber::zero);
            *coin = coin.add(BigNumber::from_f64(total_fish_coins));
            self.advance_task_progress(MiniTaskKind::FishCount, catches.len() as u32);
        }

        self.focus_energy = (self.focus_energy - 0.15 * dt_secs).max(0.0);
        self.revision += 1;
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

    pub fn apply_command(&mut self, cmd: GameCommand) -> CommandResult {
        let mut ok = true;
        let message = match cmd {
            GameCommand::HarvestAll { node_group } => {
                let term = current_solar_term(self.world_time_secs, &self.solar_terms).clone();
                let mut total_coins = 0.0f64;
                let mut total_units = 0u32;

                for plot in &mut self.plots {
                    if plot.ready_count > 0 {
                        if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                            let units = plot.ready_count;
                            total_units += units;
                            let price_mult =
                                if term.name == "霜降" && crop.category == CropCategory::Root {
                                    2.0
                                } else {
                                    1.0
                                };
                            let yield_val = (units as f64) * crop.base_yield;
                            let res = self
                                .resources
                                .entry(crop.id.clone())
                                .or_insert_with(BigNumber::zero);
                            *res = res.add(BigNumber::from_f64(yield_val));
                            self.mastery.add_xp(&crop.id, (units as f64) * 12.0);
                            total_coins += yield_val * crop.base_price * price_mult;
                        }
                        plot.ready_count = 0;
                    }
                }

                if total_coins <= 0.0 {
                    total_coins = 8.0 + (self.rng.next_u32() % 5) as f64;
                }
                let mastery_mult = self.mastery.global_multiplier();
                let bonus = BigNumber::from_f64(total_coins * mastery_mult);
                let coin = self
                    .resources
                    .entry("coin".to_string())
                    .or_insert_with(BigNumber::zero);
                *coin = coin.add(bonus);
                self.advance_task_progress(MiniTaskKind::HarvestCount, 1);
                let msg = format!(
                    "已收获 {node_group} ({total_units}轮)，获得 {} 铜钱",
                    bonus.format_short()
                );
                self.push_event(msg.clone(), Some("fx_harvest"));
                msg
            }
            GameCommand::PlantCrop { plot_id, crop_id } => {
                if let Some(crop) = find_crop(&self.crops, &crop_id).cloned() {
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
                    format!("未知作物 {crop_id}")
                }
            }
            GameCommand::IrrigateAll => {
                for plot in &mut self.plots {
                    plot.moisture = 100.0;
                }
                self.advance_task_progress(MiniTaskKind::IrrigateCount, 1);
                let msg = "全地块已灌溉至 100% 湿度".to_string();
                self.push_event(msg.clone(), Some("fx_irrigate"));
                msg
            }
            GameCommand::UnlockPlot => {
                if self.plots.len() >= MAX_PLOTS {
                    ok = false;
                    "已达到 v0.1 最大地块数 (9块)".to_string()
                } else {
                    let cost = BigNumber::from_f64(next_plot_unlock_cost(self.plots.len()) as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        let next_id = (self.plots.len() + 1) as u32;
                        self.plots.push(PlotState {
                            plot_id: next_id,
                            crop_id: "wheat".into(),
                            progress_secs: 0.0,
                            ready_count: 0,
                            fertility: 90.0,
                            moisture: 90.0,
                            last_category: Some(CropCategory::Grain),
                            rotation_streak: 0,
                        });
                        let msg = format!("成功开垦新地块 #{next_id}");
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("铜钱不足，需要 {}", cost.format_short())
                    }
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
                    let msg = format!("拆开漂流瓶: +{coin_bonus:.0} 铜钱, +120s 沙漏");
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
            GameCommand::PulseFocus { active_secs } => {
                self.focus_energy = (self.focus_energy + active_secs.max(0.0) * 1.5).min(100.0);
                "专注能量已充能".to_string()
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
                let msg = "激活专注过载，能量槽已满 (100%)".to_string();
                self.push_event(msg.clone(), Some("fx_overdrive"));
                msg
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
        HudSummaryDto {
            skin_id: self.skin_id.clone(),
            season_label: term.name.clone(),
            rate_display: format!("{}/s", rate.format_short()),
            focus_pct: self.focus_energy.round() as u8,
            pending_count,
            coin_display: coin.format_short(),
        }
    }

    pub fn drawer_quick(&mut self) -> DrawerQuickDto {
        DrawerQuickDto {
            hud: self.hud_summary(),
            recent_events: self.events.iter().take(5).cloned().collect(),
            auto_replant: self.auto_replant,
            boss_hidden: self.boss_hidden,
            offline_flux_secs: self.offline_flux_secs.round() as u64,
            last_offline_report: self.last_offline_report.clone(),
        }
    }

    pub fn farming_panel(&self) -> FarmingPanelDto {
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let plots = self
            .plots
            .iter()
            .map(|p| {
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
                    rotation_streak: p.rotation_streak,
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
                grow_secs: c.grow_secs,
                base_yield: c.base_yield,
                base_price: c.base_price,
                asset_key: c.asset_key.clone(),
            })
            .collect();

        FarmingPanelDto {
            solar_term: term.name.clone(),
            season: term.season.clone(),
            solar_effect: term.effect_desc.clone(),
            unlock_cost: next_plot_unlock_cost(self.plots.len()),
            can_unlock_more: self.plots.len() < MAX_PLOTS,
            plots,
            catalog,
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

        FishingPanelDto {
            active_spot_id: self.fishing.active_spot_id.clone(),
            cast_progress_pct,
            bottle_count: self.fishing.bottle_count,
            total_catches: self.fishing.total_catches,
            discovered_count: self.fishing.discovered_fish.len(),
            total_fish_count: self.fish.len(),
            spots,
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
        engine.tick(300_000);
        let res = engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(res.ok);
        assert!(engine.export_snapshot().resources["coin"].to_f64_clamped() >= 150.0);
        let unlock = engine.apply_command(GameCommand::UnlockPlot);
        assert!(unlock.ok);
        assert_eq!(engine.farming_panel().plots.len(), 4);
    }

    #[test]
    fn tech_unlock_fishing_and_task_claim_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        engine.tick(300_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        let tech = engine.apply_command(GameCommand::UnlockTech {
            tech_id: "t_farm_1".into(),
        });
        assert!(tech.ok);
        assert_eq!(engine.progression_panel().unlocked_tech_count, 1);
        assert!(engine.fishing_panel().total_catches > 0);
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
                engine.apply_command(GameCommand::PulseFocus { active_secs: 60.0 });
                now_ms += 3_600 * 1000;
                engine.tick(now_ms);
                engine.apply_command(GameCommand::HarvestAll {
                    node_group: "farming".into(),
                });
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
        assert!(day1_techs < 24, "Day 1 should not finish all 24 techs: {day1_techs}");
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
}
