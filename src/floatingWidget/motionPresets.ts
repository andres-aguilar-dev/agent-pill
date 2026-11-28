import type { Transition } from "motion/react";

/** Shared spring: a slight bounce on enter, smooth reflow. */
export const SPRING: Transition = { type: "spring", stiffness: 420, damping: 32, mass: 0.8 };

/** How a session enters and leaves: scale + blur. */
export const SESSION_PRESENCE = {
  initial: { opacity: 0, scale: 0.3, filter: "blur(8px)" },
  animate: { opacity: 1, scale: 1, filter: "blur(0px)" },
  exit: {
    opacity: 0,
    scale: 0.3,
    filter: "blur(8px)",
    transition: { duration: 0.22, ease: [0.4, 0, 1, 1] },
  },
} as const;

/** Longer than the exit + reflow, so the window shrinks only after them. */
export const SHRINK_DELAY_MS = 550;
