pub mod bignum;
pub mod command;
pub mod modifier;
pub mod snapshot;

use std::collections::{HashMap, VecDeque};

use rand_chacha::ChaCha8Rng;
use rand_core::{RngCore, SeedableRng};

use crate::bignum::{softcap, BigNumber};
use crate::command::{
    CommandResult, DrawerQuickDto, EventLogItem, GameCommand, HudSummaryDto, OfflineReportDto,
};
use crate::modifier::StatCache;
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
    skin_id: String,
    resources: HashMap<String, BigNumber>,
    stats: StatCache,
    pending_harvests: u32,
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
        Ok(Self {
            revision: snap.revision,
            last_tick_ms: snap.last_tick_ms,
            rng_seed: snap.rng_seed,
            rng,
            focus_energy: snap.focus_energy.clamp(0.0, 100.0),
            offline_flux_secs: snap.offline_flux_secs.clamp(0.0, MAX_OFFLINE_FLUX_SECS),
            perennial_age_secs: snap.perennial_age_secs.max(0.0),
            skin_id: snap.skin_id,
            resources: snap.resources,
            stats: StatCache::default(),
            pending_harvests: 1,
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
            auto_replant: self.auto_replant,
            skin_id: self.skin_id.clone(),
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

            // Layer 1 (Analytic): offline flux & perennial orchard age compound curve
            let flux_before = self.offline_flux_secs;
            self.offline_flux_secs =
                (self.offline_flux_secs + delta_secs * 0.25).min(MAX_OFFLINE_FLUX_SECS);
            let flux_gained_secs = self.offline_flux_secs - flux_before;
            self.perennial_age_secs += delta_secs;

            // Layer 2 (60s macro-step): coupled production & focus decay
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

    fn current_rate_f64(&mut self) -> f64 {
        let base_rate = self.stats.evaluate("farming", 1.2);
        let focus_mult = 1.0 + softcap(self.focus_energy / 50.0, 2.0, 0.55);
        base_rate * focus_mult * self.perennial_multiplier()
    }

    fn step(&mut self, dt_secs: f64) {
        let rate = self.current_rate_f64();
        let gain = BigNumber::from_f64(rate * dt_secs);
        let entry = self
            .resources
            .entry("wheat".to_string())
            .or_insert_with(BigNumber::zero);
        *entry = entry.add(gain);

        // Smooth focus decay when idle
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
        let message = match cmd {
            GameCommand::HarvestAll { node_group } => {
                let bonus = BigNumber::from_f64(12.0 + (self.rng.next_u32() % 5) as f64);
                let coin = self
                    .resources
                    .entry("coin".to_string())
                    .or_insert_with(BigNumber::zero);
                *coin = coin.add(bonus);
                self.pending_harvests = 0;
                let msg = format!("已收获 {node_group}，获得 {} 铜钱", bonus.format_short());
                self.push_event(msg.clone(), Some("fx_harvest"));
                msg
            }
            GameCommand::PulseFocus { active_secs } => {
                self.focus_energy = (self.focus_energy + active_secs.max(0.0) * 1.5).min(100.0);
                "专注能量已充能".to_string()
            }
            GameCommand::ConsumeOfflineFlux { secs } => {
                let used = secs.clamp(0.0, self.offline_flux_secs);
                if used <= 0.0 {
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
            ok: true,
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
        HudSummaryDto {
            skin_id: self.skin_id.clone(),
            season_label: "立春".to_string(),
            rate_display: format!("{}/s", rate.format_short()),
            focus_pct: self.focus_energy.round() as u8,
            pending_count: self.pending_harvests,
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
