import { AnimatePresence, motion } from "motion/react";
import type { AgentSession } from "../sessions/agentSession";
import { formatElapsed } from "../sessions/formatElapsed";
import claudeSymbol from "./claudeSymbol.svg";
import cursorSymbol from "./cursorSymbol.svg";
import "./sessionRing.css";

/**
 * Claude Code and Cursor: their official symbols (Claude's from claude.ai, Cursor's cube from its brand
 * assets), unaltered, only to say where the session comes from. T3 Code: a text badge, no logo.
 */
function SourceBadge({ source }: { source: AgentSession["source"] }) {
  if (source === "claudeCode") {
    return <img className="sessionRing__symbol" src={claudeSymbol} alt="Claude Code" draggable={false} />;
  }
  if (source === "cursor") {
    return (
      <img
        className="sessionRing__symbol sessionRing__symbol--cursor"
        src={cursorSymbol}
        alt="Cursor"
        draggable={false}
      />
    );
  }
  return <>T3</>;
}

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
  /** The mouse is over it (relayed from Rust: `:hover` never fires in the pill). */
  hovered: boolean;
  /** Brings the session's app to the front (T3 Code, Cursor, or the terminal running Claude Code). */
  onOpen: (session: AgentSession) => void;
  /** Right-click: the ring's menu (Dismiss). */
  onMenu: (session: AgentSession) => void;
}

export function SessionRing({ session, now, hovered, onOpen, onMenu }: Props) {
  const elapsed = (session.endedAt ?? now) - session.startedAt;
  // No real progress exists: an indeterminate arc while working, a full ring once it ends.
  const filled = session.status === "working" ? 0.3 : 1;

  return (
    // A div, not a button: the pill never takes focus, and the drag starts on any element but buttons.
    // biome-ignore lint/a11y/useSemanticElements: see above
    <div
      className={`sessionRing sessionRing--${session.status}${hovered ? " sessionRing--hovered" : ""}`}
      title={session.title}
      role="button"
      tabIndex={-1}
      onClick={() => onOpen(session)}
      onContextMenu={(e) => {
        e.preventDefault();
        onMenu(session);
      }}
      onKeyDown={(e) => e.key === "Enter" && onOpen(session)}
    >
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
        <span className="sessionRing__badge">
          <SourceBadge source={session.source} />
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
