//! Reads T3 Code threads from `~/.t3/userdata/statev2.sqlite`, read-only.
//! Internal schema (beta): if it changes, we return nothing instead of failing.
use chrono::{DateTime, Duration, Utc};
use rusqlite::{Connection, OpenFlags};

use crate::sessions::agentSession::{AgentSession, SessionSource, SessionStatus};

/// How long a thread keeps showing after it ends.
const RECENT_WINDOW_MINUTES: i64 = 30;
const MAX_THREADS: i64 = 12;

/// Latest run per thread, plus two flags: an unanswered question (`waiting`) and work still going on
/// in the background after the run itself completed (`background`; T3 lists the thread under Working,
/// labelled "Waiting"). Background work is either a subagent of the latest run (a stale one from an
/// old run can't keep a thread spinning forever) or a pending background task that holds completion
/// the way T3 counts it: an awaited one (`awaited: true`), a subagent or a `background_task`. Plain
/// background commands and monitors don't hold it.
///
/// Threads marked as settled in T3 (`settledOverride: "settled"`, or `settledAt` without an override)
/// leave the pill once they're done; one that is still working or waiting keeps showing.
const QUERY: &str = "
WITH latest AS (
  SELECT t.thread_id, t.title, r.provider, r.status, r.requested_at, r.completed_at,
    EXISTS(SELECT 1 FROM orchestration_v2_projection_runtime_requests q
           WHERE q.thread_id = t.thread_id AND q.resolved_at IS NULL) AS waiting,
    EXISTS(SELECT 1 FROM orchestration_v2_projection_subagents s
           WHERE s.run_id = r.run_id AND s.status = 'running' AND s.completed_at IS NULL)
    OR EXISTS(SELECT 1 FROM orchestration_v2_projection_provider_threads p,
                json_each(p.payload_json, '$.pendingBackgroundTasks') task
              WHERE p.thread_id = t.thread_id
                AND (json_extract(task.value, '$.awaited') = 1
                     OR json_extract(task.value, '$.kind') IN ('subagent', 'background_task'))) AS background,
    COALESCE(json_extract(t.payload_json, '$.settledOverride') = 'settled',
             json_extract(t.payload_json, '$.settledAt') IS NOT NULL, 0) AS settled
  FROM orchestration_v2_projection_threads t
  JOIN orchestration_v2_projection_runs r ON r.thread_id = t.thread_id
    AND r.ordinal = (SELECT MAX(r2.ordinal) FROM orchestration_v2_projection_runs r2
                     WHERE r2.thread_id = t.thread_id)
  WHERE t.archived_at IS NULL AND t.deleted_at IS NULL
)
SELECT * FROM latest
WHERE status = 'running' OR waiting OR background OR (completed_at >= ?1 AND NOT settled)
ORDER BY requested_at DESC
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
    readFrom(&conn)
}

fn readFrom(conn: &Connection) -> rusqlite::Result<Vec<AgentSession>> {
    let cutoff = (Utc::now() - Duration::minutes(RECENT_WINDOW_MINUTES))
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    let mut stmt = conn.prepare(QUERY)?;
    let rows = stmt.query_map((cutoff, MAX_THREADS), |row| {
        let runStatus: String = row.get(3)?;
        let waiting: bool = row.get(6)?;
        let background: bool = row.get(7)?;
        let status = toStatus(&runStatus, waiting, background);
        Ok(AgentSession {
            id: row.get(0)?,
            source: SessionSource::T3Code,
            title: row
                .get::<_, Option<String>>(1)?
                .unwrap_or_else(|| "T3 thread".into()),
            provider: row.get(2)?,
            status,
            startedAt: parseIso(row.get(4)?).unwrap_or_default(),
            // Still running while its subagents work, so the timer keeps going.
            endedAt: parseIso(row.get(5)?).filter(|_| status != SessionStatus::Working),
        })
    })?;
    rows.collect()
}

fn toStatus(runStatus: &str, waiting: bool, background: bool) -> SessionStatus {
    if waiting {
        return SessionStatus::Waiting;
    }
    if background {
        return SessionStatus::Working;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completedRunWithBackgroundSubagentIsStillWorking() {
        assert_eq!(toStatus("completed", false, true), SessionStatus::Working);
    }

    #[test]
    fn unansweredQuestionWinsOverEverything() {
        assert_eq!(toStatus("running", true, true), SessionStatus::Waiting);
    }

    #[test]
    fn runStatusesMapToDoneOrFailed() {
        assert_eq!(toStatus("completed", false, false), SessionStatus::Done);
        assert_eq!(toStatus("interrupted", false, false), SessionStatus::Failed);
    }

    #[test]
    fn queryMatchesTheLocalSchema() {
        // Runs against the real database when it exists (skipped on CI).
        let Some(dbPath) = dirs::home_dir().map(|h| h.join(".t3/userdata/statev2.sqlite")) else {
            return;
        };
        if !dbPath.exists() {
            return;
        }
        let conn = Connection::open_with_flags(dbPath, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        conn.prepare(QUERY).expect("the T3 schema changed");
    }

    /// The tables and columns the query uses, with a recently completed thread per settled state.
    fn fakeDatabase() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        let now = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
        conn.execute_batch(&format!(
            "CREATE TABLE orchestration_v2_projection_threads
               (thread_id, title, archived_at, deleted_at, payload_json);
             CREATE TABLE orchestration_v2_projection_runs
               (run_id, thread_id, ordinal, provider, status, requested_at, completed_at);
             CREATE TABLE orchestration_v2_projection_runtime_requests (thread_id, resolved_at);
             CREATE TABLE orchestration_v2_projection_subagents (run_id, status, completed_at);
             CREATE TABLE orchestration_v2_projection_provider_threads (thread_id, payload_json);
             INSERT INTO orchestration_v2_projection_provider_threads VALUES
               ('awaitedCommand', '{{\"pendingBackgroundTasks\":[{{\"kind\":\"command\",\"awaited\":true}}]}}'),
               ('plainCommand', '{{\"pendingBackgroundTasks\":[{{\"kind\":\"command\"}}]}}'),
               ('open', '{{}}');
             INSERT INTO orchestration_v2_projection_threads VALUES
               ('open', 'Open', NULL, NULL, '{{\"settledOverride\":null,\"settledAt\":null}}'),
               ('settled', 'Settled', NULL, NULL,
                '{{\"settledOverride\":\"settled\",\"settledAt\":\"{now}\"}}'),
               ('settledRunning', 'Settled but running', NULL, NULL,
                '{{\"settledOverride\":\"settled\",\"settledAt\":\"{now}\"}}'),
               ('awaitedCommand', 'Awaited command', NULL, NULL, '{{}}'),
               ('plainCommand', 'Plain command', NULL, NULL, '{{}}');
             INSERT INTO orchestration_v2_projection_runs VALUES
               ('r1', 'open', 1, 'claudeAgent', 'completed', '{now}', '{now}'),
               ('r2', 'settled', 1, 'claudeAgent', 'completed', '{now}', '{now}'),
               ('r3', 'settledRunning', 1, 'claudeAgent', 'running', '{now}', NULL),
               ('r4', 'awaitedCommand', 1, 'claudeAgent', 'completed', '{now}', '{now}'),
               ('r5', 'plainCommand', 1, 'claudeAgent', 'completed', '{now}', '{now}');"
        ))
        .unwrap();
        conn
    }

    #[test]
    fn settledThreadsLeaveOnceDone() {
        let mut ids: Vec<String> = readFrom(&fakeDatabase())
            .unwrap()
            .into_iter()
            .map(|s| s.id)
            .collect();
        ids.sort();
        assert_eq!(
            ids,
            ["awaitedCommand", "open", "plainCommand", "settledRunning"]
        );
    }

    #[test]
    fn awaitedBackgroundTaskKeepsTheThreadWorking() {
        let status = |id: &str| {
            readFrom(&fakeDatabase())
                .unwrap()
                .into_iter()
                .find(|s| s.id == id)
                .map(|s| (s.status, s.endedAt.is_some()))
        };
        assert_eq!(
            status("awaitedCommand"),
            Some((SessionStatus::Working, false))
        );
        assert_eq!(status("plainCommand"), Some((SessionStatus::Done, true)));
    }
}
