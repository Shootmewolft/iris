export const WICK_STATE = {
  QUEUED: "queued",
  TRANSLATING: "translating",
  TRANSLATED: "translated",
  EDITED: "edited",
  STALE: "stale",
  ERROR: "error",
} as const;

export type WickState = (typeof WICK_STATE)[keyof typeof WICK_STATE];

export const WICK_MOTION_CLASS = {
  FLICKER: "motion-safe:animate-flicker",
  STILL: "animate-none",
} as const;

export const WICK_STATE_CLASS = {
  [WICK_STATE.QUEUED]: "border-s-3 border-dotted border-unlit",
  [WICK_STATE.TRANSLATING]: "bg-ember",
  [WICK_STATE.TRANSLATED]: "bg-accent",
  [WICK_STATE.EDITED]: "bg-accent",
  [WICK_STATE.STALE]: "border-s-3 border-dashed border-accent",
  [WICK_STATE.ERROR]: "bg-error",
} as const satisfies Record<WickState, string>;
