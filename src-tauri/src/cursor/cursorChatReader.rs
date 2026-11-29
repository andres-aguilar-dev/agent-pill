//! Reads Cursor's agent chats from its `state.vscdb` (`~/Library/Application Support/Cursor/User/
//! globalStorage`), read-only. Internal schema with no contract: if it changes, we return nothing.
//!
//! What a run leaves on disk (Cursor 3.3, watched live):
//! - while it works, its row in `composerHeaders` carries `unfinishedRunAt`, and loses it when the
//!   run ends (the `status` stored meanwhile is `aborted`, so it can't tell a running chat apart);
//! - once it ends, `composerData:<id>` holds `completed`, or `aborted` when stopped (`error` too);
//! - `lastUpdatedAt` is when the message was sent, or when it was stopped; the conversation
//!   checkpoint (`checkpointAt`) is written as the run starts and again as it completes. So the run
//!   spans from the earlier of the two to the later one.
//! - `hasBlockingPendingActions` means the agent waits for an approval.
//!
//! Only one field of `composerData` is read, inside SQLite: the rest holds the conversation and
//! encryption keys, which never leave the database.
use chrono::{Duration, Utc};
use rusqlite::{Connection, OpenFlags};
use std::path::PathBuf;

use crate::sessions::agentSession::{AgentSession, SessionSource, SessionStatus};

/// How long a chat keeps showing after it ends.
const RECENT_WINDOW_MINUTES: i64 = 30;
const MAX_CHATS: i64 = 12;
const CURSOR_EXECUTABLE: &str = "/Cursor.app/Contents/MacOS/Cursor";

/// Chats with something sent, not archived, not drafts and not subagents (they belong to a chat),
/// that are running, waiting or ended in the last 30 min.
const QUERY: &str = "
WITH chats AS (
  SELECT h.composerId AS id, h.recency,
    COALESCE(json_extract(h.value, '$.name'), json_extract(h.value, '$.subtitle')) AS title,
    json_extract(h.value, '$.unfinishedRunAt') AS unfinishedRunAt,
    COALESCE(json_extract(h.value, '$.hasBlockingPendingActions'), 0) AS blocked,
    COALESCE(h.lastUpdatedAt, json_extract(h.value, '$.lastUpdatedAt')) AS updatedAt,
    COALESCE(h.checkpointAt, json_extract(h.value, '$.conversationCheckpointLastUpdatedAt'))
      AS checkpointAt
  FROM composerHeaders h
  WHERE COALESCE(h.isArchived, 0) = 0 AND COALESCE(h.isSubagent, 0) = 0
    AND COALESCE(json_extract(h.value, '$.isDraft'), 0) = 0
)
SELECT id, title, unfinishedRunAt, blocked, updatedAt, checkpointAt,
  (SELECT json_extract(CAST(d.value AS TEXT), '$.status') FROM cursorDiskKV d
   WHERE d.key = 'composerData:' || id) AS status
FROM chats
WHERE updatedAt IS NOT NULL
  AND (unfinishedRunAt IS NOT NULL OR blocked OR MAX(updatedAt, COALESCE(checkpointAt, 0)) >= ?1)
ORDER BY recency DESC
LIMIT ?2";

struct ChatRow {
    id: String,
    title: Option<String>,
    unfinishedRunAt: Option<i64>,
    blocked: bool,
    updatedAt: i64,
    checkpointAt: Option<i64>,
    status: Option<String>,
}

pub fn readChats() -> Vec<AgentSession> {
    queryChats().unwrap_or_default()
}

fn databasePath() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("Cursor/User/globalStorage/state.vscdb"))
}

fn queryChats() -> rusqlite::Result<Vec<AgentSession>> {
    let Some(dbPath) = databasePath().filter(|p| p.exists()) else {
        return Ok(vec![]);
    };
    // Read-only, never `immutable`: the database is in WAL mode and Cursor keeps writing to it.
    let conn = Connection::open_with_flags(
        dbPath,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let cutoff = (Utc::now() - Duration::minutes(RECENT_WINDOW_MINUTES)).timestamp_millis();
    let rows = readRows(&conn, cutoff)?;
    let cursorRunning = rows
        .iter()
        .any(|r| r.unfinishedRunAt.is_some() || r.blocked)
        && isCursorRunning();
    Ok(toSessions(rows, cursorRunning, cutoff))
}

/// A run cut short by Cursor quitting or crashing keeps its flag: it shows as failed instead of
/// spinning forever, and leaves like any other chat that ended more than 30 min ago.
fn toSessions(rows: Vec<ChatRow>, cursorRunning: bool, cutoff: i64) -> Vec<AgentSession> {
    rows.into_iter()
        .map(|row| toAgentSession(row, cursorRunning))
        .filter(|s| s.endedAt.is_none_or(|endedAt| endedAt >= cutoff))
        .collect()
}

fn readRows(conn: &Connection, cutoff: i64) -> rusqlite::Result<Vec<ChatRow>> {
    let mut stmt = conn.prepare(QUERY)?;
    let rows = stmt.query_map((cutoff, MAX_CHATS), |row| {
        Ok(ChatRow {
            id: row.get(0)?,
            title: row.get(1)?,
            unfinishedRunAt: row.get(2)?,
            blocked: row.get(3)?,
            updatedAt: row.get(4)?,
            checkpointAt: row.get(5)?,
            status: row.get(6)?,
        })
    })?;
    rows.collect()
}

fn toAgentSession(row: ChatRow, cursorRunning: bool) -> AgentSession {
    let active = row.unfinishedRunAt.is_some() || row.blocked;
    let status = match () {
        _ if active && !cursorRunning => SessionStatus::Failed,
        _ if row.blocked => SessionStatus::Waiting,
        _ if row.unfinishedRunAt.is_some() => SessionStatus::Working,
        _ => match row.status.as_deref() {
            Some("aborted" | "error") => SessionStatus::Failed,
            _ => SessionStatus::Done,
        },
    };
    let (startedAt, endedAt) = if active && cursorRunning {
        (row.unfinishedRunAt.unwrap_or(row.updatedAt), None)
    } else {
        let checkpointAt = row.checkpointAt.unwrap_or(row.updatedAt);
        (
            row.updatedAt.min(checkpointAt),
            Some(row.updatedAt.max(checkpointAt)),
        )
    };
    AgentSession {
        id: row.id,
        source: SessionSource::Cursor,
        title: row.title.unwrap_or_else(|| "Cursor chat".into()),
        provider: None,
        status,
        startedAt,
        endedAt,
    }
}

/// Whether Cursor's main process is alive (not its helpers), from the list of running processes.
fn isCursorRunning() -> bool {
    // SAFETY: a null buffer only asks for the number of processes.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if count <= 0 {
        return false;
    }
    // Room for processes started in between.
    let mut pids = vec![0i32; count as usize + 64];
    let bytes = (pids.len() * std::mem::size_of::<i32>()) as i32;
    // SAFETY: the buffer holds `bytes` bytes.
    let found = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
    pids.truncate(found.max(0) as usize);
    pids.into_iter()
        .any(|pid| executablePath(pid).is_some_and(|p| p.ends_with(CURSOR_EXECUTABLE)))
}

fn executablePath(pid: i32) -> Option<String> {
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is as large as the size we pass.
    let length =
        unsafe { libc::proc_pidpath(pid, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    (length > 0).then(|| String::from_utf8_lossy(&buffer[..length as usize]).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_795_915_600_000;

    /// The tables and columns the query uses, with the shapes seen on disk for each case.
    fn fakeDatabase() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        let recent = NOW - 60_000;
        let old = NOW - 3 * 60 * 60_000;
        conn.execute_batch(&format!(
            r#"CREATE TABLE composerHeaders (composerId TEXT PRIMARY KEY, workspaceId TEXT,
                 createdAt INTEGER, lastUpdatedAt INTEGER, isArchived INTEGER, isSubagent INTEGER,
                 recency INTEGER, checkpointAt INTEGER, subagentTypeName TEXT, value TEXT);
               CREATE TABLE cursorDiskKV (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB);
               INSERT INTO composerHeaders VALUES
                 ('working', 'w', 1, {recent}, 0, 0, {recent}, NULL, NULL,
                  '{{"name":"Working","unfinishedRunAt":{recent}}}'),
                 ('approval', 'w', 1, {recent}, 0, 0, {recent}, NULL, NULL,
                  '{{"subtitle":"ejecuta ls","hasBlockingPendingActions":true}}'),
                 ('done', 'w', 1, {recent}, 0, 0, {recent}, {}, NULL, '{{"name":"Done"}}'),
                 ('stopped', 'w', 1, {}, 0, 0, {recent}, {recent}, NULL, '{{"name":"Stopped"}}'),
                 ('old', 'w', 1, {old}, 0, 0, {old}, {old}, NULL, '{{"name":"Old"}}'),
                 ('empty', 'w', 1, NULL, 0, 0, {recent}, NULL, NULL, '{{}}'),
                 ('archived', 'w', 1, {recent}, 1, 0, {recent}, NULL, NULL, '{{}}'),
                 ('subagent', 'w', 1, {recent}, 0, 1, {recent}, NULL, NULL,
                  '{{"unfinishedRunAt":{recent}}}'),
                 ('cutShort', 'w', 1, {old}, 0, 0, {old}, {old}, NULL,
                  '{{"name":"Cut short","unfinishedRunAt":{old}}}');
               INSERT INTO cursorDiskKV VALUES
                 ('composerData:working', '{{"status":"aborted"}}'),
                 ('composerData:done', '{{"status":"completed","blobEncryptionKey":"x"}}'),
                 ('composerData:stopped', '{{"status":"aborted"}}'),
                 ('composerData:old', '{{"status":"completed"}}');"#,
            recent + 3_000,
            recent + 5_000,
        ))
        .unwrap();
        conn
    }

    fn sessions(cursorRunning: bool) -> Vec<AgentSession> {
        let cutoff = NOW - RECENT_WINDOW_MINUTES * 60_000;
        toSessions(
            readRows(&fakeDatabase(), cutoff).unwrap(),
            cursorRunning,
            cutoff,
        )
    }

    fn find(sessions: &[AgentSession], id: &str) -> Option<(SessionStatus, i64, Option<i64>)> {
        sessions
            .iter()
            .find(|s| s.id == id)
            .map(|s| (s.status, s.startedAt, s.endedAt))
    }

    #[test]
    fn showsOnlyRecentChatsThatWereUsed() {
        let mut ids: Vec<String> = sessions(true).into_iter().map(|s| s.id).collect();
        ids.sort();
        assert_eq!(ids, ["approval", "cutShort", "done", "stopped", "working"]);
    }

    #[test]
    fn mapsEachRunState() {
        let recent = NOW - 60_000;
        let all = sessions(true);
        assert_eq!(
            find(&all, "working"),
            Some((SessionStatus::Working, recent, None))
        );
        assert_eq!(
            find(&all, "approval"),
            Some((SessionStatus::Waiting, recent, None))
        );
        // Sent, then the checkpoint as it completed.
        assert_eq!(
            find(&all, "done"),
            Some((SessionStatus::Done, recent, Some(recent + 3_000)))
        );
        // Checkpoint as it started, then stopped (`lastUpdatedAt`).
        assert_eq!(
            find(&all, "stopped"),
            Some((SessionStatus::Failed, recent, Some(recent + 5_000)))
        );
    }

    #[test]
    fn titleFallsBackToTheLastMessage() {
        let all = sessions(true);
        let approval = all.iter().find(|s| s.id == "approval").unwrap();
        assert_eq!(approval.title, "ejecuta ls");
    }

    #[test]
    fn unfinishedRunsFailWhenCursorIsClosed() {
        let all = sessions(false);
        assert_eq!(
            find(&all, "working").map(|s| s.0),
            Some(SessionStatus::Failed)
        );
        assert_eq!(find(&all, "done").map(|s| s.0), Some(SessionStatus::Done));
        // Cut short hours ago: gone, like any chat that ended long ago.
        assert_eq!(find(&all, "cutShort"), None);
    }

    #[test]
    fn queryMatchesTheLocalSchema() {
        // Runs against the real database when it exists (skipped on CI).
        let Some(dbPath) = databasePath().filter(|p| p.exists()) else {
            return;
        };
        let conn = Connection::open_with_flags(dbPath, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        readRows(&conn, 0).expect("the Cursor schema changed");
    }
}
