import type { SectionOverviewDto } from "../../shared/ipc";
import { currentChapter, readyAhead } from "./reader-progress";

const UNKNOWN = { kind: "unknown" } as const;
const DONE = { kind: "known", translated: 2, translatable: 2 } as const;
const PENDING = { kind: "known", translated: 0, translatable: 2 } as const;

function section(index: number, progress: SectionOverviewDto["progress"], headings: SectionOverviewDto["headings"] = []): SectionOverviewDto {
  return { section: index, headings, progress };
}

function heading(blockId: number, text: string, translation: string | null = null) {
  return { blockId, text, translation };
}

describe("readyAhead", () => {
  const sections = [section(0, DONE), section(1, DONE), section(2, DONE), section(3, PENDING), section(4, DONE)];

  it("spans the consecutive translated pages right after the current one", () => {
    expect(readyAhead(sections, 1)).toEqual({ first: 2, last: 3 });
  });

  it("is empty when the next page is not translated yet", () => {
    expect(readyAhead(sections, 3)).toBeUndefined();
  });

  it("is empty on the last page", () => {
    expect(readyAhead(sections, 5)).toBeUndefined();
  });

  it("stops at pages whose progress is unknown", () => {
    expect(readyAhead([section(0, DONE), section(1, DONE), section(2, UNKNOWN)], 1)).toEqual({ first: 2, last: 2 });
  });
});

describe("currentChapter", () => {
  const sections = [
    section(0, DONE, [heading(1, "Foundations", "Fundamentos")]),
    section(1, DONE),
    section(2, PENDING, [heading(7, "Storage and Retrieval", "Almacenamiento y recuperación")]),
    section(3, DONE),
    section(4, PENDING, [heading(9, "Encoding")]),
    section(5, PENDING),
  ];

  it("is the last heading at or before the current page, numbered by its place in the outline", () => {
    expect(currentChapter(sections, 4)).toEqual({
      number: 2,
      title: "Almacenamiento y recuperación",
      firstSection: 2,
      lastSection: 3,
      translated: false,
    });
  });

  it("runs to the end of the document after the last heading, using the original title when untranslated", () => {
    expect(currentChapter(sections, 6)).toEqual({ number: 3, title: "Encoding", firstSection: 4, lastSection: 5, translated: false });
  });

  it("is the first chapter that starts on a page holding several headings", () => {
    const shared = [section(0, DONE, [heading(1, "Chapter One", "Capítulo uno"), heading(5, "The Morning After", "A la mañana siguiente")]), section(1, PENDING)];

    expect(currentChapter(shared, 1)).toEqual({ number: 1, title: "Capítulo uno", firstSection: 0, lastSection: 0, translated: true });
    expect(currentChapter(shared, 2)?.title).toBe("A la mañana siguiente");
  });

  it("is translated when every page of the chapter is", () => {
    expect(currentChapter(sections, 2)?.translated).toBe(true);
  });

  it("is empty before the first heading", () => {
    expect(currentChapter([section(0, DONE), section(1, DONE, [heading(3, "Intro")])], 1)).toBeUndefined();
  });

  it("is the later chapter on the pages after a shared page", () => {
    const shared = [section(0, DONE, [heading(1, "One"), heading(2, "Two")]), section(1, DONE)];
    expect(currentChapter(shared, 2)).toEqual({ number: 2, title: "Two", firstSection: 0, lastSection: 1, translated: true });
  });
});
