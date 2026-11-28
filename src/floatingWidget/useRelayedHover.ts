import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";

const POINTER_EVENT = "pill:pointer";

/**
 * The session under the mouse, from the `data-session-key` of the element there. CSS `:hover` never
 * fires because the pill's window never becomes key, so Rust relays the mouse position instead
 * (floatingWindow/pointerRelay.rs): `[x, y]` in CSS pixels while it's over the pill, `null` once it leaves.
 * CSS `cursor` doesn't show either, so it asks Rust for the pointing hand over a ring (floatingWindow/handCursor.rs).
 */
export function useRelayedHover(): string | null {
  const [hovered, setHovered] = useState<string | null>(null);
  const hand = useRef(false);

  useEffect(() => {
    const unlisten = listen<[number, number] | null>(POINTER_EVENT, ({ payload }) => {
      const element = payload && document.elementFromPoint(payload[0], payload[1]);
      const ring = element?.closest<HTMLElement>("[data-session-key]");
      setHovered(ring?.dataset.sessionKey ?? null);
      // The hand over anything clickable: a ring or the orientation button.
      const clickable = Boolean(ring ?? element?.closest("button"));
      if (hand.current !== clickable) {
        hand.current = clickable;
        invoke("setHandCursor", { on: hand.current }).catch(console.error);
      }
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  return hovered;
}
