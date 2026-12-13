import { m } from "../../shared/i18n";
import { calendarDaysBetween, formatList, formatRelativeDay } from "../../shared/i18n/format";
import type { DocumentDto, DocumentHealthDto, SectionProgressDto } from "../../shared/ipc";
import { BACKGROUND_STATUS } from "./background";
import { DOCUMENT_BADGE, SEGMENT, type DocumentBadge, type LibraryDocument, type LibraryHealth, type LibraryProgress, type Segment } from "./types";

export { DOCUMENT_BADGE, SEGMENT };

export const PROGRESS_TONE = {
  QUIET: "quiet",
  ACTIVE: "active",
} as const;

export type ProgressTone = (typeof PROGRESS_TONE)[keyof typeof PROGRESS_TONE];

export interface ProgressStatus {
  readonly label: string;
  readonly tone: ProgressTone;
}

export const BADGE_LABEL: Record<DocumentBadge, () => string> = {
  [DOCUMENT_BADGE.WORD]: () => m["library.format.word"](),
  [DOCUMENT_BADGE.EPUB]: () => m["library.format.epub"](),
  [DOCUMENT_BADGE.ODT]: () => m["library.format.odt"](),
  [DOCUMENT_BADGE.MARKDOWN]: () => m["library.format.markdown"](),
  [DOCUMENT_BADGE.TEXT]: () => m["library.format.text"](),
  [DOCUMENT_BADGE.HTML]: () => m["library.format.html"](),
};

const BADGE_BY_EXTENSION: Readonly<Record<string, DocumentBadge>> = {
  docx: DOCUMENT_BADGE.WORD,
  epub: DOCUMENT_BADGE.EPUB,
  odt: DOCUMENT_BADGE.ODT,
  md: DOCUMENT_BADGE.MARKDOWN,
  markdown: DOCUMENT_BADGE.MARKDOWN,
  txt: DOCUMENT_BADGE.TEXT,
  html: DOCUMENT_BADGE.HTML,
  htm: DOCUMENT_BADGE.HTML,
  xhtml: DOCUMENT_BADGE.HTML,
};

export const SECTION_PROGRESS_KIND = {
  KNOWN: "known",
  UNKNOWN: "unknown",
} as const satisfies Record<string, SectionProgressDto["kind"]>;

const PAGE_OFFSET = 1;
const MILLISECONDS_PER_SECOND = 1000;
const EXTENSION_SEPARATOR = ".";
const PAGES_PER_SEGMENT = 10;
const MIN_SEGMENTS = 12;
const MAX_SEGMENTS = 60;
const LIT_THRESHOLD = 0.5;
const FULL = 1;
const NONE = 0;
const ONE = 1;
const ROUNDING_STEP = 10;
const TODAY = 0;
const DIACRITICS = /\p{Diacritic}/gu;
const NORMAL_FORM = "NFD";

export function documentBadge(fileName: string): DocumentBadge | undefined {
  const separator = fileName.lastIndexOf(EXTENSION_SEPARATOR);
  const extension = separator < 0 ? "" : fileName.slice(separator + 1).toLowerCase();
  return BADGE_BY_EXTENSION[extension];
}

export function toLibraryDocument(document: DocumentDto): LibraryDocument {
  const badge = documentBadge(document.fileName);
  return {
    id: String(document.id),
    title: document.title ?? document.fileName,
    ...(badge ? { badge } : {}),
    currentPage: document.lastSection + PAGE_OFFSET,
    pageCount: document.sectionCount,
    hasPages: document.hasPages,
    lastOpenedAt: new Date(document.openedAt * MILLISECONDS_PER_SECOND),
  };
}

function translatedFraction(section: SectionProgressDto): number {
  if (section.kind !== SECTION_PROGRESS_KIND.KNOWN) {
    return NONE;
  }
  return section.translatable === NONE ? FULL : Math.min(FULL, section.translated / section.translatable);
}

function segmentCount(sections: number): number {
  return Math.min(MAX_SEGMENTS, Math.max(Math.ceil(sections / PAGES_PER_SEGMENT), Math.min(sections, MIN_SEGMENTS)));
}

export function toLibraryProgress(sections: readonly SectionProgressDto[]): LibraryProgress {
  const fractions = sections.map(translatedFraction);
  const count = segmentCount(fractions.length);
  const segments: Segment[] = Array.from({ length: count }, (_, index) => {
    const bucket = fractions.slice(Math.floor((index * fractions.length) / count), Math.floor(((index + 1) * fractions.length) / count));
    const mean = bucket.reduce((sum, fraction) => sum + fraction, NONE) / bucket.length;
    return mean >= LIT_THRESHOLD ? SEGMENT.LIT : SEGMENT.UNLIT;
  });
  return {
    segments,
    translatedPages: Math.round(fractions.reduce((sum, fraction) => sum + fraction, NONE)),
    complete: fractions.length > NONE && fractions.every((fraction) => fraction === FULL),
  };
}

export function sizeLabel(document: LibraryDocument): string {
  return document.hasPages ? m["library.item.pages"]({ count: document.pageCount }) : m["library.item.chapters"]({ count: document.pageCount });
}

export function positionLabel(document: LibraryDocument, now: Date): string {
  const position = document.currentPage;
  if (calendarDaysBetween(document.lastOpenedAt, now) <= TODAY) {
    return document.hasPages ? m["library.item.readingPage"]({ position }) : m["library.item.readingChapter"]({ position });
  }
  const when = formatRelativeDay(document.lastOpenedAt, now);
  return document.hasPages ? m["library.item.openedPage"]({ when, position }) : m["library.item.openedChapter"]({ when, position });
}

function approximate(count: number): number {
  return count < ROUNDING_STEP ? count : Math.round(count / ROUNDING_STEP) * ROUNDING_STEP;
}

function translatedLabel(document: LibraryDocument, progress: LibraryProgress): string {
  if (progress.complete) {
    return m["library.status.all"]();
  }
  if (progress.translatedPages === NONE) {
    return m["library.status.none"]();
  }
  if (progress.translatedPages === ONE) {
    return document.hasPages ? m["library.status.onePage"]() : m["library.status.oneChapter"]();
  }
  const count = approximate(progress.translatedPages);
  return document.hasPages ? m["library.status.pages"]({ count }) : m["library.status.chapters"]({ count });
}

export function progressStatus(document: LibraryDocument): ProgressStatus | undefined {
  if (document.background?.status === BACKGROUND_STATUS.RUNNING) {
    return { label: m["background.status.running"](), tone: PROGRESS_TONE.ACTIVE };
  }
  if (!document.progress) {
    return undefined;
  }
  return { label: translatedLabel(document, document.progress), tone: PROGRESS_TONE.QUIET };
}

function normalized(text: string): string {
  return text.normalize(NORMAL_FORM).replace(DIACRITICS, "").toLocaleLowerCase().trim();
}

export function filterDocuments(documents: readonly LibraryDocument[], query: string): readonly LibraryDocument[] {
  const needle = normalized(query);
  if (needle.length === NONE) {
    return documents;
  }
  return documents.filter((document) => normalized(document.title).includes(needle));
}

export function toLibraryHealth(health: DocumentHealthDto): LibraryHealth | undefined {
  if (health.scannedPages.length === 0 && health.damagedPages.length === 0) {
    return undefined;
  }
  const toPageNumber = (section: number) => section + 1;
  return { scannedPages: health.scannedPages.map(toPageNumber), damagedPages: health.damagedPages.map(toPageNumber) };
}

export function damagedNotice(health: LibraryHealth): { title: string; body: string } | undefined {
  const count = health.damagedPages.length;
  if (count === 0) {
    return undefined;
  }
  const pages = formatList(health.damagedPages.map(String));
  return { title: m["library.health.damagedTitle"]({ count }), body: m["library.health.damagedBody"]({ count, pages }) };
}

export function scannedNote(health: LibraryHealth): string | undefined {
  const count = health.scannedPages.length;
  if (count === 0) {
    return undefined;
  }
  return m["library.health.scanned"]({ count });
}
