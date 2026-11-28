use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter};

use super::sessionCollector::collectSessions;
use crate::finishSound::finishChime::{self, FinishWatcher};

pub const SESSIONS_EVENT: &str = "sessions:updated";
const POLL_INTERVAL: Duration = Duration::from_millis(1500);

/// Polls the sources, emits to the frontend only when something changed, and chimes when a session
/// finishes.
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut lastPayload = String::new();
        let mut finishWatcher = FinishWatcher::default();
        loop {
            let sessions = collectSessions();
            if let Some(sound) = finishWatcher.check(&sessions) {
                finishChime::play(&app, sound);
            }
            let payload = serde_json::to_string(&sessions).unwrap_or_default();
            if payload != lastPayload {
                let _ = app.emit(SESSIONS_EVENT, &sessions);
                lastPayload = payload;
            }
            thread::sleep(POLL_INTERVAL);
        }
    });
}
