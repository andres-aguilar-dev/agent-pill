use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SessionSource {
    ClaudeCode,
    T3Code,
    Cursor,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SessionStatus {
    Working,
    Waiting,
    Done,
    Failed,
}

/// Common model every source maps its sessions to.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSession {
    pub id: String,
    pub source: SessionSource,
    pub title: String,
    pub provider: Option<String>,
    pub status: SessionStatus,
    /// Epoch ms.
    pub startedAt: i64,
    /// Epoch ms; None while it is still running.
    pub endedAt: Option<i64>,
}
