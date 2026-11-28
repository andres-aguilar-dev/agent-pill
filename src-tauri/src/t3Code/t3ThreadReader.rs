//! Reads T3 Code threads from `~/.t3/userdata/statev2.sqlite`, read-only.
//! Internal schema (beta): if it changes, we return nothing instead of failing.
use chrono::{DateTime, Duration, Utc};
use rusqlite::{Connection, OpenFlags};

use crate::sessions::agentSession::{AgentSession, SessionSource, SessionStatus};

/// How long a thread keeps showing after it ends.
const RECENT_WINDOW_MINUTES: i64 = 30;
const MAX_THREADS: i64 = 12;

const QUERY: &str = "
SELECT t.thread_id, t.title, r.provider, r.status, r.requested_at, r.completed_at,
  EXISTS(SELECT 1 FROM orchestration_v2_projection_runtime_requests q
         WHERE q.thread_id = t.thread_id AND q.resolved_at IS NULL) AS waiting
FROM orchestration_v2_projection_threads t
JOIN orchestration_v2_projection_runs r ON r.thread_id = t.thread_id
  AND r.ordinal = (SELECT MAX(r2.ordinal) FROM orchestration_v2_projection_runs r2
                   WHERE r2.thread_id = t.thread_id)
WHERE t.archived_at IS NULL AND t.deleted_at IS NULL
  AND (r.status = 'running' OR r.completed_at >= ?1
       OR EXISTS(SELECT 1 FROM orchestration_v2_projection_runtime_requests q
                 WHERE q.thread_id = t.thread_id AND q.resolved_at IS NULL))
ORDER BY r.requested_at DESC
LIMIT ?2";

pub fn readThreads() -> Vec<AgentSession> {
    queryThreads().unwrap_or_default()
}

fn queryThreads() -> rusqlite::Result<Vec<AgentSession>> {
    let Some(dbPath) = dirs::home_dir().map(|h| h.join(".t3/userdata/statev2.sqlite")) else {
        return Ok(vec![]);
    };
    // Read-only, never `immutable`: the database is in WAL mode and T3 keeps writing to it.
    let conn = Connection::open_with_flags(
        dbPath,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let cutoff = (Utc::now() - Duration::minutes(RECENT_WINDOW_MINUTES))
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    let mut stmt = conn.prepare(QUERY)?;
    let rows = stmt.query_map((cutoff, MAX_THREADS), |row| {
        let runStatus: String = row.get(3)?;
        let waiting: bool = row.get(6)?;
        Ok(AgentSession {
            id: row.get(0)?,
            source: SessionSource::T3Code,
            title: row
                .get::<_, Option<String>>(1)?
                .unwrap_or_else(|| "T3 thread".into()),
            provider: row.get(2)?,
            status: toStatus(&runStatus, waiting),
            startedAt: parseIso(row.get(4)?).unwrap_or_default(),
            endedAt: parseIso(row.get(5)?),
        })
    })?;
    rows.collect()
}

fn toStatus(runStatus: &str, waiting: bool) -> SessionStatus {
    if waiting {
        return SessionStatus::Waiting;
    }
    match runStatus {
        "running" => SessionStatus::Working,
        "failed" | "interrupted" | "cancelled" => SessionStatus::Failed,
        _ => SessionStatus::Done,
    }
}

fn parseIso(value: Option<String>) -> Option<i64> {
    value
        .and_then(|v| DateTime::parse_from_rfc3339(&v).ok())
        .map(|d| d.timestamp_millis())
}
