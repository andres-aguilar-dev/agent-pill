//! A macOS system sound when a session finishes: it was working or waiting and is now done (Glass)
//! or failed (Basso). One sound per poll even if several finish together; a failure wins.
use std::collections::HashMap;

use tauri::AppHandle;

use super::soundSetting;
use crate::sessions::agentSession::{AgentSession, SessionStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishSound {
    Done,
    Failed,
}

impl FinishSound {
    fn systemName(self) -> &'static str {
        match self {
            FinishSound::Done => "Glass",
            FinishSound::Failed => "Basso",
        }
    }
}

/// Remembers the last status of every session to spot the ones that just finished.
#[derive(Default)]
pub struct FinishWatcher {
    previous: Option<HashMap<String, SessionStatus>>,
}

impl FinishWatcher {
    /// The sound for this poll, if a session just finished. The first poll only records statuses,
    /// so sessions that were already done at launch stay quiet.
    pub fn check(&mut self, sessions: &[AgentSession]) -> Option<FinishSound> {
        let current: HashMap<String, SessionStatus> = sessions
            .iter()
            .map(|s| (format!("{:?}:{}", s.source, s.id), s.status))
            .collect();
        let previous = self.previous.replace(current.clone())?;

        let mut sound = None;
        for (key, status) in &current {
            let wasActive = matches!(
                previous.get(key),
                Some(SessionStatus::Working | SessionStatus::Waiting)
            );
            match status {
                SessionStatus::Failed if wasActive => return Some(FinishSound::Failed),
                SessionStatus::Done if wasActive => sound = Some(FinishSound::Done),
                _ => {}
            }
        }
        sound
    }
}

pub fn play(app: &AppHandle, sound: FinishSound) {
    if soundSetting::isEnabled() {
        playNow(app, sound);
    }
}

/// Plays it even when the setting is off (used to preview it when turning it on).
pub fn playNow(app: &AppHandle, sound: FinishSound) {
    #[cfg(target_os = "macos")]
    {
        let name = sound.systemName();
        let _ = app.run_on_main_thread(move || {
            use objc2_app_kit::NSSound;
            use objc2_foundation::NSString;
            if let Some(nsSound) = NSSound::soundNamed(&NSString::from_str(name)) {
                nsSound.play();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::agentSession::SessionSource;

    fn session(id: &str, status: SessionStatus) -> AgentSession {
        AgentSession {
            id: id.into(),
            source: SessionSource::ClaudeCode,
            title: id.into(),
            provider: None,
            status,
            startedAt: 0,
            endedAt: None,
        }
    }

    #[test]
    fn firstPollIsQuiet() {
        let mut watcher = FinishWatcher::default();
        assert_eq!(watcher.check(&[session("a", SessionStatus::Done)]), None);
    }

    #[test]
    fn workingToDoneChimes() {
        let mut watcher = FinishWatcher::default();
        watcher.check(&[session("a", SessionStatus::Working)]);
        assert_eq!(
            watcher.check(&[session("a", SessionStatus::Done)]),
            Some(FinishSound::Done)
        );
        assert_eq!(watcher.check(&[session("a", SessionStatus::Done)]), None);
    }

    #[test]
    fn failureWinsAndNewSessionsDontChime() {
        let mut watcher = FinishWatcher::default();
        watcher.check(&[
            session("a", SessionStatus::Working),
            session("b", SessionStatus::Waiting),
        ]);
        let sounds = watcher.check(&[
            session("a", SessionStatus::Done),
            session("b", SessionStatus::Failed),
            session("c", SessionStatus::Done),
        ]);
        assert_eq!(sounds, Some(FinishSound::Failed));
    }
}
