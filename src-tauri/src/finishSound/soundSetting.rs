//! Whether a sound plays when a session finishes. On by default; turning it off leaves a marker file
//! in the app's config folder, so the choice survives restarts.
use std::{
    fs,
    sync::atomic::{AtomicBool, Ordering},
};

use tauri::{AppHandle, Manager};

const OFF_MARKER: &str = "soundWhenDone.off";

static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn load(app: &AppHandle) {
    let off = app
        .path()
        .app_config_dir()
        .is_ok_and(|dir| dir.join(OFF_MARKER).exists());
    ENABLED.store(!off, Ordering::Relaxed);
}

pub fn isEnabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn setEnabled(app: &AppHandle, enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
    let Ok(dir) = app.path().app_config_dir() else {
        return;
    };
    let marker = dir.join(OFF_MARKER);
    let _ = if enabled {
        fs::remove_file(marker)
    } else {
        fs::create_dir_all(&dir).and_then(|_| fs::write(marker, ""))
    };
}
