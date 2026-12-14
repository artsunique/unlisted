//! Where the app keeps your things (storage.py): one state file, its backup, a lock, and an outbox folder.
//!
//! The default folder is `~/Library/Application Support/Unlisted`, never the Python tool's `~/.fuck_data_brokers`,
//! so the two never write over each other. `UNLISTED_HOME` points it somewhere else.

use crate::{state::State, Oops};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Store {
    home: PathBuf,
}

/// Holds the lock on the state until dropped: one run at a time, from reading the state to saving it.
pub struct Lock {
    _file: File,
}

/// The app's name, as its data folder is called.
pub const APP_FOLDER: &str = "Unlisted";

pub const LOCK_WAIT: Duration = Duration::from_secs(10);

#[cfg(unix)]
fn only_you(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
}
#[cfg(not(unix))]
fn only_you(_: &Path, _: u32) {}

impl Store {
    /// `UNLISTED_HOME` (or the older `FDB_RUST_HOME`), else `~/Library/Application Support/Unlisted`.
    /// A folder left by the first prototype at `~/.fdb_rust` is moved there once.
    pub fn default_home() -> PathBuf {
        if let Some(dir) = std::env::var_os("UNLISTED_HOME").or_else(|| std::env::var_os("FDB_RUST_HOME")) {
            return PathBuf::from(dir);
        }
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let target = home.join("Library").join("Application Support").join(APP_FOLDER);
        let old = home.join(".fdb_rust");
        if !target.exists() && old.join("state.json").exists() {
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::rename(&old, &target);
        }
        target
    }

    pub fn open(home: impl Into<PathBuf>) -> Result<Self, Oops> {
        let home = home.into();
        fs::create_dir_all(&home).map_err(|e| Oops::new(format!("Cannot create {}: {e}", home.display())))?;
        only_you(&home, 0o700);
        Ok(Store { home })
    }

    pub fn home(&self) -> &Path {
        &self.home
    }
    pub fn state_file(&self) -> PathBuf {
        self.home.join("state.json")
    }
    pub fn outbox(&self) -> Result<PathBuf, Oops> {
        let dir = self.home.join("outbox");
        fs::create_dir_all(&dir).map_err(|e| Oops::new(e.to_string()))?;
        only_you(&dir, 0o700);
        Ok(dir)
    }

    /// Wait up to `wait` for another run to finish. The system lets go of the lock when the holder ends, however it ends.
    pub fn lock(&self, wait: Duration) -> Result<Lock, Oops> {
        let file = OpenOptions::new().create(true).append(true).open(self.home.join("state.lock")).map_err(|e| Oops::new(e.to_string()))?;
        let until = Instant::now() + wait;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Lock { _file: file }),
                Err(fs::TryLockError::WouldBlock) if Instant::now() < until => std::thread::sleep(Duration::from_millis(200)),
                Err(fs::TryLockError::WouldBlock) => {
                    return Err(Oops::new("Another run of this app is still working. Nothing was changed. Try again when it has finished."))
                }
                Err(fs::TryLockError::Error(_)) => return Ok(Lock { _file: file }), // a folder without locks: go ahead, as Python does
            }
        }
    }

    /// The state as the last run left it. A file that is there but unreadable is never treated as a fresh start.
    pub fn load(&self) -> Result<State, Oops> {
        let file = self.state_file();
        if !file.exists() {
            return Ok(State::default());
        }
        let text = fs::read_to_string(&file).map_err(|e| Oops::new(e.to_string()))?;
        serde_json::from_str(&text).map_err(|_| {
            let backup = file.with_extension("bak");
            let said = format!("Your record of what was sent cannot be read: {} is damaged. Nothing was changed and nothing was sent.\n", file.display());
            if backup.exists() {
                Oops::new(format!("{said}A copy from one step earlier is next to it: {}. Keep the damaged file under another name, then copy the backup to state.json.", backup.display()))
            } else {
                Oops::new(format!("{said}There is no earlier copy. Move that file somewhere else and run setup again."))
            }
        })
    }

    /// Write to a temporary file closed to others, keep the previous state as .bak, then swap it in.
    pub fn save(&self, state: &State) -> Result<(), Oops> {
        let file = self.state_file();
        let temp = file.with_extension("tmp");
        let text = serde_json::to_string_pretty(state).map_err(|e| Oops::new(e.to_string()))?;
        {
            let mut out = File::create(&temp).map_err(|e| Oops::new(e.to_string()))?;
            only_you(&temp, 0o600);
            out.write_all(text.as_bytes()).and_then(|_| out.sync_all()).map_err(|e| Oops::new(e.to_string()))?;
        }
        if file.exists() {
            let backup = file.with_extension("bak");
            fs::copy(&file, &backup).map_err(|e| Oops::new(e.to_string()))?;
            only_you(&backup, 0o600);
        }
        fs::rename(&temp, &file).map_err(|e| Oops::new(e.to_string()))?;
        Ok(())
    }
}
