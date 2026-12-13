import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { PARAGRAPH_STATE } from "./types";
import TableEditor from "./TableEditor.svelte";
import { parseTableGrid, type TableGrid } from "./table-grid";

const SOURCE = '{"header_rows":1,"rows":[[{"text":"Design"}],[{"text":"Plain log"}]]}';
const CURRENT = '{"header_rows":1,"rows":[[{"text":"Diseño"}],[{"text":"Log simple"}]]}';
const PROPOSAL = '{"header_rows":1,"rows":[[{"text":"Diseño"}],[{"text":"Registro simple"}]]}';

function grid(json: string): TableGrid {
  const parsed = parseTableGrid(json);
  if (parsed === undefined) {
    throw new Error("fixture grid");
  }
  return parsed;
}

function renderDialog(overrides: Record<string, unknown> = {}) {
  const callbacks = {
    onSave: vi.fn(async () => true),
    onRetranslate: vi.fn(async () => ({ text: PROPOSAL })),
    onRevert: vi.fn(async () => true),
    onClose: vi.fn(),
  };
  render(TableEditor, {
    table: { source: grid(SOURCE), translation: grid(CURRENT) },
    edited: false,
    wick: PARAGRAPH_STATE.TRANSLATED,
    sourceLang: "en",
    targetLang: "es",
    ...callbacks,
    ...overrides,
  });
  return callbacks;
}

describe("TableEditor", () => {
  it("previews an instructed retranslation and saves it as the table's JSON", async () => {
    const user = userEvent.setup();
    const { onRetranslate, onSave, onClose } = renderDialog();

    const preview = screen.getByRole("table", { name: m["reader.editTable.preview"]() });
    expect(within(preview).getByText("Log simple")).toBeInTheDocument();
    await user.type(screen.getByLabelText(m["reader.edit.instruction"]()), "registro");
    await user.click(screen.getByRole("button", { name: m["reader.edit.retranslate"]() }));

    expect(onRetranslate).toHaveBeenCalledWith("registro");
    expect(within(preview).getByText("Registro simple")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: m["reader.edit.save"]() }));

    expect(onSave).toHaveBeenCalledWith(PROPOSAL);
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("offers to revert an edited table", async () => {
    const user = userEvent.setup();
    const { onRevert } = renderDialog({ edited: true });

    await user.click(screen.getByRole("button", { name: m["reader.edit.revert"]() }));

    expect(onRevert).toHaveBeenCalledOnce();
  });
});
