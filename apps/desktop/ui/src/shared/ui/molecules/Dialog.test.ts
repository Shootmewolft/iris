import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import Dialog from "./Dialog.svelte";
import { DIALOG_PANEL_CLASS, DIALOG_SIZE } from "./dialog";

const TITLE = "Edit paragraph";

function body() {
  return createRawSnippet(() => ({
    render: () => `<div><button type="button">First</button><button type="button">Last</button></div>`,
  }));
}

function renderDialog(onClose = vi.fn()) {
  render(Dialog, { title: TITLE, onClose, children: body() });
  return { onClose };
}

describe("Dialog", () => {
  it("is a modal dialog named by its title", () => {
    renderDialog();

    const dialog = screen.getByRole("dialog", { name: TITLE });
    expect(dialog).toHaveAttribute("aria-modal", "true");
  });

  it("moves focus to the first control when it opens", () => {
    renderDialog();

    expect(screen.getByRole("button", { name: "First" })).toHaveFocus();
  });

  it("keeps focus inside while tabbing in both directions", async () => {
    const user = userEvent.setup();
    renderDialog();

    await user.tab();
    expect(screen.getByRole("button", { name: "Last" })).toHaveFocus();
    await user.tab();
    expect(screen.getByRole("button", { name: "First" })).toHaveFocus();
    await user.tab({ shift: true });
    expect(screen.getByRole("button", { name: "Last" })).toHaveFocus();
  });

  it("closes with Escape", async () => {
    const user = userEvent.setup();
    const { onClose } = renderDialog();

    await user.keyboard("{Escape}");

    expect(onClose).toHaveBeenCalledOnce();
  });

  it("keeps the regular panel by default", () => {
    renderDialog();

    expect(screen.getByRole("dialog", { name: TITLE })).toHaveClass(...DIALOG_PANEL_CLASS[DIALOG_SIZE.REGULAR].split(" "));
  });

  it("uses the large panel with a subtitle that describes the dialog when asked", () => {
    render(Dialog, { title: TITLE, subtitle: "Foundations of Data Systems", size: DIALOG_SIZE.LARGE, onClose: vi.fn(), children: body() });

    const dialog = screen.getByRole("dialog", { name: TITLE });
    expect(dialog).toHaveClass(...DIALOG_PANEL_CLASS[DIALOG_SIZE.LARGE].split(" "));
    expect(dialog).toHaveAccessibleDescription("Foundations of Data Systems");
  });
});
