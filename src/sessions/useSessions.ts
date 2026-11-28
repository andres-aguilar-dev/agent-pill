import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import type { AgentSession } from "./agentSession";

const SESSIONS_EVENT = "sessions:updated";

/** Initial load, then pushed updates from the Rust poller. */
export function useSessions(): AgentSession[] {
  const [sessions, setSessions] = useState<AgentSession[]>([]);

  useEffect(() => {
    invoke<AgentSession[]>("listSessions").then(setSessions).catch(console.error);
    const unlisten = listen<AgentSession[]>(SESSIONS_EVENT, (e) => setSessions(e.payload));
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  return sessions;
}
