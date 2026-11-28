export type Orientation = "vertical" | "horizontal";

const STORAGE_KEY = "agentPill.orientation";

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
