import { m } from "../../shared/i18n";
import { formatRelativeDay } from "../../shared/i18n/format";
import type { DocumentDto, SectionProgressDto } from "../../shared/ipc";
import { BACKGROUND_STATUS } from "./background";
import {
  DOCUMENT_BADGE,
  PROGRESS_TONE,
  SECTION_PROGRESS_KIND,
  SEGMENT,
  documentBadge,
  filterDocuments,
  positionLabel,
  progressStatus,
  sizeLabel,
  toLibraryDocument,
  toLibraryProgress,
} from "./library-mapping";
import type { LibraryDocument } from "./types";

const NOW = new Date(2026, 11, 12, 10, 0);

const UNKNOWN: SectionProgressDto = { kind: SECTION_PROGRESS_KIND.UNKNOWN };

function known(translated: number, translatable: number): SectionProgressDto {
  return { kind: SECTION_PROGRESS_KIND.KNOWN, translated, translatable };
}

function sections(count: number, progress: (index: number) => SectionProgressDto): SectionProgressDto[] {
  return Array.from({ length: count }, (_, index) => progress(index));
}

function libraryDocument(overrides: Partial<LibraryDocument> = {}): LibraryDocument {
  return {
    id: "1",
    title: "Foundations of Data Systems",
    currentPage: 42,
    pageCount: 590,
    hasPages: true,
    lastOpenedAt: NOW,
    ...overrides,
  };
}

describe("library document mapping", () => {
  it("maps the stored document and its file badge", () => {
    const dto = {
      id: 7,
      title: null,
      fileName: "report.DOCX",
      sectionCount: 24,
      lastSection: 3,
      sourceLang: "en",
      targetLang: "es",
      openedAt: 1_800_000_000,
      hasPages: false,
    } as DocumentDto;

    expect(toLibraryDocument(dto)).toEqual({
      id: "7",
      title: "report.DOCX",
      badge: DOCUMENT_BADGE.WORD,
      currentPage: 4,
      pageCount: 24,
      hasPages: false,
      lastOpenedAt: new Date(1_800_000_000_000),
    });
  });

  it("badges every non-PDF format and leaves PDFs plain", () => {
    expect(documentBadge("book.epub")).toBe(DOCUMENT_BADGE.EPUB);
    expect(documentBadge("notes.md")).toBe(DOCUMENT_BADGE.MARKDOWN);
    expect(documentBadge("page.htm")).toBe(DOCUMENT_BADGE.HTML);
    expect(documentBadge("plain.txt")).toBe(DOCUMENT_BADGE.TEXT);
    expect(documentBadge("draft.odt")).toBe(DOCUMENT_BADGE.ODT);
    expect(documentBadge("book.pdf")).toBeUndefined();
  });
});

describe("library progress bar", () => {
  it("uses about one segment per ten pages", () => {
    expect(toLibraryProgress(sections(590, () => UNKNOWN)).segments).toHaveLength(59);
    expect(toLibraryProgress(sections(412, () => UNKNOWN)).segments).toHaveLength(42);
  });

  it("keeps short documents readable with up to twelve segments and caps long ones at sixty", () => {
    expect(toLibraryProgress(sections(24, () => UNKNOWN)).segments).toHaveLength(12);
    expect(toLibraryProgress(sections(5, () => UNKNOWN)).segments).toHaveLength(5);
    expect(toLibraryProgress(sections(2000, () => UNKNOWN)).segments).toHaveLength(60);
    expect(toLibraryProgress([]).segments).toEqual([]);
  });

  it("lights a segment when most of its pages are translated", () => {
    const progress = toLibraryProgress(sections(40, (index) => (index < 10 ? known(4, 4) : index < 15 ? known(1, 4) : UNKNOWN)));

    expect(progress.segments.slice(0, 4)).toEqual([SEGMENT.LIT, SEGMENT.LIT, SEGMENT.LIT, SEGMENT.UNLIT]);
    expect(progress.translatedPages).toBe(11);
    expect(progress.complete).toBe(false);
  });

  it("counts pages with nothing to translate as done", () => {
    const progress = toLibraryProgress(sections(3, () => known(0, 0)));

    expect(progress.complete).toBe(true);
    expect(progress.segments).toEqual([SEGMENT.LIT, SEGMENT.LIT, SEGMENT.LIT]);
  });
});

describe("library entry labels", () => {
  it("states the size in pages or chapters", () => {
    expect(sizeLabel(libraryDocument())).toBe(m["library.item.pages"]({ count: 590 }));
    expect(sizeLabel(libraryDocument({ hasPages: false, pageCount: 12 }))).toBe(m["library.item.chapters"]({ count: 12 }));
  });

  it("speaks of a single page or chapter in the singular", () => {
    expect(sizeLabel(libraryDocument({ pageCount: 1 }))).toBe("1 page.");
    expect(sizeLabel(libraryDocument({ hasPages: false, pageCount: 1 }))).toBe("1 chapter.");
    expect(sizeLabel(libraryDocument({ pageCount: 2 }))).toBe("2 pages.");
  });

  it("says where you were today and when you opened it otherwise", () => {
    expect(positionLabel(libraryDocument({ lastOpenedAt: new Date(2026, 11, 12, 8, 0) }), NOW)).toBe(
      m["library.item.readingPage"]({ position: 42 }),
    );
    const yesterday = new Date(2026, 11, 11, 20, 0);
    expect(positionLabel(libraryDocument({ lastOpenedAt: yesterday, currentPage: 12 }), NOW)).toBe(
      m["library.item.openedPage"]({ when: formatRelativeDay(yesterday, NOW), position: 12 }),
    );
    expect(positionLabel(libraryDocument({ lastOpenedAt: yesterday, hasPages: false, currentPage: 3 }), NOW)).toBe(
      m["library.item.openedChapter"]({ when: formatRelativeDay(yesterday, NOW), position: 3 }),
    );
  });

  it("summarizes translated pages approximately, rounded to tens", () => {
    const progress = toLibraryProgress(sections(590, (index) => (index < 183 ? known(2, 2) : UNKNOWN)));

    expect(progressStatus(libraryDocument({ progress }))).toEqual({
      label: m["library.status.pages"]({ count: 180 }),
      tone: PROGRESS_TONE.QUIET,
    });
  });

  it("says when everything, nothing or a single page is translated", () => {
    const all = toLibraryProgress(sections(4, () => known(1, 1)));
    const none = toLibraryProgress(sections(4, () => UNKNOWN));
    const one = toLibraryProgress(sections(4, (index) => (index === 0 ? known(1, 1) : UNKNOWN)));

    expect(progressStatus(libraryDocument({ progress: all }))?.label).toBe(m["library.status.all"]());
    expect(progressStatus(libraryDocument({ progress: none }))?.label).toBe(m["library.status.none"]());
    expect(progressStatus(libraryDocument({ progress: one }))?.label).toBe(m["library.status.onePage"]());
    expect(progressStatus(libraryDocument({ hasPages: false, progress: one }))?.label).toBe(m["library.status.oneChapter"]());
  });

  it("highlights a whole-document translation in progress", () => {
    const progress = toLibraryProgress(sections(4, () => UNKNOWN));
    const background = { status: BACKGROUND_STATUS.RUNNING, translated: 3, total: 10 };

    expect(progressStatus(libraryDocument({ progress, background }))).toEqual({
      label: m["background.status.running"](),
      tone: PROGRESS_TONE.ACTIVE,
    });
  });

  it("has no status before the progress is known", () => {
    expect(progressStatus(libraryDocument())).toBeUndefined();
  });
});

describe("library filter", () => {
  const documents = [libraryDocument({ id: "1" }), libraryDocument({ id: "2", title: "Notes on Probability" })];

  it("keeps the books whose title contains the query, ignoring case and accents", () => {
    expect(filterDocuments(documents, "  probabílity ").map((document) => document.id)).toEqual(["2"]);
  });

  it("keeps every book for an empty query", () => {
    expect(filterDocuments(documents, " ")).toEqual(documents);
  });
});
