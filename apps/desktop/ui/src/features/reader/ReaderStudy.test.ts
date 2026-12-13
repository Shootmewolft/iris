import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { TERM_SCOPE, type GlossaryRow } from "../glossary";
import ReaderView from "./ReaderView.svelte";
import { READING_MODE } from "./reading-mode";
import { BLOCK_KIND, ENGINE_STATUS, PARAGRAPH_STATE, type ReaderParagraph } from "./types";

const FIRST_SOURCE = "Writes are appended to the log.";
const FIRST_TRANSLATION = "Las escrituras se añaden al registro.";
const SECOND_SOURCE = "Reads scan the whole log.";
const SECOND_TRANSLATION = "Mi versión de las lecturas.";

const PARAGRAPHS: readonly ReaderParagraph[] = [
  { id: "1", kind: BLOCK_KIND.TEXT, state: PARAGRAPH_STATE.TRANSLATED, sourceText: FIRST_SOURCE, translatedText: FIRST_TRANSLATION },
  { id: "2", kind: BLOCK_KIND.TEXT, state: PARAGRAPH_STATE.EDITED, sourceText: SECOND_SOURCE, translatedText: SECOND_TRANSLATION },
];

const GLOSSARY: readonly GlossaryRow[] = [
  { id: "document:log", source: "log", translation: "registro", scope: TERM_SCOPE.DOCUMENT, paragraphs: 2, overridden: false },
];

function renderReader() {
  const callbacks = {
    onBack: vi.fn(),
    onPreviousPage: vi.fn(),
    onNextPage: vi.fn(),
    onRetryParagraph: vi.fn(),
    onSaveEdit: vi.fn(async () => true),
    onRetranslateWith: vi.fn(async () => ({ text: "Versión formal." })),
    onRevertEdit: vi.fn(async () => true),
    onAddTerm: vi.fn(async () => true),
    onOpenGlossary: vi.fn(),
  };
  render(ReaderView, {
    documentTitle: "Foundations of Data Systems",
    section: { currentPage: 2, pageCount: 3 },
    paragraphs: PARAGRAPHS,
    sourceLang: "en",
    targetLang: "es",
    engine: { status: ENGINE_STATUS.READY, name: "LM Studio" },
    mode: READING_MODE.READING,
    glossary: GLOSSARY,
    ...callbacks,
  });
  return { user: userEvent.setup(), ...callbacks };
}

describe("ReaderView study tools", () => {
  it("edits the focused paragraph with E and saves through the callback", async () => {
    const { user, onSaveEdit } = renderReader();

    await user.keyboard("j");
    await user.keyboard("e");
    const card = screen.getByRole("region", { name: m["reader.edit.title"]() });
    const editor = within(card).getByLabelText(m["reader.edit.yours"]());
    expect(editor).toHaveValue(FIRST_TRANSLATION);
    await user.clear(editor);
    await user.type(editor, "Otra versión.");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    await user.click(within(card).getByRole("button", { name: m["reader.edit.save"]() }));

    expect(onSaveEdit).toHaveBeenCalledWith("1", "Otra versión.");
    expect(screen.queryByRole("region", { name: m["reader.edit.title"]() })).not.toBeInTheDocument();
  });

  it("does nothing on E without a focused paragraph", async () => {
    const { user } = renderReader();

    await user.keyboard("e");

    expect(screen.queryByRole("region", { name: m["reader.edit.title"]() })).not.toBeInTheDocument();
  });

  it("offers going back to the machine translation for an edited paragraph", async () => {
    const { user, onRevertEdit } = renderReader();

    await user.keyboard("jj");
    await user.keyboard("e");
    await user.click(screen.getByRole("button", { name: m["reader.edit.revert"]() }));

    expect(onRevertEdit).toHaveBeenCalledWith("2");
  });

  it("adds a term to the glossary from an open paragraph", async () => {
    const { user, onAddTerm } = renderReader();

    await user.click(screen.getByText(FIRST_TRANSLATION));
    await user.click(screen.getByRole("button", { name: m["reader.paragraph.addToGlossary"]() }));
    const dialog = screen.getByRole("dialog", { name: m["reader.glossary.addTitle"]() });
    await user.type(within(dialog).getByLabelText(m["glossary.form.source"]()), "append");
    await user.type(within(dialog).getByLabelText(m["glossary.form.translation"]()), "anexar");
    await user.click(within(dialog).getByRole("button", { name: m["glossary.form.add"]() }));

    expect(onAddTerm).toHaveBeenCalledWith({ source: "append", translation: "anexar", keepOriginal: false, scope: TERM_SCOPE.DOCUMENT });
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("shows the page glossary and the engine in the side column", () => {
    renderReader();

    expect(screen.getByRole("heading", { name: m["reader.glossary.onThisPage"]() })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: m["reader.engine.title"]() })).toBeInTheDocument();
    expect(screen.getByText(m["reader.engine.ready"]({ name: "LM Studio" }))).toBeInTheDocument();
  });

  it("toggles the glossary panel on narrower windows", async () => {
    const { user } = renderReader();

    const toggle = screen.getByRole("button", { name: m["reader.bottomBar.glossary"]({ count: GLOSSARY.length }) });
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    await user.click(toggle);

    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(screen.getAllByRole("heading", { name: m["reader.glossary.onThisPage"]() })).toHaveLength(2);
  });
});
