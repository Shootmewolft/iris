import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { formatSeconds, m } from "../../shared/i18n";
import { formatPercent, formatRelativeDay } from "../../shared/i18n/format";
import Paragraph from "./Paragraph.svelte";
import { BLOCK_KIND, PARAGRAPH_FAILURE, PARAGRAPH_STATE, type ReaderParagraph } from "./types";

const SOURCE_LANG = "en";
const TARGET_LANG = "es";
const SOURCE_TEXT = "An index is an additional structure derived from the primary data.";
const TRANSLATED_TEXT = "Un índice es una estructura adicional derivada de los datos primarios.";

function paragraph(overrides: Partial<ReaderParagraph> = {}): ReaderParagraph {
  return {
    id: "block-7",
    kind: BLOCK_KIND.TEXT,
    state: PARAGRAPH_STATE.TRANSLATED,
    sourceText: SOURCE_TEXT,
    translatedText: TRANSLATED_TEXT,
    ...overrides,
  };
}

function renderParagraph(block: ReaderParagraph, onRetry = vi.fn(), developerMode = false) {
  render(Paragraph, { paragraph: block, sourceLang: SOURCE_LANG, targetLang: TARGET_LANG, onRetry, developerMode });
  return { onRetry };
}

const PROVENANCE = { engine: "sidecar:Hy-MT2-1.8B-Q4_K_M", promptVersion: 1, durationMs: 4_250 };

describe("Paragraph", () => {
  it("asks to check a paragraph recognized with low confidence against the page image", () => {
    renderParagraph(paragraph({ lowOcrConfidence: 0.42 }));
    const message = m["reader.paragraph.ocrCheck"]({ confidence: formatPercent(0.42) });

    expect(screen.getByRole("note")).toHaveTextContent(message);
    expect(screen.getByRole("group")).toHaveAccessibleDescription(message);
  });

  it("shows no OCR note for a paragraph read with enough confidence", () => {
    renderParagraph(paragraph());

    expect(screen.queryByRole("note")).not.toBeInTheDocument();
    expect(screen.getByRole("group")).not.toHaveAccessibleDescription();
  });

  it("shows the translation in the target language when translated", () => {
    renderParagraph(paragraph());

    expect(screen.getByText(TRANSLATED_TEXT)).toHaveAttribute("lang", TARGET_LANG);
    expect(screen.queryByText(SOURCE_TEXT)).not.toBeInTheDocument();
  });

  it("shows the source text in the source language while queued", () => {
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.QUEUED, translatedText: undefined }));

    expect(screen.getByText(SOURCE_TEXT)).toHaveAttribute("lang", SOURCE_LANG);
    expect(screen.queryByText(TRANSLATED_TEXT)).not.toBeInTheDocument();
  });

  it("shows the source text while translating even if an old translation exists", () => {
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.TRANSLATING }));

    expect(screen.getByText(SOURCE_TEXT)).toHaveAttribute("lang", SOURCE_LANG);
    expect(screen.queryByText(TRANSLATED_TEXT)).not.toBeInTheDocument();
  });

  it("toggles the original below the translation on click", async () => {
    const user = userEvent.setup();
    renderParagraph(paragraph());
    const toggle = screen.getByRole("button", { name: TRANSLATED_TEXT });

    await user.click(toggle);

    expect(toggle).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByText(SOURCE_TEXT)).toHaveAttribute("lang", SOURCE_LANG);

    await user.click(toggle);

    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByText(SOURCE_TEXT)).not.toBeInTheDocument();
  });

  it("toggles the original from the keyboard", async () => {
    const user = userEvent.setup();
    renderParagraph(paragraph());

    await user.tab();
    await user.keyboard("{Enter}");

    expect(screen.getByText(SOURCE_TEXT)).toBeInTheDocument();
  });

  it("marks an edited translation as edited by the user", () => {
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.EDITED }));

    expect(screen.getByText(TRANSLATED_TEXT)).toBeInTheDocument();
    expect(screen.getByText(m["reader.paragraph.editedNote"]())).toBeInTheDocument();
  });

  it("says when the user edited the translation", () => {
    const editedAt = Math.floor(Date.now() / 1_000);
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.EDITED, editedAt }));

    expect(screen.getByText(m["reader.paragraph.editedAgo"]({ ago: formatRelativeDay(new Date(editedAt * 1_000), new Date()) }))).toBeInTheDocument();
  });

  it("explains the specific cause of a failed translation", () => {
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.ERROR, translatedText: undefined, failure: PARAGRAPH_FAILURE.TIMEOUT }));

    expect(screen.getByText(m["reader.paragraph.failure.timeout"]())).toBeInTheDocument();
    expect(screen.queryByText(m["reader.paragraph.error"]())).not.toBeInTheDocument();
  });

  it("keeps showing a stale translation with a stale note", () => {
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.STALE }));

    expect(screen.getByText(TRANSLATED_TEXT)).toBeInTheDocument();
    expect(screen.getByText(m["reader.paragraph.staleNote"]())).toBeInTheDocument();
  });

  it("shows the original with an error message and retries through the callback", async () => {
    const user = userEvent.setup();
    const { onRetry } = renderParagraph(paragraph({ state: PARAGRAPH_STATE.ERROR, translatedText: undefined }));

    expect(screen.getByText(SOURCE_TEXT)).toHaveAttribute("lang", SOURCE_LANG);
    expect(screen.getByText(m["reader.paragraph.error"]())).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: m["reader.paragraph.retry"]() }));

    expect(onRetry).toHaveBeenCalledExactlyOnceWith("block-7");
  });

  it("offers translating a failed paragraph with the basic tier when it is installed", async () => {
    const user = userEvent.setup();
    const onTranslateBasic = vi.fn();
    render(Paragraph, {
      paragraph: paragraph({ state: PARAGRAPH_STATE.ERROR, translatedText: undefined }),
      sourceLang: SOURCE_LANG,
      targetLang: TARGET_LANG,
      onRetry: vi.fn(),
      onTranslateBasic,
    });

    await user.click(screen.getByRole("button", { name: m["reader.paragraph.translateBasic"]() }));

    expect(onTranslateBasic).toHaveBeenCalledExactlyOnceWith("block-7");
  });

  it("offers no basic tier on a failed paragraph when it is not installed", () => {
    renderParagraph(paragraph({ state: PARAGRAPH_STATE.ERROR, translatedText: undefined }));

    expect(screen.queryByRole("button", { name: m["reader.paragraph.translateBasic"]() })).toBeNull();
  });

  it("shows when it is paired with its place on the page and reports the pointer", async () => {
    const user = userEvent.setup();
    const onHover = vi.fn();
    render(Paragraph, { paragraph: paragraph(), sourceLang: SOURCE_LANG, targetLang: TARGET_LANG, onRetry: vi.fn(), paired: true, onHover });
    const block = screen.getByText(TRANSLATED_TEXT).closest("[data-paired]");

    expect(block).toHaveAttribute("data-paired", "true");
    await user.hover(screen.getByText(TRANSLATED_TEXT));
    await user.unhover(screen.getByText(TRANSLATED_TEXT));

    expect(onHover.mock.calls).toEqual([["block-7"], [undefined]]);
  });

  it("renders code as source monospace text that never toggles", async () => {
    const user = userEvent.setup();
    const code = "SELECT * FROM pages WHERE id = 42;";
    renderParagraph(paragraph({ kind: BLOCK_KIND.CODE, sourceText: code, translatedText: TRANSLATED_TEXT }));

    const codeElement = screen.getByText(code);
    expect(codeElement.closest("code")).not.toBeNull();
    expect(codeElement.closest("[lang]")).toHaveAttribute("lang", SOURCE_LANG);
    expect(screen.queryByText(TRANSLATED_TEXT)).not.toBeInTheDocument();
    expect(screen.queryByRole("button")).not.toBeInTheDocument();

    await user.click(codeElement);

    expect(screen.queryByText(TRANSLATED_TEXT)).not.toBeInTheDocument();
  });

  it("renders a heading block as a heading", () => {
    renderParagraph(paragraph({ kind: BLOCK_KIND.HEADING }));

    expect(screen.getByRole("heading", { name: TRANSLATED_TEXT })).toBeInTheDocument();
  });

  it("shows engine, prompt version and time in developer mode", () => {
    renderParagraph(paragraph({ provenance: PROVENANCE }), vi.fn(), true);

    expect(
      screen.getByText(
        m["reader.paragraph.provenance"]({ engine: PROVENANCE.engine, prompt: PROVENANCE.promptVersion, time: formatSeconds(PROVENANCE.durationMs) }),
      ),
    ).toBeInTheDocument();
  });

  it("hides the provenance outside developer mode", () => {
    renderParagraph(paragraph({ provenance: PROVENANCE }));

    expect(screen.queryByText(PROVENANCE.engine, { exact: false })).not.toBeInTheDocument();
  });

  it("offers edit, retranslate and add to glossary while the original is open", async () => {
    const user = userEvent.setup();
    const onRetry = vi.fn();
    const onEdit = vi.fn();
    const onAddToGlossary = vi.fn();
    render(Paragraph, {
      paragraph: paragraph(),
      sourceLang: SOURCE_LANG,
      targetLang: TARGET_LANG,
      onRetry,
      onEdit,
      onAddToGlossary,
      originalOpen: true,
    });

    const actions = screen.getByRole("group", { name: m["reader.paragraph.actions"]() });
    await user.click(within(actions).getByRole("button", { name: m["reader.paragraph.edit"]() }));
    await user.click(within(actions).getByRole("button", { name: m["reader.paragraph.retranslate"]() }));
    await user.click(within(actions).getByRole("button", { name: m["reader.paragraph.addToGlossary"]() }));

    expect(onEdit).toHaveBeenCalledWith("block-7");
    expect(onRetry).toHaveBeenCalledWith("block-7");
    expect(onAddToGlossary).toHaveBeenCalledWith("block-7");
  });

  it("hides the paragraph actions while the original is closed", () => {
    render(Paragraph, { paragraph: paragraph(), sourceLang: SOURCE_LANG, targetLang: TARGET_LANG, onRetry: vi.fn(), onEdit: vi.fn() });

    expect(screen.queryByRole("group", { name: m["reader.paragraph.actions"]() })).not.toBeInTheDocument();
  });
});
