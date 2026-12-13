import { chooseExportDestination, commands, events } from "../../shared/ipc";
import { EXPORT_LAYOUT, EXPORT_TARGET, MISSING_POLICY, type ExportLayout, type ExportRangeDto, type ExportTarget, type MissingPolicy } from "./export-options";
import { EXPORT_PHASE, ExportState, exportStateFor, type ExportChoices } from "./export.svelte";

vi.mock("../../shared/ipc", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../shared/ipc")>();
  return {
    ...actual,
    chooseExportDestination: vi.fn(),
    commands: { documentExport: vi.fn(), documentSaveTranslated: vi.fn(), documentOverview: vi.fn(), backgroundStart: vi.fn() },
    events: { backgroundTranslationProgressed: { listen: vi.fn() } },
  };
});

type ProgressListener = (event: { payload: { documentId: number; status: "running" | "paused" | "completed"; translated: number; total: number } }) => void;

let progressListener: ProgressListener | undefined;
const unlisten = vi.fn();

const PDF = { id: 3, fileName: "ddia.pdf", targetLang: "es" };
const DOCX = { id: 4, fileName: "notes.docx", targetLang: "es" };
const SUMMARY = { blocks: 120, untranslated: 7 };
const WHOLE_BOOK: ExportRangeDto = { kind: "wholeBook" };
const UNKNOWN = { kind: "unknown" } as const;
const TRANSLATED = { kind: "known", translated: 2, translatable: 2 } as const;

function choices(target: ExportTarget, layout: ExportLayout, missing: MissingPolicy = MISSING_POLICY.KEEP_ORIGINAL): ExportChoices {
  return { target, layout, range: WHOLE_BOOK, includeNotes: false, missing };
}

async function loaded(progress: (typeof UNKNOWN | typeof TRANSLATED)[]): Promise<ExportState> {
  vi.mocked(commands.documentOverview).mockResolvedValue({
    documentId: PDF.id,
    sections: progress.map((value, index) => ({ section: index, headings: [], progress: value })),
  });
  const state = new ExportState();
  await state.load(PDF.id);
  return state;
}

describe("exportStateFor", () => {
  it("keeps one export per book while the app runs", () => {
    expect(exportStateFor(21)).toBe(exportStateFor(21));
    expect(exportStateFor(21)).not.toBe(exportStateFor(22));
  });
});

describe("ExportState", () => {
  beforeEach(() => {
    vi.mocked(chooseExportDestination).mockReset();
    vi.mocked(commands.documentExport).mockReset();
    vi.mocked(commands.documentSaveTranslated).mockReset();
    vi.mocked(commands.documentOverview).mockReset();
    vi.mocked(commands.backgroundStart).mockReset();
    unlisten.mockReset();
    progressListener = undefined;
    vi.mocked(events.backgroundTranslationProgressed.listen).mockReset().mockImplementation(async (listener) => {
      progressListener = listener as unknown as ProgressListener;
      return unlisten;
    });
  });

  it("exports the book to the chosen file and reports the untranslated count", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/home/ana/ddia.es.epub");
    vi.mocked(commands.documentExport).mockResolvedValue(SUMMARY);
    const state = new ExportState();
    await state.run(PDF, { ...choices(EXPORT_TARGET.EPUB, EXPORT_LAYOUT.BILINGUAL), range: { kind: "sections", first: 2, last: 5 }, includeNotes: true, missing: MISSING_POLICY.OMIT });
    expect(chooseExportDestination).toHaveBeenCalledWith("ddia.es.epub", "epub");
    expect(commands.documentExport).toHaveBeenCalledWith(
      3,
      { format: "epub", layout: "bilingual", range: { kind: "sections", first: 2, last: 5 }, includeNotes: true, missing: "omit" },
      "/home/ana/ddia.es.epub",
    );
    expect(state.phase).toBe(EXPORT_PHASE.DONE);
    expect(state.summary).toEqual(SUMMARY);
    expect(state.path).toBe("/home/ana/ddia.es.epub");
  });

  it("saves a translated copy in the same format", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/home/ana/notes.es.docx");
    vi.mocked(commands.documentSaveTranslated).mockResolvedValue(SUMMARY);
    const state = new ExportState();
    await state.run(DOCX, choices(EXPORT_TARGET.SAME_FORMAT, EXPORT_LAYOUT.TRANSLATION_ONLY));
    expect(chooseExportDestination).toHaveBeenCalledWith("notes.es.docx", "docx");
    expect(commands.documentSaveTranslated).toHaveBeenCalledWith(4, "/home/ana/notes.es.docx");
    expect(commands.documentExport).not.toHaveBeenCalled();
    expect(state.phase).toBe(EXPORT_PHASE.DONE);
  });

  it("stays on the options when the save dialog is cancelled", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue(null);
    const state = new ExportState();
    await state.run(PDF, choices(EXPORT_TARGET.PDF, EXPORT_LAYOUT.TRANSLATION_ONLY));
    expect(state.phase).toBe(EXPORT_PHASE.CHOOSING);
    expect(commands.documentExport).not.toHaveBeenCalled();
  });

  it("keeps the error code when the export fails", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/tmp/x.md");
    vi.mocked(commands.documentExport).mockRejectedValue({ code: "exportFailed" });
    const state = new ExportState();
    await state.run(PDF, choices(EXPORT_TARGET.MARKDOWN, EXPORT_LAYOUT.TRANSLATION_ONLY));
    expect(state.phase).toBe(EXPORT_PHASE.FAILED);
    expect(state.failure).toBe("exportFailed");
  });

  it("reads which pages are still untranslated", async () => {
    const state = await loaded([TRANSLATED, UNKNOWN]);
    expect(commands.documentOverview).toHaveBeenCalledWith(3);
    expect(state.missingPages(WHOLE_BOOK)).toBe(1);
  });

  it("translates the missing pages in the background and exports once they are done", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/x.epub");
    vi.mocked(commands.backgroundStart).mockResolvedValue({ documentId: 3, status: "running", translated: 1, total: 2 });
    vi.mocked(commands.documentExport).mockResolvedValue(SUMMARY);
    const state = await loaded([TRANSLATED, UNKNOWN]);

    await state.run(PDF, choices(EXPORT_TARGET.EPUB, EXPORT_LAYOUT.TRANSLATION_ONLY, MISSING_POLICY.TRANSLATE_FIRST));

    expect(commands.backgroundStart).toHaveBeenCalledWith(3);
    expect(commands.documentExport).not.toHaveBeenCalled();
    expect(state.phase).toBe(EXPORT_PHASE.QUEUED);
    expect(state.progress).toEqual({ translated: 1, total: 2 });

    progressListener?.({ payload: { documentId: 9, status: "completed", translated: 5, total: 5 } });
    progressListener?.({ payload: { documentId: 3, status: "running", translated: 2, total: 3 } });
    expect(state.progress).toEqual({ translated: 2, total: 3 });
    expect(commands.documentExport).not.toHaveBeenCalled();

    progressListener?.({ payload: { documentId: 3, status: "completed", translated: 3, total: 3 } });
    await vi.waitFor(() => expect(state.phase).toBe(EXPORT_PHASE.DONE));

    expect(commands.documentExport).toHaveBeenCalledExactlyOnceWith(
      3,
      { format: "epub", layout: "translationOnly", range: WHOLE_BOOK, includeNotes: false, missing: "keepOriginalMarked" },
      "/x.epub",
    );
    expect(state.path).toBe("/x.epub");
    expect(unlisten).toHaveBeenCalledOnce();
  });

  it("exports at once when the background translation was already complete", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/x.epub");
    vi.mocked(commands.backgroundStart).mockResolvedValue({ documentId: 3, status: "completed", translated: 2, total: 2 });
    vi.mocked(commands.documentExport).mockResolvedValue(SUMMARY);
    const state = await loaded([UNKNOWN]);

    await state.run(PDF, choices(EXPORT_TARGET.EPUB, EXPORT_LAYOUT.TRANSLATION_ONLY, MISSING_POLICY.TRANSLATE_FIRST));

    expect(commands.documentExport).toHaveBeenCalledOnce();
    expect(state.phase).toBe(EXPORT_PHASE.DONE);
  });

  it("does not start translating when the save dialog is cancelled", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue(null);
    const state = await loaded([UNKNOWN]);

    await state.run(PDF, choices(EXPORT_TARGET.EPUB, EXPORT_LAYOUT.TRANSLATION_ONLY, MISSING_POLICY.TRANSLATE_FIRST));

    expect(commands.backgroundStart).not.toHaveBeenCalled();
    expect(state.phase).toBe(EXPORT_PHASE.CHOOSING);
  });

  it("exports right away when asked to translate first but nothing is missing", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/x.epub");
    vi.mocked(commands.documentExport).mockResolvedValue(SUMMARY);
    const state = await loaded([TRANSLATED]);
    await state.run(PDF, choices(EXPORT_TARGET.EPUB, EXPORT_LAYOUT.TRANSLATION_ONLY, MISSING_POLICY.TRANSLATE_FIRST));
    expect(commands.backgroundStart).not.toHaveBeenCalled();
    expect(commands.documentExport).toHaveBeenCalledWith(
      3,
      { format: "epub", layout: "translationOnly", range: WHOLE_BOOK, includeNotes: false, missing: "keepOriginalMarked" },
      "/x.epub",
    );
    expect(state.phase).toBe(EXPORT_PHASE.DONE);
  });

  it("keeps the error code when the background translation cannot start", async () => {
    vi.mocked(chooseExportDestination).mockResolvedValue("/x.epub");
    vi.mocked(commands.backgroundStart).mockRejectedValue({ code: "storage" });
    const state = await loaded([UNKNOWN]);
    await state.run(PDF, choices(EXPORT_TARGET.EPUB, EXPORT_LAYOUT.TRANSLATION_ONLY, MISSING_POLICY.TRANSLATE_FIRST));
    expect(state.phase).toBe(EXPORT_PHASE.FAILED);
    expect(state.failure).toBe("storage");
  });
});
