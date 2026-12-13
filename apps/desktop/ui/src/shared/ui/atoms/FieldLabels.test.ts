import { render, screen } from "@testing-library/svelte";
import Select from "./Select.svelte";
import TextArea from "./TextArea.svelte";

const OPTIONS = [
  { value: "auto", label: "Auto" },
  { value: "es", label: "Spanish" },
];

describe("Select label", () => {
  it("keeps a hidden label as the accessible name", () => {
    render(Select, { label: "Source language", options: OPTIONS, value: "auto", labelHidden: true });

    expect(screen.getByRole("combobox", { name: "Source language" })).toHaveValue("auto");
    expect(screen.getByText("Source language")).toHaveClass("sr-only");
  });
});

describe("TextArea", () => {
  it("can hide its label and be read only", () => {
    render(TextArea, { label: "Instructions", value: "Translate {glossary}", labelHidden: true, readonly: true });

    const area = screen.getByRole("textbox", { name: "Instructions" });
    expect(area).toHaveAttribute("readonly");
    expect(screen.getByText("Instructions")).toHaveClass("sr-only");
  });
});
