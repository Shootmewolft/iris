import { describe, expect, it } from "vitest";
import type { SectionOverviewDto } from "../../shared/ipc";
import {
  EXPORT_RANGE,
  EXPORT_TARGET,
  exportFileName,
  exportRange,
  exportTargets,
  extensionFor,
  missingPages,
  translatedCopyExtension,
} from "./export-options";

const UNKNOWN = { kind: "unknown" } as const;
const CHAPTER = { number: 3, firstSection: 1, lastSection: 2 };
const PAGE_COUNT = 4;

function known(translated: number, translatable: number) {
  return { kind: "known", translated, translatable } as const;
}

function section(index: number, progress: SectionOverviewDto["progress"]): SectionOverviewDto {
  return { section: index, headings: [], progress };
}

const SECTIONS: readonly SectionOverviewDto[] = [section(0, known(3, 3)), section(1, known(1, 4)), section(2, known(0, 0)), section(3, UNKNOWN)];

describe("export options", () => {
  it("offers the four book formats for a pdf", () => {
    expect(exportTargets("ddia.pdf")).toEqual([EXPORT_TARGET.MARKDOWN, EXPORT_TARGET.HTML, EXPORT_TARGET.EPUB, EXPORT_TARGET.PDF]);
  });

  it("adds the translated copy in the same format for docx and epub", () => {
    expect(exportTargets("notes.DOCX")).toContain(EXPORT_TARGET.SAME_FORMAT);
    expect(exportTargets("book.epub")).toContain(EXPORT_TARGET.SAME_FORMAT);
    expect(exportTargets("notes.odt")).not.toContain(EXPORT_TARGET.SAME_FORMAT);
    expect(translatedCopyExtension("README")).toBeUndefined();
  });

  it("picks the file extension of each target", () => {
    expect(extensionFor(EXPORT_TARGET.MARKDOWN, "ddia.pdf")).toBe("md");
    expect(extensionFor(EXPORT_TARGET.SAME_FORMAT, "notes.docx")).toBe("docx");
  });

  it("names the export after the document and the target language", () => {
    expect(exportFileName("ddia.pdf", "es", "epub")).toBe("ddia.es.epub");
    expect(exportFileName("README", "es", "md")).toBe("README.es.md");
  });
});

describe("export range", () => {
  it("covers the whole book", () => {
    expect(exportRange(EXPORT_RANGE.WHOLE_BOOK, { chapter: CHAPTER, firstPage: 1, lastPage: 1, pageCount: PAGE_COUNT })).toEqual({ kind: "wholeBook" });
  });

  it("covers the sections of the current chapter", () => {
    expect(exportRange(EXPORT_RANGE.CHAPTER, { chapter: CHAPTER, firstPage: 1, lastPage: 1, pageCount: PAGE_COUNT })).toEqual({
      kind: "sections",
      first: 1,
      last: 2,
    });
  });

  it("turns a page range into zero-based sections", () => {
    expect(exportRange(EXPORT_RANGE.PAGES, { firstPage: 2, lastPage: 4, pageCount: PAGE_COUNT })).toEqual({ kind: "sections", first: 1, last: 3 });
  });

  it("rejects pages outside the book, reversed ranges and a missing chapter", () => {
    expect(exportRange(EXPORT_RANGE.PAGES, { firstPage: 3, lastPage: 5, pageCount: PAGE_COUNT })).toBeUndefined();
    expect(exportRange(EXPORT_RANGE.PAGES, { firstPage: 3, lastPage: 2, pageCount: PAGE_COUNT })).toBeUndefined();
    expect(exportRange(EXPORT_RANGE.CHAPTER, { firstPage: 1, lastPage: 1, pageCount: PAGE_COUNT })).toBeUndefined();
  });
});

describe("missing pages", () => {
  it("counts pages not fully translated or never read in the whole book", () => {
    expect(missingPages(SECTIONS, { kind: "wholeBook" })).toBe(2);
  });

  it("counts only pages inside the chosen sections", () => {
    expect(missingPages(SECTIONS, { kind: "sections", first: 2, last: 2 })).toBe(0);
    expect(missingPages(SECTIONS, { kind: "sections", first: 0, last: 1 })).toBe(1);
  });
});
