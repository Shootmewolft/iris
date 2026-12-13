import { fireEvent, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import NumberField from "./NumberField.svelte";
import { NUMBER_FIELD_WIDTH, NUMBER_FIELD_WIDTH_CLASS, parseNumberInput } from "./number-field";

const LABEL = "Context size";

describe("parseNumberInput", () => {
  it("returns null for an empty string", () => {
    expect(parseNumberInput("")).toBeNull();
  });

  it("returns null for whitespace", () => {
    expect(parseNumberInput("   ")).toBeNull();
  });

  it("returns null for a non-numeric value", () => {
    expect(parseNumberInput("abc")).toBeNull();
  });

  it("returns null for a non-finite value", () => {
    expect(parseNumberInput("Infinity")).toBeNull();
  });

  it("parses a decimal value", () => {
    expect(parseNumberInput("0.2")).toBe(0.2);
  });

  it("clamps below the minimum", () => {
    expect(parseNumberInput("-3", 0, 10)).toBe(0);
  });

  it("clamps above the maximum", () => {
    expect(parseNumberInput("42", 0, 10)).toBe(10);
  });

  it("keeps a value inside the range", () => {
    expect(parseNumberInput("7", 0, 10)).toBe(7);
  });

  it("clamps with only a minimum", () => {
    expect(parseNumberInput("-1", 1)).toBe(1);
  });

  it("clamps with only a maximum", () => {
    expect(parseNumberInput("99", undefined, 64)).toBe(64);
  });
});

describe("NumberField", () => {
  it("associates the visible label with the number input", () => {
    render(NumberField, { label: LABEL, value: 8192, min: 512, max: 32768, step: 512, placeholder: "auto" });

    const input = screen.getByLabelText(LABEL);
    expect(input).toHaveAttribute("type", "number");
    expect(input).toHaveValue(8192);
    expect(input).toHaveAttribute("min", "512");
    expect(input).toHaveAttribute("max", "32768");
    expect(input).toHaveAttribute("step", "512");
    expect(input).toHaveAttribute("placeholder", "auto");
  });

  it("renders an empty input for a null value", () => {
    render(NumberField, { label: LABEL, value: null });

    expect(screen.getByLabelText(LABEL)).toHaveValue(null);
  });

  it("applies the regular width by default", () => {
    render(NumberField, { label: LABEL, value: 1 });

    expect(screen.getByLabelText(LABEL)).toHaveClass(NUMBER_FIELD_WIDTH_CLASS[NUMBER_FIELD_WIDTH.REGULAR]);
  });

  it("applies the requested width", () => {
    render(NumberField, { label: LABEL, value: 1, width: NUMBER_FIELD_WIDTH.WIDE });

    expect(screen.getByLabelText(LABEL)).toHaveClass(NUMBER_FIELD_WIDTH_CLASS[NUMBER_FIELD_WIDTH.WIDE]);
  });

  it("calls onChange with the typed number on commit", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(NumberField, { label: LABEL, value: null, onChange });

    await user.type(screen.getByLabelText(LABEL), "4096");
    await user.tab();

    expect(onChange).toHaveBeenLastCalledWith(4096);
  });

  it("calls onChange with null when cleared", async () => {
    const user = userEvent.setup();
    const onChange = vi.fn();
    render(NumberField, { label: LABEL, value: 8, onChange });

    await user.clear(screen.getByLabelText(LABEL));
    await user.tab();

    expect(onChange).toHaveBeenLastCalledWith(null);
  });

  it("clamps an out-of-range value", async () => {
    const onChange = vi.fn();
    render(NumberField, { label: LABEL, value: 8, min: 1, max: 64, onChange });

    await fireEvent.change(screen.getByLabelText(LABEL), { target: { value: "500" } });

    expect(onChange).toHaveBeenCalledExactlyOnceWith(64);
  });

  it("disables the input when disabled", () => {
    render(NumberField, { label: LABEL, value: 8, disabled: true });

    expect(screen.getByLabelText(LABEL)).toBeDisabled();
  });
});
