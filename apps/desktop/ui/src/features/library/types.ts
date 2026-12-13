import type { BackgroundView } from "./background";

export const DOCUMENT_BADGE = {
  WORD: "word",
  EPUB: "epub",
  ODT: "odt",
  MARKDOWN: "markdown",
  TEXT: "text",
  HTML: "html",
} as const;

export type DocumentBadge = (typeof DOCUMENT_BADGE)[keyof typeof DOCUMENT_BADGE];

export const SEGMENT = {
  LIT: "lit",
  UNLIT: "unlit",
} as const;

export type Segment = (typeof SEGMENT)[keyof typeof SEGMENT];

export interface LibraryProgress {
  readonly segments: readonly Segment[];
  readonly translatedPages: number;
  readonly complete: boolean;
}

export interface LibraryHealth {
  readonly scannedPages: readonly number[];
  readonly damagedPages: readonly number[];
}

export interface LibraryDocument {
  readonly id: string;
  readonly title: string;
  readonly badge?: DocumentBadge;
  readonly currentPage: number;
  readonly pageCount: number;
  readonly hasPages: boolean;
  readonly lastOpenedAt: Date;
  readonly progress?: LibraryProgress;
  readonly background?: BackgroundView;
  readonly health?: LibraryHealth;
}
