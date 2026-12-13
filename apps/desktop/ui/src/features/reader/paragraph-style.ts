import { BLOCK_KIND, type BlockKind } from "./types";

export const PARAGRAPH_DISPLAY = {
  TRANSLATION: "translation",
  SOURCE: "source",
} as const;

export type ParagraphDisplay = (typeof PARAGRAPH_DISPLAY)[keyof typeof PARAGRAPH_DISPLAY];

type TextualKind = Exclude<BlockKind, typeof BLOCK_KIND.CODE>;

export const TEXT_TAG = {
  [BLOCK_KIND.TEXT]: "p",
  [BLOCK_KIND.HEADING]: "h2",
  [BLOCK_KIND.TABLE]: "p",
  [BLOCK_KIND.FIGURE]: "p",
} as const satisfies Record<TextualKind, string>;

export const TEXT_KIND_CLASS = {
  [BLOCK_KIND.TEXT]: "text-book",
  [BLOCK_KIND.HEADING]: "text-section leading-heading font-medium",
  [BLOCK_KIND.TABLE]: "text-book",
  [BLOCK_KIND.FIGURE]: "text-book",
} as const satisfies Record<TextualKind, string>;

export const TEXT_DISPLAY_CLASS = {
  [PARAGRAPH_DISPLAY.TRANSLATION]: "text-ink",
  [PARAGRAPH_DISPLAY.SOURCE]: "text-muted",
} as const satisfies Record<ParagraphDisplay, string>;

export const PARAGRAPH_CLASS = {
  block: "flex gap-wick-gap-narrow rounded-piece sm:gap-wick-gap",
  openBlock: "-ms-5 bg-soft px-5 py-4.5",
  errorBlock: "-ms-6 rounded-panel bg-raised px-6 py-5.5",
  focused: "outline-4 outline-offset-4 outline-focus",
  paired: "bg-soft",
  content: "flex min-w-0 flex-col gap-3",
  text: "m-0 font-book",
  toggle: "block cursor-pointer rounded-piece",
  original: "m-0 font-book text-original text-accent-strong italic",
  note: "font-ui text-label text-muted",
  ocrCheck: "self-start rounded-piece bg-chip px-2 py-1 font-ui text-label text-ink-soft",
  provenance: "font-mono text-label text-muted",
  errorMessage: "font-ui text-ui leading-ui text-error-ink",
  actions: "flex flex-wrap gap-4.5 font-ui text-label text-ink",
  openActions: "flex flex-wrap gap-4.5 font-ui text-label text-accent-strong",
  wickSpace: "w-wick flex-none",
  code: "m-0 overflow-x-auto rounded-piece bg-chip px-4 py-3 font-mono text-code leading-prose text-ink-soft",
} as const;
