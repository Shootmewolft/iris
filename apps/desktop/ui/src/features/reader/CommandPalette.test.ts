import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import CommandPalette from "./CommandPalette.svelte";
import { PALETTE_COMMAND } from "./command-palette";
import { READING_MODE } from "./reading-mode";

const CHAPTERS = [
  { id: "1", page: 1, title: "Almacenamiento y recuperación", translated: true },
  { id: "9", page: 151, title: "Replicación", translated: true },
];

function renderPalette() {
  const onCommand = vi.fn();
  render(CommandPalette, {
    documentTitle: "Foundations of Data Systems",
    position: "page 42 of 590",
    compactPosition: "p. 42",
    chapters: CHAPTERS,
    pageCount: 590,
    mode: READING_MODE.READING,
    canOpenSettings: true,
    onCommand,
  });
  return { onCommand };
}

async function openPalette() {
  const user = userEvent.setup();
  const result = renderPalette();
  await user.click(screen.getByRole("button", { name: /Foundations of Data Systems/ }));
  return { user, ...result };
}

describe("CommandPalette", () => {
  it("shows the title, the position and the shortcut while idle", () => {
    renderPalette();

    const trigger = screen.getByRole("button", { name: /Foundations of Data Systems/ });
    expect(trigger).toHaveTextContent("page 42 of 590");
    expect(trigger).toHaveTextContent(m["reader.keys.palette"]());
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("opens with the input focused and chapters and actions grouped", async () => {
    await openPalette();

    const dialog = screen.getByRole("dialog", { name: m["reader.palette.label"]() });
    expect(within(dialog).getByRole("combobox")).toHaveFocus();
    expect(within(dialog).getByRole("group", { name: m["reader.palette.chapters"]() })).toHaveTextContent("Replicación");
    expect(within(dialog).getByRole("group", { name: m["reader.palette.actions"]() })).toHaveTextContent(m["reader.palette.modeDual"]());
    expect(dialog).toHaveTextContent(m["reader.palette.hintClose"]());
  });

  it("moves through the options with the arrows and runs the active one with Enter", async () => {
    const { user, onCommand } = await openPalette();

    await user.keyboard("{ArrowDown}{Enter}");

    expect(onCommand).toHaveBeenCalledExactlyOnceWith({ kind: PALETTE_COMMAND.GO_TO_PAGE, page: 151 });
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("goes to a typed page number", async () => {
    const { user, onCommand } = await openPalette();

    await user.keyboard("42{Enter}");

    expect(onCommand).toHaveBeenCalledExactlyOnceWith({ kind: PALETTE_COMMAND.GO_TO_PAGE, page: 42 });
  });

  it("runs an option when it is clicked", async () => {
    const { user, onCommand } = await openPalette();

    await user.click(screen.getByRole("option", { name: m["reader.palette.modeDual"]() + " " + m["reader.keys.dual"]() }));

    expect(onCommand).toHaveBeenCalledExactlyOnceWith({ kind: PALETTE_COMMAND.MODE, mode: READING_MODE.DUAL });
  });

  it("keeps focus inside while open and closes with Escape, returning focus to the trigger", async () => {
    const { user, onCommand } = await openPalette();

    await user.tab();
    expect(screen.getByRole("combobox")).toHaveFocus();

    await user.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Foundations of Data Systems/ })).toHaveFocus();
    expect(onCommand).not.toHaveBeenCalled();
  });

  it("says when nothing matches", async () => {
    const { user } = await openPalette();

    await user.keyboard("zzzz");

    expect(screen.getByText(m["reader.palette.empty"]())).toBeInTheDocument();
  });
});
