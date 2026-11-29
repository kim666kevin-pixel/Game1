use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::bignum::BigNumber;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error("unsupported future save schema_version {0} (current {CURRENT_SCHEMA_VERSION})")]
    UnsupportedFutureVersion(u32),
    #[error("failed to parse snapshot json: {0}")]
    InvalidJson(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSnapshot {
    pub schema_version: u32,
    pub revision: u64,
    pub last_tick_ms: i64,
    pub rng_seed: [u8; 32],
    pub rng_word_pos: u128,
    pub focus_energy: f64,
    pub skin_id: String,
    pub resources: HashMap<String, BigNumber>,
}

impl Default for SaveSnapshot {
    fn default() -> Self {
        let mut resources = HashMap::new();
        resources.insert("coin".to_string(), BigNumber::zero());
        resources.insert("wheat".to_string(), BigNumber::zero());
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            revision: 0,
            last_tick_ms: 0,
            rng_seed: [7u8; 32],
            rng_word_pos: 0,
            focus_energy: 0.0,
            skin_id: "ime".to_string(),
            resources,
        }
    }
}

/// Chained schema migrator ensuring forward compatibility across releases.
pub fn migrate_snapshot(mut snapshot: SaveSnapshot) -> Result<SaveSnapshot, SnapshotError> {
    if snapshot.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(SnapshotError::UnsupportedFutureVersion(
            snapshot.schema_version,
        ));
    }
    while snapshot.schema_version < CURRENT_SCHEMA_VERSION {
        // Future migrations: match snapshot.schema_version { 1 => ..., _ => break }
        snapshot.schema_version += 1;
    }
    Ok(snapshot)
}
