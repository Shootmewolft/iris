import type { DocumentGlossaryDto, GlossaryEntryDto } from "../../shared/ipc";
import { commands } from "../../shared/ipc";
import { GlossaryState } from "./glossary.svelte";
import { TERM_SCOPE, rowIdOf, toGlossaryRow } from "./glossary-mapping";

vi.mock("../../shared/ipc", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../shared/ipc")>();
  return {
    ...actual,
    commands: {
      glossaryList: vi.fn(),
      glossarySaveTerm: vi.fn(),
      glossaryDeleteTerm: vi.fn(),
      glossaryListGlobal: vi.fn(),
      glossarySaveGlobalTerm: vi.fn(),
      glossaryDeleteGlobalTerm: vi.fn(),
    },
  };
});

const DOCUMENT_ID = 4;
const ENTRY: GlossaryEntryDto = { source: "log", rendering: { kind: "translate", text: "registro" }, scope: "document", paragraphs: 3, overridden: false };
const GLOSSARY: DocumentGlossaryDto = { sourceLang: "en", targetLang: "es", entries: [ENTRY] };
const GLOBAL_ENTRY: GlossaryEntryDto = { source: "overfitting", rendering: { kind: "translate", text: "sobreajuste" }, scope: "global", paragraphs: 3, overridden: false };
const GLOBAL_GLOSSARY: DocumentGlossaryDto = { sourceLang: "en", targetLang: "es", entries: [GLOBAL_ENTRY] };
const VALUES = { source: "log", translation: "bitácora", keepOriginal: false, scope: TERM_SCOPE.DOCUMENT };

describe("GlossaryState", () => {
  beforeEach(() => {
    vi.mocked(commands.glossaryList).mockResolvedValue(GLOSSARY);
    vi.mocked(commands.glossarySaveTerm).mockResolvedValue({ requeued: 2 });
    vi.mocked(commands.glossaryDeleteTerm).mockResolvedValue({ requeued: 1 });
    vi.mocked(commands.glossaryListGlobal).mockResolvedValue(GLOBAL_GLOSSARY);
    vi.mocked(commands.glossarySaveGlobalTerm).mockResolvedValue({ requeued: 3 });
    vi.mocked(commands.glossaryDeleteGlobalTerm).mockResolvedValue({ requeued: 0 });
  });

  afterEach(() => vi.clearAllMocks());

  it("loads the rows of the document glossary", async () => {
    const state = new GlossaryState();

    await state.load(DOCUMENT_ID);

    expect(commands.glossaryList).toHaveBeenCalledWith(DOCUMENT_ID);
    expect(state.rows).toEqual(GLOSSARY.entries.map(toGlossaryRow));
    expect(state.failed).toBe(false);
  });

  it("reports a failed load", async () => {
    vi.mocked(commands.glossaryList).mockRejectedValue({ code: "storage" });
    const state = new GlossaryState();

    await state.load(DOCUMENT_ID);

    expect(state.failed).toBe(true);
  });

  it("saves a term, remembers how many paragraphs were requeued and reloads", async () => {
    const state = new GlossaryState();
    const replaced = toGlossaryRow(ENTRY);

    const saved = await state.save(DOCUMENT_ID, VALUES, replaced);

    expect(saved).toBe(true);
    expect(commands.glossarySaveTerm).toHaveBeenCalledWith(DOCUMENT_ID, {
      scope: TERM_SCOPE.DOCUMENT,
      source: "log",
      rendering: { kind: "translate", text: "bitácora" },
      replacing: { scope: TERM_SCOPE.DOCUMENT, source: "log" },
    });
    expect(state.recentChange).toEqual({ rowId: rowIdOf(TERM_SCOPE.DOCUMENT, "log"), requeued: 2 });
    expect(commands.glossaryList).toHaveBeenCalledWith(DOCUMENT_ID);
  });

  it("keeps the rows when saving fails", async () => {
    vi.mocked(commands.glossarySaveTerm).mockRejectedValue({ code: "blankGlossaryTerm" });
    const state = new GlossaryState();

    const saved = await state.save(DOCUMENT_ID, VALUES);

    expect(saved).toBe(false);
    expect(state.saveFailed).toBe(true);
    expect(commands.glossaryList).not.toHaveBeenCalled();
  });

  it("deletes a term by its scope and source", async () => {
    const state = new GlossaryState();
    const row = toGlossaryRow(ENTRY);

    await state.remove(DOCUMENT_ID, row);

    expect(commands.glossaryDeleteTerm).toHaveBeenCalledWith(DOCUMENT_ID, { scope: TERM_SCOPE.DOCUMENT, source: "log" });
    expect(state.recentChange).toBeUndefined();
  });

  it("loads only the global glossary when no book is open", async () => {
    const state = new GlossaryState();

    await state.load(null);

    expect(commands.glossaryListGlobal).toHaveBeenCalled();
    expect(commands.glossaryList).not.toHaveBeenCalled();
    expect(state.rows).toEqual([toGlossaryRow(GLOBAL_ENTRY)]);
  });

  it("saves a global term without a book and remembers the changed row", async () => {
    const state = new GlossaryState();

    const saved = await state.save(null, { ...VALUES, scope: TERM_SCOPE.GLOBAL });

    expect(saved).toBe(true);
    expect(commands.glossarySaveGlobalTerm).toHaveBeenCalledWith({
      scope: TERM_SCOPE.GLOBAL,
      source: "log",
      rendering: { kind: "translate", text: "bitácora" },
      replacing: null,
    });
    expect(commands.glossarySaveTerm).not.toHaveBeenCalled();
    expect(state.recentChange).toEqual({ rowId: rowIdOf(TERM_SCOPE.GLOBAL, "log"), requeued: 3 });
    expect(commands.glossaryListGlobal).toHaveBeenCalled();
  });

  it("deletes a global term without a book by its source", async () => {
    const state = new GlossaryState();

    const removed = await state.remove(null, toGlossaryRow(GLOBAL_ENTRY));

    expect(removed).toBe(true);
    expect(commands.glossaryDeleteGlobalTerm).toHaveBeenCalledWith("overfitting");
    expect(commands.glossaryDeleteTerm).not.toHaveBeenCalled();
    expect(commands.glossaryListGlobal).toHaveBeenCalled();
  });
});
