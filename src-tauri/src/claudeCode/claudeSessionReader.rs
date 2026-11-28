//! Reads `~/.claude/sessions/<pid>.json` (one file per running Claude Code process).
//! Internal format with no contract: every field is optional.
use serde::Deserialize;
use std::{fs, path::Path};

use crate::sessions::agentSession::{AgentSession, SessionSource, SessionStatus};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeSessionFile {
    pid: Option<i32>,
    session_id: Option<String>,
    cwd: Option<String>,
    name: Option<String>,
    entrypoint: Option<String>,
    status: Option<String>,
    started_at: Option<i64>,
    status_updated_at: Option<i64>,
}

pub fn readSessions() -> Vec<AgentSession> {
    let Some(dir) = dirs::home_dir().map(|h| h.join(".claude/sessions")) else {
        return vec![];
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|p| fs::read_to_string(p).ok())
        .filter_map(|raw| serde_json::from_str::<ClaudeSessionFile>(&raw).ok())
        .filter(|s| s.entrypoint.as_deref() != Some("t3-code"))
        .filter(|s| s.pid.is_some_and(isProcessAlive))
        .filter_map(toAgentSession)
        .collect()
}

fn toAgentSession(file: ClaudeSessionFile) -> Option<AgentSession> {
    let status = match file.status.as_deref() {
        Some("busy") => SessionStatus::Working,
        Some("waiting") => SessionStatus::Waiting,
        _ => SessionStatus::Done,
    };
    let title = file
        .name
        .or_else(|| file.cwd.as_deref().and_then(folderName))
        .unwrap_or_else(|| "Claude Code".into());
    Some(AgentSession {
        id: file.session_id?,
        source: SessionSource::ClaudeCode,
        title,
        provider: Some("claude".into()),
        endedAt: (status == SessionStatus::Done)
            .then_some(file.status_updated_at)
            .flatten(),
        status,
        startedAt: file.started_at.unwrap_or_default(),
    })
}

fn folderName(cwd: &str) -> Option<String> {
    Path::new(cwd)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
}

fn isProcessAlive(pid: i32) -> bool {
    // kill(pid, 0) sends no signal; it only checks the process exists.
    unsafe { libc::kill(pid, 0) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapsRealSessionFileShape() {
        let raw = r#"{"pid":1,"sessionId":"abc","cwd":"/tmp/myRepo","startedAt":10,
            "entrypoint":"cli","status":"busy","statusUpdatedAt":20,"kind":"x"}"#;
        let file: ClaudeSessionFile = serde_json::from_str(raw).unwrap();
        let session = toAgentSession(file).unwrap();
        assert_eq!(session.id, "abc");
        assert_eq!(session.title, "myRepo");
        assert_eq!(session.status, SessionStatus::Working);
        assert_eq!(session.startedAt, 10);
        assert_eq!(session.endedAt, None);
    }

    #[test]
    fn idleSessionIsDoneWithEndTime() {
        let raw = r#"{"sessionId":"abc","status":"idle","startedAt":10,"statusUpdatedAt":20}"#;
        let session = toAgentSession(serde_json::from_str(raw).unwrap()).unwrap();
        assert_eq!(session.status, SessionStatus::Done);
        assert_eq!(session.endedAt, Some(20));
    }
}
