use std::cmp::Reverse;

use super::{agentSession::AgentSession, demoSessions};
use crate::{claudeCode, cursor, t3Code};

/// Joins every source, newest first. Claude sessions started by T3 are skipped by the Claude
/// reader because they already show up as T3 threads.
pub fn collectSessions() -> Vec<AgentSession> {
    if demoSessions::isEnabled() {
        return demoSessions::readSessions();
    }
    let mut sessions = t3Code::t3ThreadReader::readThreads();
    sessions.extend(claudeCode::claudeSessionReader::readSessions());
    sessions.extend(cursor::cursorChatReader::readChats());
    sessions.sort_by_key(|s| Reverse(s.startedAt));
    sessions
}
