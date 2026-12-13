export const FIELD_CLASS = {
  wrapper: "flex min-w-0 flex-col gap-2",
  label: "text-label font-semibold",
  hiddenLabel: "sr-only",
  control:
    "h-control rounded-piece border-(length:--control-border) border-control bg-raised px-3 text-ink placeholder:text-disabled",
  area: "rounded-piece border-(length:--control-border) border-control bg-raised px-3 py-2.5 text-ink placeholder:text-disabled",
} as const;

export const FIELD_FONT = {
  UI: "ui",
  MONO: "mono",
  BOOK: "book",
} as const;

export type FieldFont = (typeof FIELD_FONT)[keyof typeof FIELD_FONT];

export const FIELD_FONT_CLASS = {
  [FIELD_FONT.UI]: "font-ui text-ui",
  [FIELD_FONT.MONO]: "font-mono text-label",
  [FIELD_FONT.BOOK]: "font-book text-book",
} as const satisfies Record<FieldFont, string>;

export const FIELD_TYPE = {
  TEXT: "text",
  PASSWORD: "password",
} as const;

export type FieldType = (typeof FIELD_TYPE)[keyof typeof FIELD_TYPE];
