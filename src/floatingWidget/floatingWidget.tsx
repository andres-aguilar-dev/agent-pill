import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "motion/react";
import { type MouseEvent, useRef, useState } from "react";
import { SessionRing } from "../sessionRing/sessionRing";
import { useNow } from "../sessions/useNow";
import { useSessions } from "../sessions/useSessions";
import { SESSION_PRESENCE, SPRING } from "./motionPresets";
import { loadOrientation, type Orientation, saveOrientation } from "./orientation";
import { useFitWindow } from "./useFitWindow";

export function FloatingWidget() {
  const sessions = useSessions();
  const now = useNow();
  const [orientation, setOrientation] = useState<Orientation>(loadOrientation);
  const pillRef = useRef<HTMLElement>(null);
  useFitWindow(pillRef);

  const toggleOrientation = () => {
    const next = orientation === "vertical" ? "horizontal" : "vertical";
    saveOrientation(next);
    setOrientation(next);
  };

  // Drag from anywhere (rings included) except the button.
  const startDrag = (e: MouseEvent) => {
    if (e.button === 0 && !(e.target as HTMLElement).closest("button")) {
      getCurrentWindow().startDragging().catch(console.error);
    }
  };

  return (
    <motion.main
      ref={pillRef}
      layout
      transition={SPRING}
      style={{ borderRadius: 24 }}
      className={`floatingWidget floatingWidget--${orientation}`}
      onMouseDown={startDrag}
    >
      <motion.section layout transition={SPRING} className="floatingWidget__sessions">
        <AnimatePresence mode="popLayout">
          {sessions.length === 0 ? (
            <motion.span key="empty" layout {...SESSION_PRESENCE} transition={SPRING} className="floatingWidget__empty">
              —
            </motion.span>
          ) : (
            sessions.map((s) => (
              <motion.div key={`${s.source}:${s.id}`} layout {...SESSION_PRESENCE} transition={SPRING}>
                <SessionRing session={s} now={now} />
              </motion.div>
            ))
          )}
        </AnimatePresence>
      </motion.section>
      <motion.button
        type="button"
        layout
        transition={SPRING}
        className="floatingWidget__toggle"
        onClick={toggleOrientation}
        title="Switch orientation"
      >
        •••
      </motion.button>
    </motion.main>
  );
}
