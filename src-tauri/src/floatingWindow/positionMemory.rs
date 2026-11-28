//! Remembers where the pill was left. Only the position: the size always follows the content.
//! The plugin restores it when the window opens (skipping positions on a monitor that is no longer
//! connected) and saves it on quit. Since the app usually ends by logout or shutdown rather than a
//! clean quit, the position is also saved shortly after every move.
use std::{sync::mpsc, thread, time::Duration};

use tauri::{plugin::TauriPlugin, AppHandle, Manager, WindowEvent, Wry};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

use super::floatingPanel::PILL_LABEL;

/// Quiet time after the last move event before saving (a drag emits dozens per second).
const SAVE_DELAY: Duration = Duration::from_millis(500);

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_window_state::Builder::default()
        .with_state_flags(StateFlags::POSITION)
        .build()
}

pub fn saveOnMove(app: &AppHandle) {
    let Some(window) = app.get_webview_window(PILL_LABEL) else {
        return;
    };
    let (moved, movedEvents) = mpsc::channel::<()>();
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Moved(_)) {
            let _ = moved.send(());
        }
    });

    let app = app.clone();
    thread::spawn(move || {
        while movedEvents.recv().is_ok() {
            while movedEvents.recv_timeout(SAVE_DELAY).is_ok() {}
            let _ = app.save_window_state(StateFlags::POSITION);
        }
    });
}
