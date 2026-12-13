import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { HIGHLIGHT_COLOR, TEXT_SIDE, type NoteEntry } from "./notes-model";
import NotesPanel from "./NotesPanel.svelte";

const ANCHORED: NoteEntry = {
  id: 1,
  section: 2,
  page: 3,
  paragraphId: "40",
  quote: "motor",
  side: TEXT_SIDE.TRANSLATION,
  color: HIGHLIGHT_COLOR.AMBER,
  text: "clave",
  orphaned: false,
};
const ORPHANED: NoteEntry = { ...ANCHORED, id: 2, section: 4, page: 5, quote: "frase perdida", orphaned: true, paragraphId: undefined };

function renderPanel(entries: readonly NoteEntry[]) {
  const onGoTo = vi.fn();
  const onEdit = vi.fn();
  render(NotesPanel, { entries, onGoTo, onEdit, onClose: vi.fn() });
  return { onGoTo, onEdit };
}

describe("NotesPanel", () => {
  it("lists each note with its page, quote and note text", () => {
    renderPanel([ANCHORED]);

    const entry = screen.getByRole("button", { name: m["notes.panel.goTo"]({ page: 3 }) });
    expect(entry).toHaveTextContent(m["notes.panel.page"]({ page: 3 }));
    expect(entry).toHaveTextContent("motor");
    expect(entry).toHaveTextContent("clave");
    expect(entry).toHaveTextContent(m["notes.panel.inTranslation"]());
  });

  it("keeps orphaned highlights listed with their quote and says why", () => {
    renderPanel([ORPHANED]);

    const entry = screen.getByRole("button", { name: m["notes.panel.goTo"]({ page: 5 }) });
    expect(entry).toHaveTextContent("frase perdida");
    expect(entry).toHaveTextContent(m["notes.panel.orphaned"]());
  });

  it("jumps to a note and opens it for editing", async () => {
    const { onGoTo, onEdit } = renderPanel([ANCHORED]);

    await userEvent.click(screen.getByRole("button", { name: m["notes.panel.goTo"]({ page: 3 }) }));
    await userEvent.click(screen.getByRole("button", { name: m["notes.panel.editLabel"]({ page: 3 }) }));

    expect(onGoTo).toHaveBeenCalledWith(ANCHORED);
    expect(onEdit).toHaveBeenCalledWith(ANCHORED);
  });

  it("explains how to add notes when there are none", () => {
    renderPanel([]);

    expect(screen.getByText(m["notes.panel.empty"]())).toBeInTheDocument();
  });
});
