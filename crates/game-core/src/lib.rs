pub mod bignum;
pub mod command;
pub mod modifier;
pub mod snapshot;

use std::collections::HashMap;

use rand_chacha::ChaCha8Rng;
use rand_core::{RngCore, SeedableRng};

use crate::bignum::{softcap, BigNumber};
use crate::command::{CommandResult, GameCommand, HudSummaryDto};
use crate::modifier::StatCache;
use crate::snapshot::{migrate_snapshot, SaveSnapshot, SnapshotError};

const MAX_OFFLINE_SECS: f64 = 604_800.0; // 7 days safety clamp
const MACRO_STEP_SECS: f64 = 60.0;

/// Deterministic headless game engine: never reads wall-clock or OS entropy directly.
pub struct GameEngine {
    revision: u64,
    last_tick_ms: i64,
    rng_seed: [u8; 32],
    rng: ChaCha8Rng,
    focus_energy: f64,
    skin_id: String,
    resources: HashMap<String, BigNumber>,
    stats: StatCache,
    pending_harvests: u32,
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
        Ok(Self {
            revision: snap.revision,
            last_tick_ms: snap.last_tick_ms,
            rng_seed: snap.rng_seed,
            rng,
            focus_energy: snap.focus_energy.clamp(0.0, 100.0),
            skin_id: snap.skin_id,
            resources: snap.resources,
            stats: StatCache::default(),
            pending_harvests: 1,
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
            skin_id: self.skin_id.clone(),
            resources: self.resources.clone(),
        }
    }

    /// Advances simulation using explicit caller-provided timestamp (clamps negative clock skew to 0).
    pub fn tick(&mut self, now_ms: i64) {
        let raw_delta_secs = (now_ms - self.last_tick_ms) as f64 / 1000.0;
        let delta_secs = raw_delta_secs.clamp(0.0, MAX_OFFLINE_SECS);
        self.last_tick_ms = now_ms.max(self.last_tick_ms);
        if delta_secs <= 0.0 {
            return;
        }

        if delta_secs > MACRO_STEP_SECS {
            let steps = (delta_secs / MACRO_STEP_SECS).floor() as u64;
            let rem = delta_secs - (steps as f64 * MACRO_STEP_SECS);
            for _ in 0..steps {
                self.step(MACRO_STEP_SECS);
            }
            if rem > 0.0 {
                self.step(rem);
            }
        } else {
            self.step(delta_secs);
        }
    }

    fn step(&mut self, dt_secs: f64) {
        let base_rate = self.stats.evaluate("farming", 1.2);
        let focus_mult = 1.0 + softcap(self.focus_energy / 50.0, 2.0, 0.55);
        let gain = BigNumber::from_f64(base_rate * focus_mult * dt_secs);
        let entry = self
            .resources
            .entry("wheat".to_string())
            .or_insert_with(BigNumber::zero);
        *entry = entry.add(gain);

        // Smooth focus decay when idle
        self.focus_energy = (self.focus_energy - 0.15 * dt_secs).max(0.0);
        self.revision += 1;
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
                format!("已收获 {node_group}，获得 {} 铜钱", bonus.format_short())
            }
            GameCommand::PulseFocus { active_secs } => {
                self.focus_energy = (self.focus_energy + active_secs.max(0.0) * 1.5).min(100.0);
                "专注能量已充能".to_string()
            }
            GameCommand::ToggleDisguiseSkin { skin_id } => {
                self.skin_id = skin_id;
                format!("已切换伪装皮肤: {}", self.skin_id)
            }
            GameCommand::SetBossHidden { hidden } => {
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
        let base_rate = self.stats.evaluate("farming", 1.2);
        let focus_mult = 1.0 + softcap(self.focus_energy / 50.0, 2.0, 0.55);
        let rate = BigNumber::from_f64(base_rate * focus_mult);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_skew_negative_delta_is_clamped() {
        let mut engine = GameEngine::new(100_000);
        engine.tick(50_000);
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
}
