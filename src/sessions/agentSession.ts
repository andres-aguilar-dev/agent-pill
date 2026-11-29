// Mirrors src-tauri/src/sessions/agentSession.rs
export type SessionSource = "claudeCode" | "t3Code" | "cursor";
export type SessionStatus = "working" | "waiting" | "done" | "failed";

export interface AgentSession {
  id: string;
  source: SessionSource;
  title: string;
  provider: string | null;
  status: SessionStatus;
  startedAt: number;
  endedAt: number | null;
}
