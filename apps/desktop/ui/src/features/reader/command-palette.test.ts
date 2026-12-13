import { m } from "../../shared/i18n";
import { PALETTE_BACKGROUND, PALETTE_COMMAND, PALETTE_GROUP, paletteItems, type PaletteBackground, type PaletteContext } from "./command-palette";
import { READING_MODE } from "./reading-mode";

const CHAPTERS = [
  { id: "1", page: 1, title: "Almacenamiento y recuperación", translated: true },
  { id: "9", page: 151, title: "Replicación", translated: false },
];

function items(query: string, overrides: Partial<PaletteContext> = {}) {
  return paletteItems({ query, chapters: CHAPTERS, pageCount: 590, mode: READING_MODE.READING, canOpenSettings: true, ...overrides });
}

describe("paletteItems", () => {
  it("lists chapters, the other modes, settings and the library when the query is empty", () => {
    const result = items("");
    expect(result.filter((item) => item.group === PALETTE_GROUP.CHAPTERS).map((item) => item.command)).toEqual([
      { kind: PALETTE_COMMAND.GO_TO_PAGE, page: 1 },
      { kind: PALETTE_COMMAND.GO_TO_PAGE, page: 151 },
    ]);
    expect(result.filter((item) => item.group === PALETTE_GROUP.ACTIONS).map((item) => item.label)).toEqual([
      m["reader.palette.modeDual"](),
      m["reader.palette.modeOriginal"](),
      m["reader.palette.settings"](),
      m["reader.palette.library"](),
    ]);
  });

  it("describes translated chapters with their page and a lit wick", () => {
    expect(items("")[0]).toMatchObject({ label: "Almacenamiento y recuperación", hint: m["reader.palette.chapterPage"]({ page: 1 }), lit: true });
  });

  it("says when a chapter is not translated yet and leaves its wick unlit", () => {
    expect(items("")[1]).toMatchObject({ label: "Replicación", hint: m["reader.palette.untranslatedHint"]({ page: 151 }), lit: false });
  });

  it("filters chapters and actions ignoring case and accents", () => {
    expect(items("REPLICACION").map((item) => item.label)).toEqual(["Replicación"]);
  });

  it("offers going to a typed page number inside the document", () => {
    const [first] = items("42");
    expect(first).toMatchObject({
      group: PALETTE_GROUP.ACTIONS,
      label: m["reader.palette.goToPage"]({ page: 42 }),
      command: { kind: PALETTE_COMMAND.GO_TO_PAGE, page: 42 },
    });
  });

  it("ignores page numbers outside the document", () => {
    expect(items("0").some((item) => item.command.kind === PALETTE_COMMAND.GO_TO_PAGE)).toBe(false);
    expect(items("591").some((item) => item.command.kind === PALETTE_COMMAND.GO_TO_PAGE)).toBe(false);
  });

  it("leaves out settings when they cannot be opened", () => {
    expect(items("", { canOpenSettings: false }).some((item) => item.command.kind === PALETTE_COMMAND.SETTINGS)).toBe(false);
  });

  it("lists glossary terms matching the query with their translation and paragraph count", () => {
    const terms = [
      { source: "replica", translation: "réplica", paragraphs: 64 },
      { source: "closure", translation: undefined, paragraphs: 9 },
      { source: "log", translation: "registro", paragraphs: 112 },
    ];

    const glossary = items("repl", { terms }).filter((item) => item.group === PALETTE_GROUP.GLOSSARY);
    const kept = items("closure", { terms }).filter((item) => item.group === PALETTE_GROUP.GLOSSARY);
    const byTranslation = items("registro", { terms }).filter((item) => item.group === PALETTE_GROUP.GLOSSARY);

    expect(glossary).toEqual([
      expect.objectContaining({
        label: "replica",
        translation: "réplica",
        hint: m["reader.palette.termParagraphs"]({ count: 64 }),
        command: { kind: PALETTE_COMMAND.GLOSSARY },
      }),
    ]);
    expect(kept[0]).toMatchObject({ translation: m["reader.palette.termKept"](), hint: m["reader.palette.termParagraphs"]({ count: 9 }) });
    expect(byTranslation.map((item) => item.label)).toEqual(["log"]);
  });

  it("counts a term found in a single paragraph in the singular", () => {
    const terms = [{ source: "replica", translation: "réplica", paragraphs: 1 }];
    expect(items("repl", { terms }).find((item) => item.group === PALETTE_GROUP.GLOSSARY)?.hint).toBe(m["reader.palette.termParagraphsOne"]());
  });

  it("offers translating the current chapter now first among the actions while it is not translated", () => {
    const chapter = { number: 5, title: "Replicación", firstSection: 150, lastSection: 170, translated: false };
    const [first] = items("", { chapter }).filter((item) => item.group === PALETTE_GROUP.ACTIONS);
    expect(first).toMatchObject({
      label: m["reader.palette.translateChapter"]({ chapter: 5 }),
      keys: m["reader.keys.translateChapter"](),
      command: { kind: PALETTE_COMMAND.TRANSLATE_CHAPTER },
    });
    expect(items("", { chapter: { ...chapter, translated: true } }).some((item) => item.command.kind === PALETTE_COMMAND.TRANSLATE_CHAPTER)).toBe(false);
    expect(items("").some((item) => item.command.kind === PALETTE_COMMAND.TRANSLATE_CHAPTER)).toBe(false);
  });

  it("shows no glossary terms until something is typed", () => {
    const terms = [{ source: "replica", translation: "réplica", paragraphs: 64 }];
    expect(items("", { terms }).some((item) => item.group === PALETTE_GROUP.GLOSSARY)).toBe(false);
  });

  it("offers opening the glossary when it can be opened", () => {
    expect(items("", { canOpenGlossary: true }).map((item) => item.command)).toContainEqual({ kind: PALETTE_COMMAND.GLOSSARY });
    expect(items("").some((item) => item.command.kind === PALETTE_COMMAND.GLOSSARY)).toBe(false);
  });

  it("offers exporting the book only when the reader can export", () => {
    expect(items("", { canExport: true }).map((item) => item.command)).toContainEqual({ kind: PALETTE_COMMAND.EXPORT });
    expect(items("").some((item) => item.command.kind === PALETTE_COMMAND.EXPORT)).toBe(false);
  });

  it("offers translating the whole book again only when the reader can do it", () => {
    const offered = items("", { canRetranslateDocument: true }).find((item) => item.command.kind === PALETTE_COMMAND.RETRANSLATE_DOCUMENT);
    expect(offered?.label).toBe(m["reader.palette.retranslateDocument"]());
    expect(items("").some((item) => item.command.kind === PALETTE_COMMAND.RETRANSLATE_DOCUMENT)).toBe(false);
  });
});

describe("study entries", () => {
  const HIT = {
    id: "40-original",
    label: "El motor guarda datos",
    hint: "page 3 · original",
    snippet: { before: "El ", matched: "motor", after: " guarda datos", clippedStart: false, clippedEnd: false },
    section: 2,
    paragraphId: "40",
  };

  it("lists the notes panel when notes are available", () => {
    expect(items("", { study: { canOpenNotes: true } }).find((item) => item.command.kind === PALETTE_COMMAND.NOTES)).toMatchObject({
      group: PALETTE_GROUP.ACTIONS,
      label: m["reader.palette.notes"](),
    });
    expect(items("").some((item) => item.command.kind === PALETTE_COMMAND.NOTES)).toBe(false);
  });

  it("offers translating the whole document until it runs, then pausing it", () => {
    const labelOf = (status: PaletteBackground) =>
      items("", { study: { background: status } })
        .filter((item) => item.command.kind === PALETTE_COMMAND.TRANSLATE_ALL || item.command.kind === PALETTE_COMMAND.PAUSE_BACKGROUND)
        .map((item) => item.label);
    expect(labelOf(PALETTE_BACKGROUND.IDLE)).toEqual([m["reader.palette.translateAll"]()]);
    expect(labelOf(PALETTE_BACKGROUND.RUNNING)).toEqual([m["reader.palette.pauseBackground"]()]);
    expect(labelOf(PALETTE_BACKGROUND.PAUSED)).toEqual([m["reader.palette.resumeBackground"]()]);
    expect(labelOf(PALETTE_BACKGROUND.COMPLETED)).toEqual([]);
  });

  it("shows search hits in their own group without filtering them by label", () => {
    const result = items("motr", { study: { searchHits: [HIT] } });
    expect(result.filter((item) => item.group === PALETTE_GROUP.SEARCH)).toEqual([
      {
        id: "search-40-original",
        group: PALETTE_GROUP.SEARCH,
        label: HIT.label,
        hint: HIT.hint,
        snippet: HIT.snippet,
        command: { kind: PALETTE_COMMAND.SEARCH_HIT, section: 2, paragraphId: "40" },
      },
    ]);
  });

  it("shows only search hits in search mode", () => {
    const result = items("", { study: { searchHits: [HIT], searchOnly: true, canOpenNotes: true } });
    expect(result.map((item) => item.group)).toEqual([PALETTE_GROUP.SEARCH]);
  });
});
