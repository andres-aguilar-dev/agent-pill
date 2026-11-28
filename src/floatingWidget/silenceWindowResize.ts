/**
 * The window resizes itself to fit the pill (useFitWindow). Motion takes any change of the window's width
 * as a user resize and cancels layout animations for 250 ms, so a session entering in horizontal
 * mode made the pill jump instead of grow. Nothing in the app needs resize events, so they stop here.
 * Must run before the first render (Motion subscribes on mount).
 */
export function silenceWindowResize(): void {
  window.addEventListener("resize", (event) => event.stopImmediatePropagation(), { capture: true });
}
