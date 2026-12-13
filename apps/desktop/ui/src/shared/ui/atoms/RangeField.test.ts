import { fireEvent, render, screen } from "@testing-library/svelte";
import RangeField from "./RangeField.svelte";

const LABEL = "GPU layers";

describe("RangeField", () => {
  it("shows the readout and exposes the slider bounds and value", () => {
    render(RangeField, { label: LABEL, min: 0, max: 40, step: 2, value: 32, readout: "32/40" });

    const slider = screen.getByRole("slider", { name: LABEL });
    expect(screen.getByText("32/40")).toBeInTheDocument();
    expect(slider).toHaveAttribute("min", "0");
    expect(slider).toHaveAttribute("max", "40");
    expect(slider).toHaveAttribute("step", "2");
    expect(slider).toHaveValue("32");
  });

  it("uses a step of one by default", () => {
    render(RangeField, { label: LABEL, min: 0, max: 40, value: 32, readout: "32/40" });

    expect(screen.getByRole("slider", { name: LABEL })).toHaveAttribute("step", "1");
  });

  it("calls onInput with a number while dragging", async () => {
    const onInput = vi.fn();
    const onChange = vi.fn();
    render(RangeField, { label: LABEL, min: 0, max: 40, value: 32, readout: "32/40", onInput, onChange });

    await fireEvent.input(screen.getByRole("slider", { name: LABEL }), { target: { value: "20" } });

    expect(onInput).toHaveBeenCalledExactlyOnceWith(20);
    expect(onChange).not.toHaveBeenCalled();
  });

  it("calls onChange with a number on commit", async () => {
    const onChange = vi.fn();
    render(RangeField, { label: LABEL, min: 0, max: 40, value: 32, readout: "32/40", onChange });

    await fireEvent.change(screen.getByRole("slider", { name: LABEL }), { target: { value: "12" } });

    expect(onChange).toHaveBeenCalledExactlyOnceWith(12);
  });

  it("disables the slider when disabled", () => {
    render(RangeField, { label: LABEL, min: 0, max: 40, value: 32, readout: "32/40", disabled: true });

    expect(screen.getByRole("slider", { name: LABEL })).toBeDisabled();
  });
});
