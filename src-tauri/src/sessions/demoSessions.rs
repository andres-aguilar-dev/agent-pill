//! Demo mode (`AGENT_PILL_DEMO=1`): fake sessions instead of the real ones, to work on the design
//! and the animations (and take screenshots) without running agents. One session enters, changes
//! state and leaves on a loop.
use std::{
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

use super::agentSession::{AgentSession, SessionSource, SessionStatus};

const CYCLE_MS: i64 = 16_000;
const MINUTE_MS: i64 = 60_000;

pub fn isEnabled() -> bool {
    std::env::var("AGENT_PILL_DEMO").is_ok_and(|v| v == "1")
}

pub fn readSessions() -> Vec<AgentSession> {
    let now = nowMs();
    // Fixed start times (relative to launch), so the list only changes when the loop does.
    static LAUNCH: OnceLock<i64> = OnceLock::new();
    let launch = *LAUNCH.get_or_init(nowMs);

    let mut sessions = vec![
        fake(
            "working-t3",
            SessionSource::T3Code,
            SessionStatus::Working,
            launch - 12 * MINUTE_MS - 34_000,
            None,
        ),
        fake(
            "working-cc",
            SessionSource::ClaudeCode,
            SessionStatus::Working,
            launch - 8 * MINUTE_MS - 17_000,
            None,
        ),
        fake(
            "waiting-t3",
            SessionSource::T3Code,
            SessionStatus::Waiting,
            launch - 5 * MINUTE_MS - 2_000,
            None,
        ),
        fake(
            "working-cursor",
            SessionSource::Cursor,
            SessionStatus::Working,
            launch - 2 * MINUTE_MS - 41_000,
            None,
        ),
        fake(
            "done-cc",
            SessionSource::ClaudeCode,
            SessionStatus::Done,
            launch - 20 * MINUTE_MS,
            Some(launch - 20 * MINUTE_MS + 3 * MINUTE_MS + 28_000),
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

fn nowMs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default()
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
