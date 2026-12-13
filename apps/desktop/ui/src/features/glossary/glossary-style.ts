export const CHIP_CLASS = {
  base: "flex flex-col gap-0.5 rounded-piece px-3.5 py-2 font-book",
  translated: "bg-soft",
  kept: "bg-chip",
  original: "text-ui-large text-accent-strong italic",
  translation: "text-ui-large text-ink",
  note: "font-ui text-note text-muted",
} as const;

export const TABLE_CLASS = {
  table: "w-full border-separate border-spacing-0",
  head: "border-b-(length:--control-border) border-ink px-3 py-4 text-start align-middle font-ui text-label font-semibold",
  cell: "border-b border-rule px-3 py-4 text-start align-middle group-last/row:border-b-0",
  original: "font-book text-book-row font-normal italic text-accent-strong",
  translation: "font-book text-book-row",
  muted: "font-ui text-ui text-muted",
  note: "font-ui text-label text-muted",
  changed: "font-ui text-ui text-ember-ink",
  numeric: "font-ui text-ui tabular-nums",
  numericCell: "flex items-center justify-end gap-4",
  actions:
    "flex gap-4 font-ui text-label opacity-0 group-hover/row:opacity-100 group-focus-within/row:opacity-100",
} as const;

export const COLUMN_WIDTH_CLASS = {
  source: "w-8/25",
  translation: "w-17/50",
  scope: "w-9/50",
  paragraphs: "w-4/25 text-end",
} as const;

export const TAB_CLASS = {
  list: "flex gap-1 rounded-pill bg-chip p-1",
  base: "h-control-compact rounded-pill px-4 font-ui text-ui whitespace-nowrap",
  active: "bg-ink font-semibold text-surface",
  idle: "font-medium text-muted hover:text-ink",
} as const;

export const FORM_CLASS = {
  form: "flex flex-col gap-3 font-ui text-ink",
  row: "flex flex-wrap items-end gap-4",
  field: "flex min-w-0 grow basis-50 flex-col gap-1.5",
  scopeField: "flex min-w-0 shrink basis-42.5 flex-col gap-1.5",
  label: "text-label font-semibold",
  input: "h-control rounded-piece border-(length:--control-border) border-control bg-raised px-3 font-book text-book-field text-ink placeholder:text-disabled disabled:text-disabled",
  original: "italic",
  select: "h-control rounded-piece border-(length:--control-border) border-control bg-raised px-2.5 font-ui text-ui text-ink",
  check: "flex h-control items-center gap-2 text-ui",
  checkbox: "size-4.5 accent-accent",
} as const;

export const CARD_CLASS = "rounded-panel bg-raised p-5 shadow-floating";
