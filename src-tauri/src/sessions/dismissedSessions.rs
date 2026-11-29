//! Sessions dismissed from the pill (right-click a ring → Dismiss). A dismissed session stays hidden
//! until it starts a new run: it ends (or had already ended) and then works or waits again. Kept in
//! memory only, so a restart brings them back.
use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};
use tauri::{AppHandle, Emitter};

use super::{
    agentSession::{AgentSession, SessionSource, SessionStatus},
    sessionCollector,
    sessionPoller::SESSIONS_EVENT,
};

/// Per dismissed session: whether it has been done or failed since it was dismissed.
static DISMISSED: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

#[tauri::command]
pub fn dismissSession(app: AppHandle, source: SessionSource, id: String) {
    let key = keyOf(source, &id);
    let sessions = sessionCollector::readAllSessions();
    let ended = sessions
        .iter()
        .find(|s| keyOf(s.source, &s.id) == key)
        .is_none_or(|s| !isActive(s.status));
    withDismissed(|dismissed| {
        dismissed.insert(key, ended);
    });
    // Right away, not on the next poll.
    let _ = app.emit(SESSIONS_EVENT, hideDismissed(sessions));
}

pub fn hideDismissed(sessions: Vec<AgentSession>) -> Vec<AgentSession> {
    withDismissed(|dismissed| {
        sessions
            .into_iter()
            .filter(|s| {
                let key = keyOf(s.source, &s.id);
                let Some(ended) = dismissed.get_mut(&key) else {
                    return true;
                };
                if !isActive(s.status) {
                    *ended = true;
                    return false;
                }
                if *ended {
                    // A new run: it's back.
                    dismissed.remove(&key);
                    return true;
                }
                false
            })
            .collect()
    })
}

fn withDismissed<T>(f: impl FnOnce(&mut HashMap<String, bool>) -> T) -> T {
    let mut guard = DISMISSED.lock().unwrap_or_else(PoisonError::into_inner);
    f(guard.get_or_insert_with(HashMap::new))
}

fn keyOf(source: SessionSource, id: &str) -> String {
    format!("{source:?}:{id}")
}

fn isActive(status: SessionStatus) -> bool {
    matches!(status, SessionStatus::Working | SessionStatus::Waiting)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, status: SessionStatus) -> AgentSession {
        AgentSession {
            id: id.into(),
            source: SessionSource::Cursor,
            title: id.into(),
            provider: None,
            status,
            startedAt: 0,
            endedAt: None,
        }
    }

    fn dismiss(id: &str, ended: bool) {
        withDismissed(|d| {
            d.insert(keyOf(SessionSource::Cursor, id), ended);
        });
    }

    fn shown(id: &str, status: SessionStatus) -> bool {
        !hideDismissed(vec![session(id, status)]).is_empty()
    }

    #[test]
    fn dismissedWhileDoneComesBackOnANewRun() {
        dismiss("done", true);
        assert!(!shown("done", SessionStatus::Done));
        assert!(shown("done", SessionStatus::Working));
        assert!(shown("done", SessionStatus::Done));
    }

    #[test]
    fn dismissedWhileWorkingStaysHiddenUntilItsNextRun() {
        dismiss("working", false);
        assert!(!shown("working", SessionStatus::Working));
        assert!(!shown("working", SessionStatus::Failed));
        assert!(shown("working", SessionStatus::Waiting));
    }

    #[test]
    fn othersAreUntouched() {
        dismiss("other", true);
        assert!(shown("untouched", SessionStatus::Done));
    }
}
