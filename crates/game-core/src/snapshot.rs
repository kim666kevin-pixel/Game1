use std::collections::HashMap;
use std::io::{Read, Write};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use crc32fast::Hasher;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::bignum::BigNumber;
use crate::bonsai::BonsaiState;
use crate::companions::CompanionsState;
use crate::compendium::CompendiumState;
use crate::ecology::EcologyState;
use crate::endgame::EndgameState;
use crate::era2::Era2State;
use crate::era3::Era3State;
use crate::era4::Era4State;
use crate::era5::Era5State;
use crate::era6::Era6State;
use crate::events::EventsState;
use crate::heirloom::{default_lineages, ChronicleEntry, CompanionLineage, HeirloomSlot};
use crate::farming::{PlotState, ReclaimQueueState};
use crate::fishing::FishingState;
use crate::foraging::ForagingState;
use crate::genetics::GeneticsState;
use crate::inventory::InventoryState;
use crate::progression::{ActiveTaskState, MasteryState};
use crate::tea::TeaState;
use crate::tools::ToolsState;
use crate::totem_grid::TotemGridState;
use crate::weather::WeatherState;
use crate::workforce::WorkforcePool;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;
const SAVE_CODE_PREFIX: &str = "G1S1:";

#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error("unsupported future save schema_version {0} (current {CURRENT_SCHEMA_VERSION})")]
    UnsupportedFutureVersion(u32),
    #[error("failed to parse snapshot json: {0}")]
    InvalidJson(#[from] serde_json::Error),
    #[error("invalid save format")]
    InvalidFormat,
    #[error("save checksum mismatch")]
    ChecksumMismatch,
    #[error("failed to decompress snapshot")]
    DecompressionFailed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveSnapshot {
    pub schema_version: u32,
    pub revision: u64,
    pub last_tick_ms: i64,
    pub rng_seed: [u8; 32],
    pub rng_word_pos: u128,
    pub focus_energy: f64,
    pub offline_flux_secs: f64,
    pub perennial_age_secs: f64,
    pub world_time_secs: f64,
    pub auto_replant: bool,
    pub skin_id: String,
    pub plots: Vec<PlotState>,
    pub fishing: FishingState,
    pub unlocked_techs: Vec<String>,
    pub mastery: MasteryState,
    pub active_tasks: Vec<ActiveTaskState>,
    pub task_seq: u64,
    pub resources: HashMap<String, BigNumber>,
    pub inventory: InventoryState,
    pub total_harvests: u64,
    pub completed_tasks: u64,
    pub weather: WeatherState,
    pub ecology: EcologyState,
    pub foraging: ForagingState,
    pub companions: CompanionsState,
    pub tools: ToolsState,
    pub totem_grid: TotemGridState,
    pub tea: TeaState,
    pub genetics: GeneticsState,
    pub bonsai: BonsaiState,
    pub events_state: EventsState,
    pub unlocked_inspirations: Vec<String>,
    pub claimed_milestones: Vec<String>,
    pub discovered_crops: Vec<String>,
    pub endgame: EndgameState,
    pub workforce: WorkforcePool,
    pub focus_buffer_secs: f64,
    #[serde(default)]
    pub focus_idle_secs: f64,
    #[serde(default)]
    pub focus_sensor_mode: crate::command::FocusSensorMode,
    pub workflow_energy: f64,
    pub overdrive_secs: f64,
    pub tool_enchant_secs: f64,
    pub breeding_catalyst_active: bool,
    pub irrigation_tier: u8,
    pub reclaim_queue: ReclaimQueueState,
    pub last_solar_index: usize,
    pub compendium_state: CompendiumState,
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
            offline_flux_secs: 0.0,
            perennial_age_secs: 0.0,
            world_time_secs: 0.0,
            auto_replant: true,
            skin_id: "ime".to_string(),
            plots: Vec::new(),
            fishing: FishingState::default(),
            unlocked_techs: Vec::new(),
            mastery: MasteryState::default(),
            active_tasks: Vec::new(),
            task_seq: 1,
            resources,
            inventory: InventoryState::default(),
            total_harvests: 0,
            completed_tasks: 0,
            weather: WeatherState::default(),
            ecology: EcologyState::default(),
            foraging: ForagingState::default(),
            companions: CompanionsState::default(),
            tools: ToolsState::default(),
            totem_grid: TotemGridState::default(),
            tea: TeaState::default(),
            genetics: GeneticsState::default(),
            bonsai: BonsaiState::default(),
            events_state: EventsState::default(),
            unlocked_inspirations: Vec::new(),
            claimed_milestones: Vec::new(),
            discovered_crops: Vec::new(),
            endgame: EndgameState::default(),
            workforce: WorkforcePool::default(),
            focus_buffer_secs: 0.0,
            focus_idle_secs: 0.0,
            focus_sensor_mode: crate::command::FocusSensorMode::Standard,
            workflow_energy: 0.0,
            overdrive_secs: 0.0,
            tool_enchant_secs: 0.0,
            breeding_catalyst_active: false,
            irrigation_tier: 0,
            reclaim_queue: ReclaimQueueState::default(),
            last_solar_index: 0,
            compendium_state: CompendiumState::default(),
            era2: Era2State::default(),
            era3: Era3State::default(),
            era4: Era4State::default(),
            era5: Era5State::default(),
            era6: Era6State::default(),
            lifetime_coins_earned: 0.0,
            heirlooms: Vec::new(),
            chronicles: Vec::new(),
            companion_lineages: default_lineages(),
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
        snapshot.schema_version += 1;
    }
    Ok(snapshot)
}

/// Encodes snapshot as [4-byte BE CRC32][gzipped JSON].
pub fn encode_compressed_snapshot(snap: &SaveSnapshot) -> Result<Vec<u8>, SnapshotError> {
    let json = serde_json::to_vec(snap)?;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(&json)
        .map_err(|_| SnapshotError::InvalidFormat)?;
    let compressed = encoder.finish().map_err(|_| SnapshotError::InvalidFormat)?;

    let mut hasher = Hasher::new();
    hasher.update(&compressed);
    let crc = hasher.finalize();

    let mut out = Vec::with_capacity(4 + compressed.len());
    out.extend_from_slice(&crc.to_be_bytes());
    out.extend_from_slice(&compressed);
    Ok(out)
}

pub fn decode_compressed_snapshot(bytes: &[u8]) -> Result<SaveSnapshot, SnapshotError> {
    if bytes.len() < 5 {
        return Err(SnapshotError::InvalidFormat);
    }
    let expected_crc = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let payload = &bytes[4..];

    let mut hasher = Hasher::new();
    hasher.update(payload);
    if hasher.finalize() != expected_crc {
        return Err(SnapshotError::ChecksumMismatch);
    }

    let mut decoder = GzDecoder::new(payload);
    let mut json = Vec::new();
    decoder
        .read_to_end(&mut json)
        .map_err(|_| SnapshotError::DecompressionFailed)?;
    let snap: SaveSnapshot = serde_json::from_slice(&json)?;
    migrate_snapshot(snap)
}

pub fn export_save_code(snap: &SaveSnapshot) -> Result<String, SnapshotError> {
    let encoded = encode_compressed_snapshot(snap)?;
    Ok(format!("{SAVE_CODE_PREFIX}{}", BASE64_STANDARD.encode(encoded)))
}

pub fn import_save_code(code: &str) -> Result<SaveSnapshot, SnapshotError> {
    let trimmed = code.trim();
    let b64 = trimmed
        .strip_prefix(SAVE_CODE_PREFIX)
        .ok_or(SnapshotError::InvalidFormat)?;
    let bytes = BASE64_STANDARD
        .decode(b64)
        .map_err(|_| SnapshotError::InvalidFormat)?;
    decode_compressed_snapshot(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_save_code_and_corrupt_checksum_rejected() {
        let mut snap = SaveSnapshot::default();
        snap.revision = 42;
        snap.offline_flux_secs = 3600.0;
        snap.resources
            .insert("wheat".into(), BigNumber::from_f64(12345.0));

        let code = export_save_code(&snap).expect("export must succeed");
        assert!(code.starts_with(SAVE_CODE_PREFIX));

        let restored = import_save_code(&code).expect("import must succeed");
        assert_eq!(restored.revision, 42);
        assert_eq!(restored.offline_flux_secs, 3600.0);

        // Corrupt a byte in compressed binary payload
        let mut raw = encode_compressed_snapshot(&snap).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0xFF;
        assert!(matches!(
            decode_compressed_snapshot(&raw),
            Err(SnapshotError::ChecksumMismatch)
        ));
    }
}
