import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { TERM_SCOPE, type GlossaryRow } from "./glossary-mapping";
import GlossaryTable from "./GlossaryTable.svelte";

const ROWS: GlossaryRow[] = [
  { id: "document:log", source: "log", translation: "registro", scope: TERM_SCOPE.DOCUMENT, paragraphs: 112, overridden: false },
  { id: "global:closure", source: "closure", translation: undefined, scope: TERM_SCOPE.GLOBAL, paragraphs: 9, overridden: true },
];

describe("GlossaryTable", () => {
  it("shows each term with its translation, scope and paragraph count", () => {
    render(GlossaryTable, { rows: ROWS, onEdit: vi.fn(), onDelete: vi.fn() });

    const table = screen.getByRole("table", { name: m["glossary.table.label"]() });
    const [, first, second] = within(table).getAllByRole("row") as [HTMLElement, HTMLElement, HTMLElement];
    expect(within(first).getByText("log")).toBeInTheDocument();
    expect(within(first).getByText("registro")).toBeInTheDocument();
    expect(within(first).getByText(m["glossary.table.scopeDocument"]())).toBeInTheDocument();
    expect(within(first).getByText("112")).toBeInTheDocument();
    expect(within(second).getByText(m["glossary.table.keptOriginal"]())).toBeInTheDocument();
    expect(within(second).getByText(m["glossary.table.overridden"]())).toBeInTheDocument();
  });

  it("has four columns and no actions column", () => {
    render(GlossaryTable, { rows: ROWS, onEdit: vi.fn(), onDelete: vi.fn() });

    expect(screen.getAllByRole("columnheader").map((header) => header.textContent?.trim())).toEqual([
      m["glossary.table.source"](),
      m["glossary.table.translation"](),
      m["glossary.table.scope"](),
      m["glossary.table.paragraphs"](),
    ]);
  });

  it("says a just-changed term is being retranslated in its row", () => {
    render(GlossaryTable, { rows: ROWS, recentChange: { rowId: "document:log", requeued: 21 }, onEdit: vi.fn(), onDelete: vi.fn() });

    const [, first, second] = screen.getAllByRole("row") as [HTMLElement, HTMLElement, HTMLElement];
    expect(within(first).getByText(m["glossary.change.requeued"]({ count: 21 }))).toBeInTheDocument();
    expect(within(first).queryByText(m["glossary.table.scopeDocument"]())).not.toBeInTheDocument();
    expect(within(second).queryByText(m["glossary.change.requeued"]({ count: 21 }))).not.toBeInTheDocument();
  });

  it("edits and deletes a term from its row", async () => {
    const user = userEvent.setup();
    const onEdit = vi.fn();
    const onDelete = vi.fn();
    render(GlossaryTable, { rows: ROWS, onEdit, onDelete });

    await user.click(screen.getByRole("button", { name: m["glossary.table.edit"]({ term: "log" }) }));
    await user.click(screen.getByRole("button", { name: m["glossary.table.delete"]({ term: "closure" }) }));

    expect(onEdit).toHaveBeenCalledWith(ROWS[0]);
    expect(onDelete).toHaveBeenCalledWith(ROWS[1]);
  });

  it("says when there are no terms", () => {
    render(GlossaryTable, { rows: [], onEdit: vi.fn(), onDelete: vi.fn() });

    expect(screen.getByText(m["glossary.table.empty"]())).toBeInTheDocument();
  });
});
