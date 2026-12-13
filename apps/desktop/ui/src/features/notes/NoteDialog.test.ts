import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import NoteDialog from "./NoteDialog.svelte";
import { HIGHLIGHT_COLOR } from "./notes-model";

describe("NoteDialog", () => {
  it("saves a highlight with the chosen color and an optional note", async () => {
    const onSave = vi.fn();
    render(NoteDialog, { title: "t", quote: "motor", textRequired: false, onSave, onClose: vi.fn() });

    await userEvent.click(screen.getByRole("radio", { name: m["notes.color.violet"]() }));
    await userEvent.click(screen.getByRole("button", { name: m["notes.dialog.save"]() }));

    expect(screen.getByText(m["notes.dialog.quote"]({ quote: "motor" }))).toBeInTheDocument();
    expect(onSave).toHaveBeenCalledWith("", HIGHLIGHT_COLOR.VIOLET);
  });

  it("asks only for the note text on a paragraph note", async () => {
    const onSave = vi.fn();
    render(NoteDialog, { title: "t", textRequired: true, onSave, onClose: vi.fn() });

    expect(screen.queryByRole("radio")).not.toBeInTheDocument();
    await userEvent.type(screen.getByRole("textbox", { name: m["notes.dialog.note"]() }), "repasar");
    await userEvent.click(screen.getByRole("button", { name: m["notes.dialog.save"]() }));

    expect(onSave).toHaveBeenCalledWith("repasar", undefined);
  });

  it("shows the save error and offers deleting an existing note", async () => {
    const onDelete = vi.fn();
    render(NoteDialog, { title: "t", textRequired: true, error: m["notes.error.empty"](), onSave: vi.fn(), onDelete, onClose: vi.fn() });

    expect(screen.getByRole("alert")).toHaveTextContent(m["notes.error.empty"]());
    await userEvent.click(screen.getByRole("button", { name: m["notes.dialog.delete"]() }));
    expect(onDelete).toHaveBeenCalled();
  });
});
