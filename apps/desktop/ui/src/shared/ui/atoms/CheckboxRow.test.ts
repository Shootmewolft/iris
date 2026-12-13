import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import CheckboxRow from "./CheckboxRow.svelte";
import { CHECKBOX_SIZE, CHECKBOX_SIZE_CLASS } from "./checkbox-row";

const LABEL = "Use GPU";

describe("CheckboxRow", () => {
  it("renders a checkbox named by its visible label", () => {
    render(CheckboxRow, { label: LABEL, checked: false });

    expect(screen.getByRole("checkbox", { name: LABEL })).toBeInTheDocument();
    expect(screen.getByText(LABEL)).toBeVisible();
  });

  it("reflects the checked prop", () => {
    render(CheckboxRow, { label: LABEL, checked: true });

    expect(screen.getByRole("checkbox", { name: LABEL })).toBeChecked();
  });

  it("calls onChange with true when an unchecked box is clicked", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(CheckboxRow, { label: LABEL, checked: false, onChange });

    await user.click(screen.getByRole("checkbox", { name: LABEL }));

    expect(onChange).toHaveBeenCalledExactlyOnceWith(true);
  });

  it("calls onChange with false when a checked box is clicked through its label", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(CheckboxRow, { label: LABEL, checked: true, onChange });

    await user.click(screen.getByText(LABEL));

    expect(onChange).toHaveBeenCalledExactlyOnceWith(false);
  });

  it("blocks changes when disabled", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(CheckboxRow, { label: LABEL, checked: false, disabled: true, onChange });

    const checkbox = screen.getByRole("checkbox", { name: LABEL });
    expect(checkbox).toBeDisabled();
    await user.click(checkbox);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("uses the regular size by default", () => {
    render(CheckboxRow, { label: LABEL, checked: false });

    expect(screen.getByRole("checkbox", { name: LABEL })).toHaveClass(CHECKBOX_SIZE_CLASS[CHECKBOX_SIZE.REGULAR].box);
  });

  it("applies the compact size", () => {
    render(CheckboxRow, { label: LABEL, checked: false, size: CHECKBOX_SIZE.COMPACT });

    expect(screen.getByRole("checkbox", { name: LABEL })).toHaveClass(CHECKBOX_SIZE_CLASS[CHECKBOX_SIZE.COMPACT].box);
  });
});
