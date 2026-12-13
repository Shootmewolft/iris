import type { DocumentOverviewDto, PageImageDto, SectionDto } from "../../shared/ipc";
import { commands, events } from "../../shared/ipc";
import { MAX_CACHED_PAGE_IMAGES, PAGE_IMAGE_STATUS } from "./page-image";
import { OVERVIEW_REFRESH_MS, ReaderSession, ReaderState } from "./reader.svelte";
import { EDIT_FAILURE } from "./edit-paragraph";
import { READING_MODE } from "./reading-mode";

type Listener = (event: { payload: unknown }) => void;
const listeners = new Map<string, Listener>();

function listenerFor(name: string) {
  return {
    listen: vi.fn(async (callback: Listener) => {
      listeners.set(name, callback);
      return () => listeners.delete(name);
    }),
  };
}

vi.mock("../../shared/ipc", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../shared/ipc")>();
  return {
    ...actual,
    commands: {
      sectionGet: vi.fn(),
      sectionRender: vi.fn(),
      sectionRegions: vi.fn(),
      documentOverview: vi.fn(),
      documentUnlock: vi.fn(),
      blockRetranslate: vi.fn(),
      blockEdit: vi.fn(),
      blockRevertEdit: vi.fn(),
      blockRetranslateWithInstruction: vi.fn(),
      glossaryPage: vi.fn(),
      glossaryList: vi.fn(),
      glossarySaveTerm: vi.fn(),
      chapterTranslate: vi.fn(),
    },
    events: {
      translationQueued: listenerFor("queued"),
      translationStarted: listenerFor("started"),
      translationDone: listenerFor("done"),
      translationFailed: listenerFor("failed"),
    },
  };
});

const DOCUMENT_ID = 1;
const IMAGE: PageImageDto = { dataUrl: "data:image/png;base64,AAAA", widthPx: 512, heightPx: 724 };
const SECTION: SectionDto = {
  document: {
    id: DOCUMENT_ID,
    title: "Foundations",
    fileName: "foundations.pdf",
    sectionCount: 3,
    lastSection: 0,
    sourceLang: "en",
    targetLang: "es",
    openedAt: 0,
    hasPages: true,
  },
  section: 0,
  blocks: [],
  ocrFlagBelow: 0.7,
};
const OVERVIEW: DocumentOverviewDto = {
  documentId: DOCUMENT_ID,
  sections: [{ section: 0, headings: [], progress: { kind: "known", translated: 0, translatable: 2 } }],
};

function emitDone(documentId: number) {
  listeners.get("done")?.({
    payload: { documentId, blockId: 7, display: { kind: "translated", text: "Hola.", engine: "x" }, provenance: null },
  });
}

beforeEach(() => {
  vi.mocked(commands.sectionRender).mockReset();
  vi.mocked(commands.sectionRegions).mockReset().mockResolvedValue([]);
  vi.mocked(commands.documentOverview).mockReset().mockResolvedValue(OVERVIEW);
  vi.mocked(commands.sectionGet).mockReset().mockResolvedValue(SECTION);
});

afterEach(() => {
  vi.useRealTimers();
});

describe("ReaderState reading mode", () => {
  it("starts in reading mode and keeps the chosen mode for the rest of the session", () => {
    const session = new ReaderSession();
    const first = new ReaderState(session);
    expect(first.mode).toBe(READING_MODE.READING);

    first.setMode(READING_MODE.DUAL);

    expect(new ReaderState(session).mode).toBe(READING_MODE.DUAL);
  });

  it("toggles dual mode", () => {
    const reader = new ReaderState(new ReaderSession());
    reader.toggleDual();
    expect(reader.mode).toBe(READING_MODE.DUAL);
    reader.toggleDual();
    expect(reader.mode).toBe(READING_MODE.READING);
  });
});

describe("ReaderState page images", () => {
  it("shows a loading state while the page renders", () => {
    vi.mocked(commands.sectionRender).mockReturnValue(new Promise(() => {}));
    const reader = new ReaderState(new ReaderSession());

    void reader.loadPageImage(DOCUMENT_ID, 0, 512);

    expect(reader.pageImage(DOCUMENT_ID, 0, 512)).toEqual({ status: PAGE_IMAGE_STATUS.LOADING });
  });

  it("renders a page once per document, section and width bucket", async () => {
    vi.mocked(commands.sectionRender).mockResolvedValue(IMAGE);
    const reader = new ReaderState(new ReaderSession());

    await reader.loadPageImage(DOCUMENT_ID, 0, 512);
    await reader.loadPageImage(DOCUMENT_ID, 0, 512);

    expect(commands.sectionRender).toHaveBeenCalledExactlyOnceWith(DOCUMENT_ID, 0, 512);
    expect(reader.pageImage(DOCUMENT_ID, 0, 512)).toEqual({ status: PAGE_IMAGE_STATUS.READY, ...IMAGE, regions: [] });

    await reader.loadPageImage(DOCUMENT_ID, 0, 768);

    expect(commands.sectionRender).toHaveBeenLastCalledWith(DOCUMENT_ID, 0, 768);
  });

  it("keeps where each paragraph sits on the rendered page", async () => {
    vi.mocked(commands.sectionRender).mockResolvedValue(IMAGE);
    vi.mocked(commands.sectionRegions).mockResolvedValue([{ blockId: 7, x: 0.25, y: 0.5, width: 0.5, height: 0.125 }]);
    const reader = new ReaderState(new ReaderSession());

    await reader.loadPageImage(DOCUMENT_ID, 0, 512);

    expect(commands.sectionRegions).toHaveBeenCalledExactlyOnceWith(DOCUMENT_ID, 0);
    expect(reader.pageImage(DOCUMENT_ID, 0, 512)).toEqual({
      status: PAGE_IMAGE_STATUS.READY,
      ...IMAGE,
      regions: [{ paragraphId: "7", x: 0.25, y: 0.5, width: 0.5, height: 0.125 }],
    });
  });

  it("still shows the page when its paragraph positions cannot be read", async () => {
    vi.mocked(commands.sectionRender).mockResolvedValue(IMAGE);
    vi.mocked(commands.sectionRegions).mockRejectedValue({ code: "storage" });
    const reader = new ReaderState(new ReaderSession());

    await reader.loadPageImage(DOCUMENT_ID, 0, 512);

    expect(reader.pageImage(DOCUMENT_ID, 0, 512)).toEqual({ status: PAGE_IMAGE_STATUS.READY, ...IMAGE, regions: [] });
  });

  it("reports a failed render and renders again when asked", async () => {
    vi.mocked(commands.sectionRender).mockRejectedValueOnce({ code: "storage" }).mockResolvedValueOnce(IMAGE);
    const reader = new ReaderState(new ReaderSession());

    await reader.loadPageImage(DOCUMENT_ID, 0, 512);
    expect(reader.pageImage(DOCUMENT_ID, 0, 512)).toEqual({ status: PAGE_IMAGE_STATUS.FAILED });

    await reader.loadPageImage(DOCUMENT_ID, 0, 512);
    expect(reader.pageImage(DOCUMENT_ID, 0, 512)?.status).toBe(PAGE_IMAGE_STATUS.READY);
  });

  it("forgets the oldest pages beyond the cache size", async () => {
    vi.mocked(commands.sectionRender).mockResolvedValue(IMAGE);
    const reader = new ReaderState(new ReaderSession());

    for (let section = 0; section <= MAX_CACHED_PAGE_IMAGES; section += 1) {
      await reader.loadPageImage(DOCUMENT_ID, section, 512);
    }

    expect(reader.pageImage(DOCUMENT_ID, 0, 512)).toBeUndefined();
    expect(reader.pageImage(DOCUMENT_ID, MAX_CACHED_PAGE_IMAGES, 512)?.status).toBe(PAGE_IMAGE_STATUS.READY);
  });
});

describe("ReaderState overview", () => {
  it("loads the document overview when a section opens", async () => {
    const reader = new ReaderState(new ReaderSession());

    await reader.open(DOCUMENT_ID, 0);

    expect(commands.documentOverview).toHaveBeenCalledWith(DOCUMENT_ID);
    expect(reader.overview).toEqual(OVERVIEW);
  });

  it("refreshes the overview at most once per interval while translations finish", async () => {
    vi.useFakeTimers();
    const reader = new ReaderState(new ReaderSession());
    await reader.listen();
    await reader.open(DOCUMENT_ID, 0);
    vi.mocked(commands.documentOverview).mockClear();

    emitDone(DOCUMENT_ID);
    emitDone(DOCUMENT_ID);
    emitDone(DOCUMENT_ID + 1);
    await vi.advanceTimersByTimeAsync(OVERVIEW_REFRESH_MS);

    expect(commands.documentOverview).toHaveBeenCalledExactlyOnceWith(DOCUMENT_ID);
    reader.stop();
  });
});

const BLOCK = {
  id: 7,
  order: 0,
  kind: "paragraph",
  source: "Writes are appended.",
  display: { kind: "translated", text: "Las escrituras se añaden.", engine: "x" },
  state: "done",
  failure: null,
  provenance: null,
  editedAt: null,
  ocrConfidence: null,
} as const satisfies SectionDto["blocks"][number];
const WITH_BLOCK: SectionDto = { ...SECTION, blocks: [BLOCK] };
const EDITED = { ...BLOCK, display: { kind: "edited", text: "Mía." } } as const satisfies SectionDto["blocks"][number];
const ENTRY = { source: "log", rendering: { kind: "translate", text: "registro" }, scope: "document", paragraphs: 1, overridden: false } as const;

describe("ReaderState OCR confidence", () => {
  it("flags paragraphs recognized below the section's OCR threshold", async () => {
    vi.mocked(commands.sectionGet).mockResolvedValue({
      ...SECTION,
      ocrFlagBelow: 0.85,
      blocks: [
        { ...BLOCK, ocrConfidence: 0.8 },
        { ...BLOCK, id: 8, ocrConfidence: 0.9 },
      ],
    });
    const reader = new ReaderState(new ReaderSession());

    await reader.open(DOCUMENT_ID, 0);

    expect(reader.paragraphs.map((paragraph) => paragraph.lowOcrConfidence)).toEqual([0.8, undefined]);
  });
});

describe("ReaderState chapter translation", () => {
  it("asks to translate every page of the chapter now and refreshes the overview", async () => {
    vi.mocked(commands.chapterTranslate).mockReset().mockResolvedValue(4);
    const reader = new ReaderState(new ReaderSession());
    await reader.open(DOCUMENT_ID, 0);
    vi.mocked(commands.documentOverview).mockClear();

    await reader.translateChapter({ number: 3, title: "Almacenamiento", firstSection: 1, lastSection: 2, translated: false });

    expect(commands.chapterTranslate).toHaveBeenCalledExactlyOnceWith(DOCUMENT_ID, 1, 2);
    expect(commands.documentOverview).toHaveBeenCalledExactlyOnceWith(DOCUMENT_ID);
  });

  it("does nothing before a section is open", async () => {
    vi.mocked(commands.chapterTranslate).mockReset();
    const reader = new ReaderState(new ReaderSession());

    await reader.translateChapter({ number: 3, title: "Almacenamiento", firstSection: 1, lastSection: 2, translated: false });

    expect(commands.chapterTranslate).not.toHaveBeenCalled();
  });
});

describe("ReaderState study tools", () => {
  beforeEach(() => {
    vi.mocked(commands.sectionGet).mockResolvedValue(WITH_BLOCK);
    vi.mocked(commands.glossaryPage).mockReset().mockResolvedValue([ENTRY]);
    vi.mocked(commands.glossaryList).mockReset().mockResolvedValue({ sourceLang: "en", targetLang: "es", entries: [ENTRY] });
  });

  it("saves an edit and shows the edited paragraph", async () => {
    vi.mocked(commands.blockEdit).mockResolvedValue(EDITED);
    const reader = new ReaderState(new ReaderSession());
    await reader.open(DOCUMENT_ID, 0);

    const saved = await reader.saveEdit("7", "Mía.");

    expect(saved).toBe(true);
    expect(commands.blockEdit).toHaveBeenCalledWith(DOCUMENT_ID, 0, 7, "Mía.");
    expect(reader.paragraphs[0]).toMatchObject({ state: "edited", translatedText: "Mía." });
  });

  it("reports a failed edit", async () => {
    vi.mocked(commands.blockEdit).mockRejectedValue({ code: "emptyEdit" });
    const reader = new ReaderState(new ReaderSession());
    await reader.open(DOCUMENT_ID, 0);

    expect(await reader.saveEdit("7", "")).toBe(false);
  });

  it("reverts an edit to the machine translation", async () => {
    vi.mocked(commands.sectionGet).mockResolvedValue({ ...SECTION, blocks: [EDITED] });
    vi.mocked(commands.blockRevertEdit).mockResolvedValue(BLOCK);
    const reader = new ReaderState(new ReaderSession());
    await reader.open(DOCUMENT_ID, 0);

    expect(await reader.revertEdit("7")).toBe(true);

    expect(commands.blockRevertEdit).toHaveBeenCalledWith(DOCUMENT_ID, 0, 7);
    expect(reader.paragraphs[0]).toMatchObject({ state: "translated", translatedText: "Las escrituras se añaden." });
  });

  it("asks for an instructed version and maps failures", async () => {
    vi.mocked(commands.blockRetranslateWithInstruction)
      .mockResolvedValueOnce({ text: "Formal.", engine: "x" })
      .mockRejectedValueOnce({ code: "engineUnreachable" })
      .mockRejectedValueOnce({ code: "retranslationFailed" });
    const reader = new ReaderState(new ReaderSession());
    await reader.open(DOCUMENT_ID, 0);

    expect(await reader.retranslateWith("7", "more formal")).toEqual({ text: "Formal." });
    expect(await reader.retranslateWith("7", "more formal")).toEqual({ failure: EDIT_FAILURE.ENGINE });
    expect(await reader.retranslateWith("7", "more formal")).toEqual({ failure: EDIT_FAILURE.OUTPUT });
    expect(commands.blockRetranslateWithInstruction).toHaveBeenCalledWith(DOCUMENT_ID, 0, 7, "more formal");
  });

  it("loads the page glossary and the terms of the document", async () => {
    const reader = new ReaderState(new ReaderSession());

    await reader.loadGlossary(DOCUMENT_ID, 0);

    expect(commands.glossaryPage).toHaveBeenCalledWith(DOCUMENT_ID, 0);
    expect(reader.pageGlossary.map((row) => row.source)).toEqual(["log"]);
    expect(reader.glossaryTerms).toEqual([{ source: "log", translation: "registro", paragraphs: 1 }]);
  });

  it("adds a term and rereads the page so stale paragraphs show up", async () => {
    vi.mocked(commands.glossarySaveTerm).mockResolvedValue({ requeued: 1 });
    const reader = new ReaderState(new ReaderSession());
    await reader.open(DOCUMENT_ID, 0);
    vi.mocked(commands.sectionGet).mockClear();

    const added = await reader.addTerm({ source: "log", translation: "registro", keepOriginal: false, scope: "document" });

    expect(added).toBe(true);
    expect(commands.glossarySaveTerm).toHaveBeenCalledWith(DOCUMENT_ID, {
      scope: "document",
      source: "log",
      rendering: { kind: "translate", text: "registro" },
      replacing: null,
    });
    expect(commands.sectionGet).toHaveBeenCalledWith(DOCUMENT_ID, 0);
    expect(commands.glossaryPage).toHaveBeenCalledWith(DOCUMENT_ID, 0);
  });
});
