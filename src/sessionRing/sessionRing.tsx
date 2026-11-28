import { AnimatePresence, motion } from "motion/react";
import type { AgentSession } from "../sessions/agentSession";
import { formatElapsed } from "../sessions/formatElapsed";
import "./sessionRing.css";

const SOURCE_BADGE: Record<AgentSession["source"], string> = {
  t3Code: "T3",
  claudeCode: "CC",
};

const STATUS_FLAG: Record<AgentSession["status"], string | null> = {
  working: null,
  waiting: "?",
  done: "✓",
  failed: "!",
};

const RADIUS = 26;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

interface Props {
  session: AgentSession;
  now: number;
}

export function SessionRing({ session, now }: Props) {
  const elapsed = (session.endedAt ?? now) - session.startedAt;
  // No real progress exists: an indeterminate arc while working, a full ring once it ends.
  const filled = session.status === "working" ? 0.3 : 1;

  return (
    <div className={`sessionRing sessionRing--${session.status}`} title={session.title}>
      <div className="sessionRing__dial">
        <svg viewBox="0 0 64 64" className="sessionRing__svg" aria-hidden="true">
          <circle className="sessionRing__track" cx="32" cy="32" r={RADIUS} />
          <circle
            className="sessionRing__arc"
            cx="32"
            cy="32"
            r={RADIUS}
            strokeDasharray={`${CIRCUMFERENCE * filled} ${CIRCUMFERENCE}`}
          />
        </svg>
        <span className={`sessionRing__badge sessionRing__badge--${session.source}`}>
          {SOURCE_BADGE[session.source]}
        </span>
        <AnimatePresence>
          {STATUS_FLAG[session.status] && (
            <motion.span
              key={session.status}
              className="sessionRing__flag"
              initial={{ scale: 0, rotate: -45 }}
              animate={{ scale: 1, rotate: 0 }}
              exit={{ scale: 0, opacity: 0 }}
              transition={{ type: "spring", stiffness: 600, damping: 20 }}
            >
              {STATUS_FLAG[session.status]}
            </motion.span>
          )}
        </AnimatePresence>
      </div>
      <span className="sessionRing__time">{formatElapsed(elapsed)}</span>
    </div>
  );
}
