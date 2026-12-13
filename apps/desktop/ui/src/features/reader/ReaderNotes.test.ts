import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { BACKGROUND_STATUS } from "../library/background";
import { HIGHLIGHT_COLOR, type ParagraphNotes } from "../notes";
import { PALETTE_BACKGROUND, PALETTE_COMMAND, type PaletteSearchHit } from "./command-palette";
import Paragraph from "./Paragraph.svelte";
import ReaderView from "./ReaderView.svelte";
import { READING_MODE } from "./reading-mode";
import type { ReaderStudy } from "./study";
import { BLOCK_KIND, ENGINE_STATUS, PARAGRAPH_STATE, type ReaderParagraph } from "./types";

const SOURCE = "The engine stores data.";
const TRANSLATION = "El motor guarda datos.";
const PARAGRAPH: ReaderParagraph = { id: "40", kind: BLOCK_KIND.TEXT, state: PARAGRAPH_STATE.TRANSLATED, sourceText: SOURCE, translatedText: TRANSLATION };
const NOTES: ParagraphNotes = {
  translation: [{ id: 1, start: 3, end: 8, color: HIGHLIGHT_COLOR.AMBER, note: "clave" }],
  original: [],
  notes: [{ id: 2, text: "repasar" }],
};
const HIT: PaletteSearchHit = {
  id: "40-translation",
  label: TRANSLATION,
  hint: "page 3 · translation",
  snippet: { before: "El ", matched: "motor", after: " guarda datos.", clippedStart: false, clippedEnd: false },
  section: 2,
  paragraphId: "40",
};
const NOTICE = "Pages not yet read are not indexed.";

function study(overrides: Partial<ReaderStudy> = {}): ReaderStudy {
  return {
    palette: { canOpenNotes: true, background: PALETTE_BACKGROUND.IDLE, searchHits: [HIT], searchNotice: NOTICE },
    notes: new Map([[PARAGRAPH.id, NOTES]]),
    onNote: vi.fn(),
    onOpenNote: vi.fn(),
    onCommand: vi.fn(),
    ...overrides,
  };
}

function renderReader(readerStudy: ReaderStudy) {
  render(ReaderView, {
    documentTitle: "Data",
    section: { currentPage: 3, pageCount: 9 },
    paragraphs: [PARAGRAPH],
    sourceLang: "en",
    targetLang: "es",
    engine: { status: ENGINE_STATUS.READY, name: "LM Studio" },
    mode: READING_MODE.READING,
    onBack: vi.fn(),
    onPreviousPage: vi.fn(),
    onNextPage: vi.fn(),
    onRetryParagraph: vi.fn(),
    study: readerStudy,
  });
  return userEvent.setup();
}

describe("Paragraph highlights and notes", () => {
  it("marks highlighted text with an underline and its note, not only a color", () => {
    render(Paragraph, { paragraph: PARAGRAPH, sourceLang: "en", targetLang: "es", onRetry: vi.fn(), notes: NOTES });

    const mark = screen.getByText("motor");
    expect(mark.tagName).toBe("MARK");
    expect(mark).toHaveClass("underline");
    expect(mark).toHaveAttribute("title", m["notes.mark.noted"]({ note: "clave" }));
  });

  it("lists paragraph notes as buttons that open the note", async () => {
    const onOpenNote = vi.fn();
    render(Paragraph, { paragraph: PARAGRAPH, sourceLang: "en", targetLang: "es", onRetry: vi.fn(), notes: NOTES, onOpenNote });

    await userEvent.click(screen.getByRole("button", { name: m["notes.paragraph.editLabel"]({ note: "repasar" }) }));

    expect(onOpenNote).toHaveBeenCalledWith(2);
  });

  it("offers a note action next to the original that sends no selection when nothing is selected", async () => {
    const onNote = vi.fn();
    render(Paragraph, { paragraph: PARAGRAPH, sourceLang: "en", targetLang: "es", onRetry: vi.fn(), originalOpen: true, onNote });

    const actions = screen.getByRole("group", { name: m["reader.paragraph.actions"]() });
    await userEvent.click(within(actions).getByRole("button", { name: m["reader.paragraph.note"]() }));

    expect(onNote).toHaveBeenCalledWith(PARAGRAPH.id, undefined);
  });
});

describe("Reader search and study commands", () => {
  it("opens the search with Ctrl+F showing only hits, the snippet and the not-indexed notice", async () => {
    const user = renderReader(study());

    await user.keyboard("{Control>}f{/Control}");

    const input = screen.getByRole("combobox", { name: m["reader.palette.searchInput"]() });
    expect(input).toHaveFocus();
    expect(within(screen.getByRole("dialog")).getByRole("status")).toHaveTextContent(NOTICE);
    const option = screen.getByRole("option");
    expect(within(option).getByText("motor").tagName).toBe("MARK");
    expect(option).toHaveTextContent(HIT.hint);
  });

  it("jumps to the hit paragraph with Enter", async () => {
    const readerStudy = study();
    const user = renderReader(readerStudy);

    await user.keyboard("{Control>}f{/Control}");
    await user.keyboard("{Enter}");

    expect(readerStudy.onCommand).toHaveBeenCalledWith({ kind: PALETTE_COMMAND.SEARCH_HIT, section: 2, paragraphId: "40" });
  });

  it("opens the notes panel and translates the whole document from the command palette", async () => {
    const readerStudy = study();
    const user = renderReader(readerStudy);

    await user.keyboard("{Control>}k{/Control}");
    await user.click(screen.getByRole("option", { name: m["reader.palette.notes"]() }));
    await user.keyboard("{Control>}k{/Control}");
    await user.click(screen.getByRole("option", { name: m["reader.palette.translateAll"]() }));

    expect(readerStudy.onCommand).toHaveBeenNthCalledWith(1, { kind: PALETTE_COMMAND.NOTES });
    expect(readerStudy.onCommand).toHaveBeenNthCalledWith(2, { kind: PALETTE_COMMAND.TRANSLATE_ALL });
  });

  it("opens a paragraph note on the focused paragraph with N", async () => {
    const readerStudy = study();
    const user = renderReader(readerStudy);

    await user.keyboard("j");
    await user.keyboard("n");

    expect(readerStudy.onNote).toHaveBeenCalledWith(PARAGRAPH.id, undefined);
  });

  it("keeps the whole-document progress out of the reading column", () => {
    renderReader(study({ background: { status: BACKGROUND_STATUS.RUNNING, translated: 3, total: 10 } }));

    expect(screen.queryByRole("progressbar")).not.toBeInTheDocument();
  });
});
