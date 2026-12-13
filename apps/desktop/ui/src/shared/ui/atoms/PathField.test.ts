import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import PathField from "./PathField.svelte";

const LABEL = "Database path";
const VALUE = "~/Documents/Iris/library.db";
const ACTION = "Change";

describe("PathField", () => {
  it("shows the path in a readonly input named by the label", () => {
    render(PathField, { label: LABEL, value: VALUE, actionLabel: ACTION, onAction: vi.fn() });

    const input = screen.getByRole("textbox", { name: LABEL });
    expect(input).toHaveValue(VALUE);
    expect(input).toHaveAttribute("readonly");
  });

  it("calls onAction when the action button is clicked", async () => {
    const user = userEvent.setup();
    const onAction = vi.fn();
    render(PathField, { label: LABEL, value: VALUE, actionLabel: ACTION, onAction });

    await user.click(screen.getByRole("button", { name: ACTION }));

    expect(onAction).toHaveBeenCalledOnce();
  });

  it("disables the input and the button when disabled", async () => {
    const user = userEvent.setup();
    const onAction = vi.fn();
    render(PathField, { label: LABEL, value: VALUE, actionLabel: ACTION, onAction, disabled: true });

    expect(screen.getByRole("textbox", { name: LABEL })).toBeDisabled();
    const button = screen.getByRole("button", { name: ACTION });
    expect(button).toBeDisabled();
    await user.click(button);
    expect(onAction).not.toHaveBeenCalled();
  });

  it("disables only the button while busy", async () => {
    const user = userEvent.setup();
    const onAction = vi.fn();
    render(PathField, { label: LABEL, value: VALUE, actionLabel: ACTION, onAction, busy: true });

    expect(screen.getByRole("textbox", { name: LABEL })).toBeEnabled();
    const button = screen.getByRole("button", { name: ACTION });
    expect(button).toBeDisabled();
    await user.click(button);
    expect(onAction).not.toHaveBeenCalled();
  });
});
