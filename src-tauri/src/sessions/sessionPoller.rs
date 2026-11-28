use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter};

use super::sessionCollector::collectSessions;

pub const SESSIONS_EVENT: &str = "sessions:updated";
const POLL_INTERVAL: Duration = Duration::from_millis(1500);

/// Polls the sources and emits to the frontend only when something changed.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut lastPayload = String::new();
        loop {
            let sessions = collectSessions();
            let payload = serde_json::to_string(&sessions).unwrap_or_default();
            if payload != lastPayload {
                let _ = app.emit(SESSIONS_EVENT, &sessions);
                lastPayload = payload;
            }
            thread::sleep(POLL_INTERVAL);
        }
    });
}
