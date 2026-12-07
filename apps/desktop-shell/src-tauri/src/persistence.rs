use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

use game_core::snapshot::{decode_compressed_snapshot, encode_compressed_snapshot, SaveSnapshot};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveStatus {
    pub last_save_ok: bool,
    pub last_save_error: Option<String>,
    pub last_saved_ts_ms: i64,
}

impl Default for SaveStatus {
    fn default() -> Self {
        Self {
            last_save_ok: true,
            last_save_error: None,
            last_saved_ts_ms: 0,
        }
    }
}

fn current_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

enum SaveMsg {
    Enqueue(SaveSnapshot),
    FlushSync(SaveSnapshot, mpsc::Sender<Result<(), String>>),
    Shutdown(mpsc::Sender<()>),
}

fn record_save_result(
    store: &SaveStore,
    status: &Arc<Mutex<SaveStatus>>,
    snap: &SaveSnapshot,
) -> Result<(), String> {
    let res = store.save_atomic(snap);
    if let Ok(mut st) = status.lock() {
        match &res {
            Ok(()) => {
                st.last_save_ok = true;
                st.last_save_error = None;
                st.last_saved_ts_ms = current_epoch_ms();
            }
            Err(err) => {
                st.last_save_ok = false;
                st.last_save_error = Some(err.clone());
            }
        }
    }
    res
}

#[derive(Clone)]
pub struct AsyncSaveHandle {
    tx: mpsc::Sender<SaveMsg>,
    status: Arc<Mutex<SaveStatus>>,
    worker: Arc<Mutex<Option<JoinHandle<()>>>>,
    store: SaveStore,
}

impl AsyncSaveHandle {
    pub fn spawn(store: SaveStore) -> Self {
        let (tx, rx) = mpsc::channel::<SaveMsg>();
        let status = Arc::new(Mutex::new(SaveStatus::default()));
        let worker_status = Arc::clone(&status);
        let worker_store = store.clone();

        let handle = std::thread::spawn(move || {
            while let Ok(msg) = rx.recv() {
                match msg {
                    SaveMsg::Enqueue(mut latest) => {
                        let mut pending_flush: Option<(SaveSnapshot, mpsc::Sender<Result<(), String>>)> = None;
                        let mut shutdown_ack: Option<mpsc::Sender<()>> = None;

                        // Coalesce bursty queued saves so only the newest snapshot is written
                        while let Ok(next) = rx.try_recv() {
                            match next {
                                SaveMsg::Enqueue(newer) => latest = newer,
                                SaveMsg::FlushSync(flush_snap, ack) => {
                                    if let Some((_, prev_ack)) = pending_flush.take() {
                                        let _ = prev_ack.send(Ok(()));
                                    }
                                    pending_flush = Some((flush_snap, ack));
                                }
                                SaveMsg::Shutdown(ack) => {
                                    shutdown_ack = Some(ack);
                                    break;
                                }
                            }
                        }

                        if let Some((flush_snap, ack)) = pending_flush {
                            let res = record_save_result(&worker_store, &worker_status, &flush_snap);
                            let _ = ack.send(res);
                        } else {
                            let _ = record_save_result(&worker_store, &worker_status, &latest);
                        }

                        if let Some(ack) = shutdown_ack {
                            let _ = ack.send(());
                            break;
                        }
                    }
                    SaveMsg::FlushSync(snap, ack) => {
                        let res = record_save_result(&worker_store, &worker_status, &snap);
                        let _ = ack.send(res);
                    }
                    SaveMsg::Shutdown(ack) => {
                        let _ = ack.send(());
                        break;
                    }
                }
            }
        });

        Self {
            tx,
            status,
            worker: Arc::new(Mutex::new(Some(handle))),
            store,
        }
    }

    pub fn enqueue(&self, snap: SaveSnapshot) {
        let _ = self.tx.send(SaveMsg::Enqueue(snap));
    }

    /// Synchronously flushes the given snapshot through the save worker (or directly if stopped)
    /// so quit/close paths never race with process termination.
    pub fn flush_sync(&self, snap: &SaveSnapshot) -> Result<(), String> {
        let (ack_tx, ack_rx) = mpsc::channel();
        if self.tx.send(SaveMsg::FlushSync(snap.clone(), ack_tx)).is_ok() {
            if let Ok(res) = ack_rx.recv() {
                return res;
            }
        }
        record_save_result(&self.store, &self.status, snap)
    }

    /// Signals the background save worker to finish pending work and joins the thread.
    pub fn shutdown_and_join(&self) {
        let (ack_tx, ack_rx) = mpsc::channel();
        if self.tx.send(SaveMsg::Shutdown(ack_tx)).is_ok() {
            let _ = ack_rx.recv();
        }
        if let Ok(mut guard) = self.worker.lock() {
            if let Some(handle) = guard.take() {
                let _ = handle.join();
            }
        }
    }

    pub fn status(&self) -> SaveStatus {
        self.status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| SaveStatus {
                last_save_ok: false,
                last_save_error: Some("save status lock poisoned".to_string()),
                last_saved_ts_ms: 0,
            })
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

    #[test]
    fn quit_sync_flush_and_save_error_surfacing() {
        let base_unique = format!(
            "game1_quit_flush_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(&base_unique);

        // 1. 50 rapid "modify -> enqueue -> immediate flush_sync + shutdown_and_join -> reload" cycles
        for rev in 1..=50u64 {
            let store = SaveStore::new(dir.clone());
            let saver = AsyncSaveHandle::spawn(store.clone());

            let mut stale = SaveSnapshot::default();
            stale.revision = rev.saturating_sub(1);
            saver.enqueue(stale);

            let mut latest = SaveSnapshot::default();
            latest.revision = rev;
            saver
                .flush_sync(&latest)
                .expect("synchronous flush on quit must succeed");
            saver.shutdown_and_join();

            let st = saver.status();
            assert!(st.last_save_ok, "save status should be ok on rev {rev}");
            assert!(st.last_save_error.is_none());
            assert!(st.last_saved_ts_ms > 0);

            let reloaded = store.load_best().expect("reloaded snapshot must exist");
            assert_eq!(
                reloaded.revision, rev,
                "latest revision must not be lost on quit"
            );
        }

        let _ = fs::remove_dir_all(&dir);

        // 2. Unwritable save path must surface readable error instead of swallowing it
        let blocking_file = std::env::temp_dir().join(format!("{base_unique}_blocker"));
        fs::write(&blocking_file, b"not_a_directory").unwrap();
        let bad_dir = blocking_file.join("saves");
        let bad_store = SaveStore::new(bad_dir);
        let bad_saver = AsyncSaveHandle::spawn(bad_store);

        let mut snap = SaveSnapshot::default();
        snap.revision = 777;
        let err = bad_saver
            .flush_sync(&snap)
            .expect_err("saving into unwritable path must fail");
        assert!(!err.is_empty(), "error message must be non-empty");

        let st = bad_saver.status();
        assert!(!st.last_save_ok, "last_save_ok must be false after error");
        assert!(
            st.last_save_error
                .as_deref()
                .map(|m| !m.is_empty())
                .unwrap_or(false),
            "last_save_error must contain readable error text"
        );
        bad_saver.shutdown_and_join();

        let _ = fs::remove_file(&blocking_file);
    }
}
