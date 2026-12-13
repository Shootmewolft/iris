export const CHECKBOX_SIZE = {
  REGULAR: "regular",
  COMPACT: "compact",
} as const;

export type CheckboxSize = (typeof CHECKBOX_SIZE)[keyof typeof CHECKBOX_SIZE];

export const CHECKBOX_SIZE_CLASS = {
  [CHECKBOX_SIZE.REGULAR]: { box: "size-check", row: "gap-2.5 text-ui" },
  [CHECKBOX_SIZE.COMPACT]: { box: "size-check-compact", row: "gap-2 text-ui" },
} as const satisfies Record<CheckboxSize, { box: string; row: string }>;
