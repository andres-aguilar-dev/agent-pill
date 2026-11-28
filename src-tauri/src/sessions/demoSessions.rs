//! Demo mode (`AGENT_PILL_DEMO=1`): fake sessions instead of the real ones, to work on the design
//! and the animations (and take screenshots) without running agents. One session enters, changes
//! state and leaves on a loop.
use std::time::{SystemTime, UNIX_EPOCH};

use super::agentSession::{AgentSession, SessionSource, SessionStatus};

const CYCLE_MS: i64 = 16_000;
const MINUTE_MS: i64 = 60_000;

pub fn isEnabled() -> bool {
    std::env::var("AGENT_PILL_DEMO").is_ok_and(|v| v == "1")
}

pub fn readSessions() -> Vec<AgentSession> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default();

    let mut sessions = vec![
        fake(
            "working-t3",
            SessionSource::T3Code,
            SessionStatus::Working,
            now - 12 * MINUTE_MS - 34_000,
            None,
        ),
        fake(
            "working-cc",
            SessionSource::ClaudeCode,
            SessionStatus::Working,
            now - 8 * MINUTE_MS - 17_000,
            None,
        ),
        fake(
            "waiting-t3",
            SessionSource::T3Code,
            SessionStatus::Waiting,
            now - 5 * MINUTE_MS - 2_000,
            None,
        ),
        fake(
            "done-cc",
            SessionSource::ClaudeCode,
            SessionStatus::Done,
            now - 20 * MINUTE_MS,
            Some(now - 20 * MINUTE_MS + 3 * MINUTE_MS + 28_000),
        ),
    ];

    // Loop: enters at 2 s, works, fails at 8 s, leaves at 13 s.
    let phase = now % CYCLE_MS;
    let startedAt = now - phase + 2_000;
    if (2_000..8_000).contains(&phase) {
        sessions.push(fake(
            "loop",
            SessionSource::ClaudeCode,
            SessionStatus::Working,
            startedAt,
            None,
        ));
    } else if (8_000..13_000).contains(&phase) {
        let endedAt = Some(startedAt + 6_000);
        sessions.push(fake(
            "loop",
            SessionSource::ClaudeCode,
            SessionStatus::Failed,
            startedAt,
            endedAt,
        ));
    }
    sessions
}

fn fake(
    id: &str,
    source: SessionSource,
    status: SessionStatus,
    startedAt: i64,
    endedAt: Option<i64>,
) -> AgentSession {
    AgentSession {
        id: format!("demo-{id}"),
        source,
        title: format!("Demo {id}"),
        provider: None,
        status,
        startedAt,
        endedAt,
    }
}
