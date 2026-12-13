export const CALLOUT_TONE = {
  ERROR: "error",
  WARNING: "warning",
} as const;

export type CalloutTone = (typeof CALLOUT_TONE)[keyof typeof CALLOUT_TONE];

export const CALLOUT_ROLE = {
  [CALLOUT_TONE.ERROR]: "alert",
  [CALLOUT_TONE.WARNING]: "status",
} as const satisfies Record<CalloutTone, string>;

export const CALLOUT_TONE_CLASS = {
  [CALLOUT_TONE.ERROR]: { surface: "bg-raised", accent: "bg-error", title: "text-ink" },
  [CALLOUT_TONE.WARNING]: { surface: "bg-warn-surface", accent: "bg-ember", title: "text-warn-ink" },
} as const satisfies Record<CalloutTone, { surface: string; accent: string; title: string }>;
