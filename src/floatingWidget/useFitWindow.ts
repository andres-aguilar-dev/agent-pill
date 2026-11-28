import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { type RefObject, useEffect } from "react";
import { SHRINK_DELAY_MS } from "./motionPresets";

interface Size {
  width: number;
  height: number;
}

/**
 * Keeps the native window the size of the pill.
 * Grows at once (so entering sessions aren't clipped) and shrinks after a delay
 * (so exits and the animated reflow aren't clipped either).
 */
export function useFitWindow(ref: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const element = ref.current;
    if (!element) return;

    const window = getCurrentWindow();
    let current: Size = { width: 0, height: 0 };
    let shrinkTimer: ReturnType<typeof setTimeout> | undefined;

    const apply = (size: Size) => {
      if (size.width === current.width && size.height === current.height) return;
      current = size;
      window.setSize(new LogicalSize(size.width, size.height)).catch(console.error);
    };

    const observer = new ResizeObserver(([entry]) => {
      const box = entry.borderBoxSize[0];
      const target = { width: Math.ceil(box.inlineSize), height: Math.ceil(box.blockSize) };
      apply({
        width: Math.max(current.width, target.width),
        height: Math.max(current.height, target.height),
      });
      clearTimeout(shrinkTimer);
      shrinkTimer = setTimeout(() => apply(target), SHRINK_DELAY_MS);
    });

    observer.observe(element);
    return () => {
      observer.disconnect();
      clearTimeout(shrinkTimer);
    };
  }, [ref]);
}
