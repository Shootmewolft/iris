import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import ModeSwitch from "./ModeSwitch.svelte";
import { READING_MODE } from "./reading-mode";

describe("ModeSwitch", () => {
  it("marks the active mode and switches to another one", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(ModeSwitch, { mode: READING_MODE.READING, onChange });
    const pills = within(screen.getByRole("group", { name: m["reader.mode.label"]() }));

    expect(pills.getByRole("button", { name: m["reader.mode.reading"]() })).toHaveAttribute("aria-pressed", "true");
    expect(pills.getByRole("button", { name: m["reader.mode.dual"]() })).toHaveAttribute("aria-pressed", "false");

    await user.click(pills.getByRole("button", { name: m["reader.mode.original"]() }));

    expect(onChange).toHaveBeenCalledExactlyOnceWith(READING_MODE.ORIGINAL);
  });

  it("offers one collapsed button that cycles to the next mode", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(ModeSwitch, { mode: READING_MODE.DUAL, onChange });

    await user.click(screen.getByRole("button", { name: m["reader.mode.cycle"]({ mode: m["reader.mode.dual"]() }) }));

    expect(onChange).toHaveBeenCalledExactlyOnceWith(READING_MODE.ORIGINAL);
  });
});
