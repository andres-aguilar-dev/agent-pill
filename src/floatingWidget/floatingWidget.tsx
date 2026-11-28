import { getCurrentWindow } from "@tauri-apps/api/window";
import { type MouseEvent, useEffect, useState } from "react";
import { SessionRing } from "../sessionRing/sessionRing";
import { useNow } from "../sessions/useNow";
import { useSessions } from "../sessions/useSessions";
import { fitWindow, loadOrientation, type Orientation, saveOrientation } from "./orientation";

export function FloatingWidget() {
  const sessions = useSessions();
  const now = useNow();
  const [orientation, setOrientation] = useState<Orientation>(loadOrientation);

  useEffect(() => {
    fitWindow(orientation, sessions.length).catch(console.error);
  }, [orientation, sessions.length]);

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
    <main className={`floatingWidget floatingWidget--${orientation}`} onMouseDown={startDrag}>
      <section className="floatingWidget__sessions">
        {sessions.length === 0 ? (
          <span className="floatingWidget__empty">No sessions</span>
        ) : (
          sessions.map((s) => <SessionRing key={`${s.source}:${s.id}`} session={s} now={now} />)
        )}
      </section>
      <button type="button" className="floatingWidget__toggle" onClick={toggleOrientation} title="Switch orientation">
        •••
      </button>
    </main>
  );
}
