//! Opens the app at login with a LaunchAgent (`~/Library/LaunchAgents`), which needs no extra
//! permission (the AppleScript login item would ask for Automation access to System Events).
use std::{env, fs, path::Path};

use tauri::{plugin::TauriPlugin, AppHandle, Manager, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

const CONFIGURED_MARKER: &str = "launchAtLogin.configured";

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_autostart::Builder::new()
        .macos_launcher(MacosLauncher::LaunchAgent)
        .build()
}

/// Turns it on the first time the installed app runs. After that it's the user's choice.
/// Builds outside /Applications (dev, `target/`) never register, or login would launch a stale copy.
pub fn enableOnFirstLaunch(app: &AppHandle) {
    if !isAvailable() {
        return;
    }
    let Ok(configDir) = app.path().app_config_dir() else {
        return;
    };
    let marker = configDir.join(CONFIGURED_MARKER);
    if marker.exists() {
        return;
    }
    if app.autolaunch().enable().is_ok() {
        let _ = fs::create_dir_all(&configDir);
        let _ = fs::write(marker, "");
    }
}

pub fn isEnabled(app: &AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn setEnabled(app: &AppHandle, enabled: bool) {
    let manager = app.autolaunch();
    let _ = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
}

/// Only the installed app can register itself.
pub fn isAvailable() -> bool {
    !cfg!(debug_assertions)
        && env::current_exe().is_ok_and(|exe| exe.starts_with(Path::new("/Applications")))
}
