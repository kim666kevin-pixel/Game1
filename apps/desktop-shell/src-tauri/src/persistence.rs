use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use game_core::snapshot::{decode_compressed_snapshot, encode_compressed_snapshot, SaveSnapshot};

const LATEST_FILE: &str = "save_latest.g1z";
const TMP_FILE: &str = "save_latest.g1z.tmp";
const BAK_FILES: [&str; 3] = ["save_bak_1.g1z", "save_bak_2.g1z", "save_bak_3.g1z"];

#[derive(Debug, Clone)]
pub struct SaveStore {
    dir: PathBuf,
}

impl SaveStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    fn move_replace(src: &Path, dst: &Path) -> Result<(), String> {
        if !src.exists() {
            return Ok(());
        }
        if dst.exists() {
            let _ = fs::remove_file(dst);
        }
        fs::rename(src, dst).map_err(|e| e.to_string())
    }

    pub fn save_atomic(&self, snap: &SaveSnapshot) -> Result<(), String> {
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let encoded = encode_compressed_snapshot(snap).map_err(|e| e.to_string())?;

        let tmp_path = self.dir.join(TMP_FILE);
        {
            let mut file = File::create(&tmp_path).map_err(|e| e.to_string())?;
            file.write_all(&encoded).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
        }

        // Read back and verify CRC32 + gzip + schema before touching live saves
        let verify_bytes = fs::read(&tmp_path).map_err(|e| e.to_string())?;
        decode_compressed_snapshot(&verify_bytes).map_err(|e| e.to_string())?;

        // Rotate up to 3 rolling backups
        let bak3 = self.dir.join(BAK_FILES[2]);
        let bak2 = self.dir.join(BAK_FILES[1]);
        let bak1 = self.dir.join(BAK_FILES[0]);
        let latest = self.dir.join(LATEST_FILE);

        if bak3.exists() {
            let _ = fs::remove_file(&bak3);
        }
        Self::move_replace(&bak2, &bak3)?;
        Self::move_replace(&bak1, &bak2)?;
        Self::move_replace(&latest, &bak1)?;
        Self::move_replace(&tmp_path, &latest)?;
        Ok(())
    }

    pub fn load_best(&self) -> Option<SaveSnapshot> {
        let candidates = [LATEST_FILE, BAK_FILES[0], BAK_FILES[1], BAK_FILES[2]];
        for name in candidates {
            let path = self.dir.join(name);
            if let Ok(bytes) = fs::read(&path) {
                if let Ok(snap) = decode_compressed_snapshot(&bytes) {
                    return Some(snap);
                }
            }
        }
        None
    }
}

#[derive(Clone)]
pub struct AsyncSaveHandle {
    tx: mpsc::Sender<SaveSnapshot>,
}

impl AsyncSaveHandle {
    pub fn spawn(store: SaveStore) -> Self {
        let (tx, rx) = mpsc::channel::<SaveSnapshot>();
        std::thread::spawn(move || {
            while let Ok(mut latest) = rx.recv() {
                // Coalesce bursty queued saves so only the newest snapshot is written
                while let Ok(newer) = rx.try_recv() {
                    latest = newer;
                }
                let _ = store.save_atomic(&latest);
            }
        });
        Self { tx }
    }

    pub fn enqueue(&self, snap: SaveSnapshot) {
        let _ = self.tx.send(snap);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_save_rotates_backups_and_recovers_from_corrupted_latest() {
        let unique = format!(
            "game1_save_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(unique);
        let store = SaveStore::new(dir.clone());

        for rev in 1..=3u64 {
            let mut snap = SaveSnapshot::default();
            snap.revision = rev;
            store.save_atomic(&snap).expect("save must succeed");
        }

        // Corrupt save_latest.g1z and verify fallback to save_bak_1.g1z (revision 2)
        fs::write(dir.join(LATEST_FILE), b"corrupted_payload").unwrap();
        let recovered = store.load_best().expect("must recover from backup");
        assert_eq!(recovered.revision, 2);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stress_100_atomic_saves_zero_corruption() {
        let unique = format!(
            "game1_stress100_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(unique);
        let store = SaveStore::new(dir.clone());

        for rev in 1..=100u64 {
            let mut snap = SaveSnapshot::default();
            snap.revision = rev;
            store.save_atomic(&snap).expect("save 100x must succeed");
        }

        fs::write(dir.join(LATEST_FILE), b"power_loss_mid_write").unwrap();
        let recovered = store.load_best().expect("must recover rev 99");
        assert_eq!(recovered.revision, 99);

        let _ = fs::remove_dir_all(&dir);
    }
}
