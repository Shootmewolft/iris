import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import BookTable from "./BookTable.svelte";
import { parseTableGrid, type TableGrid } from "./table-grid";
import { PARAGRAPH_STATE } from "./types";

function grid(json: object): TableGrid {
  const parsed = parseTableGrid(JSON.stringify(json));
  if (!parsed) {
    throw new Error("invalid grid");
  }
  return parsed;
}

const SOURCE = grid({ header_rows: 1, rows: [[{ text: "Design" }, { text: "Writes/s" }], [{ text: "Plain log" }, { text: "410" }]] });
const SPANISH = grid({ header_rows: 1, rows: [[{ text: "Diseño" }, { text: "Escrituras/s" }], [{ text: "Registro simple" }, { text: "410" }]] });

function renderTable(overrides: Record<string, unknown> = {}) {
  const onRetry = vi.fn();
  render(BookTable, {
    id: "9",
    table: { source: SOURCE, translation: SPANISH },
    paragraphState: PARAGRAPH_STATE.TRANSLATED,
    sourceLang: "en",
    targetLang: "es",
    onRetry,
    ...overrides,
  });
  return { onRetry };
}

describe("BookTable", () => {
  it("shows the translated table with column headers and a wick", () => {
    renderTable();
    const table = screen.getByRole("table", { name: m["reader.table.label"]() });
    expect(within(table).getByRole("columnheader", { name: "Diseño" })).toHaveAttribute("scope", "col");
    expect(within(table).getByRole("cell", { name: "Registro simple" })).toBeInTheDocument();
    expect(within(table).getByRole("cell", { name: "410" }).className).toContain("text-end");
    expect(screen.getByRole("img", { name: m["reader.wick.translated"]() })).toBeInTheDocument();
  });

  it("shows the original table below when the table is clicked", async () => {
    renderTable();
    expect(screen.queryByRole("table", { name: m["reader.table.original"]() })).toBeNull();
    await userEvent.click(screen.getByRole("cell", { name: "Registro simple" }));
    const original = screen.getByRole("table", { name: m["reader.table.original"]() });
    expect(within(original).getByRole("cell", { name: "Plain log" })).toBeInTheDocument();
  });

  it("toggles the original from the keyboard reachable button", async () => {
    renderTable();
    await userEvent.click(screen.getByRole("button", { name: m["reader.table.showOriginal"]() }));
    expect(screen.getByRole("table", { name: m["reader.table.original"]() })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: m["reader.table.hideOriginal"]() })).toHaveAttribute("aria-expanded", "true");
  });

  it("shows the source table while the translation is pending", () => {
    renderTable({ table: { source: SOURCE }, paragraphState: PARAGRAPH_STATE.QUEUED });
    expect(screen.getByRole("cell", { name: "Plain log" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: m["reader.table.showOriginal"]() })).toBeNull();
  });

  it("offers a retry when the table failed", async () => {
    const { onRetry } = renderTable({ table: { source: SOURCE }, paragraphState: PARAGRAPH_STATE.ERROR });
    expect(screen.getByText(m["reader.table.error"]())).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: m["reader.paragraph.retry"]() }));
    expect(onRetry).toHaveBeenCalledWith("9");
  });

  it("opens the editor for a translated table", async () => {
    const user = userEvent.setup();
    const onEdit = vi.fn();
    renderTable({ onEdit });

    await user.click(screen.getByRole("button", { name: m["reader.paragraph.edit"]() }));

    expect(onEdit).toHaveBeenCalledWith("9");
  });
});
