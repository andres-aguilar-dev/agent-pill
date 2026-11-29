import { invoke } from "@tauri-apps/api/core";
import { IconMenuItem, Menu, NativeIcon } from "@tauri-apps/api/menu";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "motion/react";
import { type MouseEvent, useRef, useState } from "react";
import { SessionRing } from "../sessionRing/sessionRing";
import type { AgentSession } from "../sessions/agentSession";
import { useNow } from "../sessions/useNow";
import { useSessions } from "../sessions/useSessions";
import { SESSION_PRESENCE, SPRING } from "./motionPresets";
import { loadOrientation, type Orientation, saveOrientation } from "./orientation";
import { useFitWindow } from "./useFitWindow";
import { useRelayedHover } from "./useRelayedHover";

const DRAG_THRESHOLD_PX = 3;

export function FloatingWidget() {
  const sessions = useSessions();
  const now = useNow();
  const [orientation, setOrientation] = useState<Orientation>(loadOrientation);
  const pillRef = useRef<HTMLElement>(null);
  useFitWindow(pillRef);
  const hovered = useRelayedHover();

  const toggleOrientation = () => {
    const next = orientation === "vertical" ? "horizontal" : "vertical";
    saveOrientation(next);
    setOrientation(next);
  };

  // Drag from anywhere (rings included) except the button, once the mouse moves a few pixels: a
  // press that doesn't move is a click, and clicking a ring opens its session's app.
  const press = useRef<{ x: number; y: number } | null>(null);
  const dragged = useRef(false);
  const onMouseDown = (e: MouseEvent) => {
    dragged.current = false;
    press.current =
      e.button === 0 && !(e.target as HTMLElement).closest("button") ? { x: e.screenX, y: e.screenY } : null;
  };
  const onMouseMove = (e: MouseEvent) => {
    const start = press.current;
    if (!start || (e.buttons & 1) === 0) {
      press.current = null;
      return;
    }
    if (Math.hypot(e.screenX - start.x, e.screenY - start.y) >= DRAG_THRESHOLD_PX) {
      press.current = null;
      dragged.current = true;
      getCurrentWindow().startDragging().catch(console.error);
    }
  };
  const openSessionApp = (session: AgentSession) => {
    if (!dragged.current) {
      invoke("openSessionApp", { source: session.source, id: session.id }).catch(console.error);
    }
  };

  // Right-click a ring: a native menu to dismiss it (it leaves until it starts a new run).
  const showSessionMenu = async (session: AgentSession) => {
    const dismiss = await IconMenuItem.new({
      id: "dismiss",
      text: "Dismiss",
      icon: NativeIcon.StopProgress,
      action: () => {
        invoke("dismissSession", { source: session.source, id: session.id }).catch(console.error);
      },
    });
    const menu = await Menu.new({ items: [dismiss] });
    await menu.popup();
  };

  return (
    <motion.main
      ref={pillRef}
      layout
      transition={SPRING}
      style={{ borderRadius: 24 }}
      className={`floatingWidget floatingWidget--${orientation}`}
      onMouseDown={onMouseDown}
      onMouseMove={onMouseMove}
      onMouseUp={() => {
        press.current = null;
      }}
      // No WebKit menu (Reload, Inspect…) anywhere in the pill.
      onContextMenu={(e) => e.preventDefault()}
    >
      <motion.section layout transition={SPRING} className="floatingWidget__sessions">
        <AnimatePresence mode="popLayout">
          {sessions.length === 0 ? (
            <motion.span key="empty" layout {...SESSION_PRESENCE} transition={SPRING} className="floatingWidget__empty">
              —
            </motion.span>
          ) : (
            sessions.map((s) => {
              const key = `${s.source}:${s.id}`;
              return (
                <motion.div key={key} data-session-key={key} layout {...SESSION_PRESENCE} transition={SPRING}>
                  <SessionRing
                    session={s}
                    now={now}
                    hovered={hovered === key}
                    onOpen={openSessionApp}
                    onMenu={(session) => showSessionMenu(session).catch(console.error)}
                  />
                </motion.div>
              );
            })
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
