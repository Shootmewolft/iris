import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { PARAGRAPH_STATE } from "./types";
import { EDIT_FAILURE } from "./edit-paragraph";
import ParagraphEditor from "./ParagraphEditor.svelte";

const ORIGINAL = "To choose a storage engine well, it helps to understand roughly what happens under the hood.";
const TRANSLATION = "Para elegir bien un motor de almacenamiento, conviene entender más o menos qué pasa por dentro.";
const FORMAL = "Para seleccionar adecuadamente un motor de almacenamiento, resulta conveniente comprender su funcionamiento interno.";

function renderDialog(overrides: Record<string, unknown> = {}) {
  const callbacks = {
    onSave: vi.fn(async () => true),
    onRetranslate: vi.fn(async () => ({ text: FORMAL })),
    onRevert: vi.fn(async () => true),
    onClose: vi.fn(),
  };
  render(ParagraphEditor, {
    original: ORIGINAL,
    translation: TRANSLATION,
    edited: false,
    wick: PARAGRAPH_STATE.TRANSLATED,
    sourceLang: "en",
    targetLang: "es",
    ...callbacks,
    ...overrides,
  });
  return callbacks;
}

describe("ParagraphEditor", () => {
  it("shows the original and lets the reader save their own translation", async () => {
    const user = userEvent.setup();
    const { onSave, onClose } = renderDialog();

    expect(screen.getByRole("region", { name: m["reader.edit.title"]() })).toBeInTheDocument();
    expect(screen.getByText(ORIGINAL)).toHaveAttribute("lang", "en");
    const yours = screen.getByLabelText(m["reader.edit.yours"]());
    expect(yours).toHaveValue(TRANSLATION);
    await user.clear(yours);
    await user.type(yours, "Mi versión.");
    await user.click(screen.getByRole("button", { name: m["reader.edit.save"]() }));

    expect(onSave).toHaveBeenCalledWith("Mi versión.");
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("asks the model for another version with an instruction and puts it in the editor", async () => {
    const user = userEvent.setup();
    const { onRetranslate, onSave } = renderDialog();

    await user.type(screen.getByLabelText(m["reader.edit.instruction"]()), "more formal");
    await user.click(screen.getByRole("button", { name: m["reader.edit.retranslate"]() }));

    expect(onRetranslate).toHaveBeenCalledWith("more formal");
    expect(screen.getByLabelText(m["reader.edit.yours"]())).toHaveValue(FORMAL);
    expect(onSave).not.toHaveBeenCalled();
  });

  it("explains why another version could not be produced", async () => {
    const user = userEvent.setup();
    renderDialog({ onRetranslate: vi.fn(async () => ({ failure: EDIT_FAILURE.ENGINE })) });

    await user.click(screen.getByRole("button", { name: m["reader.edit.retranslate"]() }));

    expect(screen.getByRole("alert")).toHaveTextContent(m["reader.edit.engineError"]());
    expect(screen.getByLabelText(m["reader.edit.yours"]())).toHaveValue(TRANSLATION);
  });

  it("refuses to save an empty translation", async () => {
    const user = userEvent.setup();
    const { onSave } = renderDialog();

    await user.clear(screen.getByLabelText(m["reader.edit.yours"]()));
    await user.click(screen.getByRole("button", { name: m["reader.edit.save"]() }));

    expect(onSave).not.toHaveBeenCalled();
    expect(screen.getByRole("alert")).toHaveTextContent(m["reader.edit.emptyError"]());
  });

  it("goes back to the machine translation only for edited paragraphs", async () => {
    const user = userEvent.setup();
    const { onRevert, onClose } = renderDialog({ edited: true });

    await user.click(screen.getByRole("button", { name: m["reader.edit.revert"]() }));

    expect(onRevert).toHaveBeenCalledOnce();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("offers no revert for paragraphs the reader never edited", () => {
    renderDialog();

    expect(screen.queryByRole("button", { name: m["reader.edit.revert"]() })).not.toBeInTheDocument();
  });

  it("closes with Escape without saving", async () => {
    const user = userEvent.setup();
    const { onClose, onSave } = renderDialog();

    await user.keyboard("{Escape}");

    expect(onClose).toHaveBeenCalledOnce();
    expect(onSave).not.toHaveBeenCalled();
  });
});
