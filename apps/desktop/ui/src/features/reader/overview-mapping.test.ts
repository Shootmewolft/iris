import { m } from "../../shared/i18n";
import type { SectionOverviewDto } from "../../shared/ipc";
import { minimapSummary, toMinimap, toOutline } from "./overview-mapping";

const UNKNOWN = { kind: "unknown" } as const;

function known(translated: number, translatable: number) {
  return { kind: "known", translated, translatable } as const;
}

function section(index: number, progress: SectionOverviewDto["progress"], headings: SectionOverviewDto["headings"] = []): SectionOverviewDto {
  return { section: index, headings, progress };
}

const SECTIONS: readonly SectionOverviewDto[] = [
  section(0, known(3, 3), [{ blockId: 1, text: "Storage and Retrieval", translation: "Almacenamiento y recuperación" }]),
  section(1, known(1, 4)),
  section(2, known(0, 0), [{ blockId: 9, text: "Replication", translation: null }]),
  section(3, UNKNOWN),
];

describe("toOutline", () => {
  it("lists every heading with its page, preferring the translation", () => {
    expect(toOutline(SECTIONS)).toEqual([
      { id: "1", page: 1, title: "Almacenamiento y recuperación", translated: true },
      { id: "9", page: 3, title: "Replication", translated: true },
    ]);
  });
});

describe("toMinimap", () => {
  it("lights fully translated sections and marks the current page", () => {
    const ticks = toMinimap(SECTIONS, 2, 10);
    expect(ticks.map((tick) => [tick.firstPage, tick.lastPage, tick.lit, tick.current])).toEqual([
      [1, 1, true, false],
      [2, 2, false, true],
      [3, 3, true, false],
      [4, 4, false, false],
    ]);
  });

  it("groups sections into buckets when there are more sections than ticks", () => {
    const ticks = toMinimap(SECTIONS, 3, 2);
    expect(ticks.map((tick) => [tick.firstPage, tick.lastPage, tick.lit, tick.current])).toEqual([
      [1, 2, false, false],
      [3, 4, false, true],
    ]);
  });

  it("labels a tick with the first chapter heading in its bucket", () => {
    const ticks = toMinimap(SECTIONS, 1, 10, 1);
    expect(ticks.map((tick) => tick.label)).toEqual(["Almacenamiento y recuperación", undefined, "Replication", undefined]);
  });

  it("drops labels that would sit too close to the previous one", () => {
    const crowded = [0, 1, 2].map((index) => section(index, known(1, 1), [{ blockId: index, text: `Part ${index}`, translation: null }]));
    expect(toMinimap(crowded, 1, 10, 2).map((tick) => tick.label)).toEqual(["Part 0", undefined, "Part 2"]);
  });
});

describe("minimapSummary", () => {
  it("states the current page, how many pages each mark stands for and how many are translated", () => {
    expect(minimapSummary(SECTIONS, 2, 2)).toBe(m["reader.minimap.summary"]({ page: 2, pages: 2, translated: 2 }));
  });

  it("says each mark is one page when every page has its own mark", () => {
    expect(minimapSummary(SECTIONS, 2, 10)).toBe(m["reader.minimap.summaryOne"]({ page: 2, translated: 2 }));
  });
});
