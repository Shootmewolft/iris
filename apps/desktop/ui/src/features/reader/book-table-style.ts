export const BOOK_TABLE_CLASS = {
  scroller: "min-w-0 overflow-x-auto",
  table: "border-collapse font-book text-book",
  head: "border-b-(length:--control-border) border-ink py-2 pe-6 text-start align-baseline font-semibold",
  cell: "border-b border-rule py-2 pe-6 text-start align-baseline",
  numeric: "text-end tabular-nums",
  translation: "text-ink",
  source: "text-muted",
  original: "-ms-5 rounded-piece bg-soft px-5 py-4 italic text-accent-strong",
} as const;
