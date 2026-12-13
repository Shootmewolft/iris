import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import PillGroup from "./PillGroup.svelte";
import type { SelectOption } from "./select";

const GROUP_LABEL = "Theme";
const OPTIONS: readonly SelectOption[] = [
  { value: "light", label: "Light" },
  { value: "sepia", label: "Sepia" },
  { value: "dark", label: "Dark" },
];

describe("PillGroup", () => {
  it("renders a labelled radiogroup with one radio per option reflecting the value", () => {
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "sepia" });

    expect(screen.getByRole("radiogroup", { name: GROUP_LABEL })).toBeInTheDocument();
    const radios = screen.getAllByRole("radio");
    expect(radios).toHaveLength(OPTIONS.length);
    expect(screen.getByRole("radio", { name: "Light" })).toHaveAttribute("aria-checked", "false");
    expect(screen.getByRole("radio", { name: "Sepia" })).toHaveAttribute("aria-checked", "true");
    expect(screen.getByRole("radio", { name: "Dark" })).toHaveAttribute("aria-checked", "false");
  });

  it("makes only the checked radio tabbable", () => {
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "sepia" });

    expect(screen.getByRole("radio", { name: "Sepia" })).toHaveAttribute("tabindex", "0");
    expect(screen.getByRole("radio", { name: "Light" })).toHaveAttribute("tabindex", "-1");
    expect(screen.getByRole("radio", { name: "Dark" })).toHaveAttribute("tabindex", "-1");
  });

  it("calls onChange with the clicked option value", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "light", onChange });

    await user.click(screen.getByRole("radio", { name: "Dark" }));

    expect(onChange).toHaveBeenCalledExactlyOnceWith("dark");
  });

  it("does not call onChange when the active pill is clicked", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "light", onChange });

    await user.click(screen.getByRole("radio", { name: "Light" }));

    expect(onChange).not.toHaveBeenCalled();
  });

  it("selects the next option with ArrowRight and moves focus to it", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "light", onChange });

    screen.getByRole("radio", { name: "Light" }).focus();
    await user.keyboard("{ArrowRight}");

    expect(onChange).toHaveBeenCalledExactlyOnceWith("sepia");
    expect(screen.getByRole("radio", { name: "Sepia" })).toHaveFocus();
  });

  it("wraps to the last option with ArrowLeft from the first", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "light", onChange });

    screen.getByRole("radio", { name: "Light" }).focus();
    await user.keyboard("{ArrowLeft}");

    expect(onChange).toHaveBeenCalledExactlyOnceWith("dark");
    expect(screen.getByRole("radio", { name: "Dark" })).toHaveFocus();
  });

  it("wraps to the first option with ArrowDown from the last", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "dark", onChange });

    screen.getByRole("radio", { name: "Dark" }).focus();
    await user.keyboard("{ArrowDown}");

    expect(onChange).toHaveBeenCalledExactlyOnceWith("light");
  });

  it("selects the previous option with ArrowUp", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "dark", onChange });

    screen.getByRole("radio", { name: "Dark" }).focus();
    await user.keyboard("{ArrowUp}");

    expect(onChange).toHaveBeenCalledExactlyOnceWith("sepia");
  });

  it("blocks changes when disabled", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(PillGroup, { label: GROUP_LABEL, options: OPTIONS, value: "light", disabled: true, onChange });

    for (const radio of screen.getAllByRole("radio")) {
      expect(radio).toBeDisabled();
    }
    await user.click(screen.getByRole("radio", { name: "Dark" }));
    await user.keyboard("{ArrowRight}");

    expect(onChange).not.toHaveBeenCalled();
  });
});
