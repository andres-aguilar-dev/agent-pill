import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

export type Orientation = "vertical" | "horizontal";

const STORAGE_KEY = "agentPill.orientation";
// Must match sessionRing.css / floatingWidget.css.
const RING_STEP = { vertical: 96, horizontal: 84 }; // ring + gap along the main axis
const PADDING = 20;
const FOOTER = 44; // orientation button
const THICKNESS = 96;

export function loadOrientation(): Orientation {
  try {
    return localStorage.getItem(STORAGE_KEY) === "horizontal" ? "horizontal" : "vertical";
  } catch {
    return "vertical";
  }
}

export function saveOrientation(orientation: Orientation): void {
  try {
    localStorage.setItem(STORAGE_KEY, orientation);
  } catch {
    /* storage unavailable: keep the default */
  }
}

/** Sizes the native window to the content for the orientation and number of sessions. */
export async function fitWindow(orientation: Orientation, count: number): Promise<void> {
  const length = PADDING + Math.max(count, 1) * RING_STEP[orientation] + FOOTER;
  const size = orientation === "vertical" ? new LogicalSize(THICKNESS, length) : new LogicalSize(length, THICKNESS);
  await getCurrentWindow().setSize(size);
}
