//! One pill at a time. Login can start the app twice (the LaunchAgent plus macOS reopening the apps
//! of the last session), and `open` can run a second copy of a build outside /Applications.
//! An exclusive lock on a file in the app's data folder is held for the life of the process;
//! the system drops it when the process ends, even after a crash.
use std::{fs::File, os::fd::AsRawFd, sync::OnceLock};

const APP_FOLDER: &str = "dev.andres.agentpill";
/// Dev builds use their own lock, so `pnpm tauri dev` runs next to the installed app.
const LOCK_FILE: &str = if cfg!(debug_assertions) {
    "instance-dev.lock"
} else {
    "instance.lock"
};

static LOCK: OnceLock<File> = OnceLock::new();

/// False when another instance already holds the lock.
pub fn acquire() -> bool {
    let Some(folder) = dirs::data_dir().map(|d| d.join(APP_FOLDER)) else {
        return true;
    };
    let _ = std::fs::create_dir_all(&folder);
    let Ok(file) = File::create(folder.join(LOCK_FILE)) else {
        return true;
    };
    // SAFETY: flock on a file descriptor we own; LOCK_NB makes it fail instead of waiting.
    let locked = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
    if locked {
        let _ = LOCK.set(file);
    }
    locked
}
