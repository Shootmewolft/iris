import { CONFIG_LINE_KIND, changedLineIndex, configLines } from "./config-file";

describe("changedLineIndex", () => {
  it("points at the line whose value changed", () => {
    const before = "[runtime]\ngpu_layers = 20\nthreads = 8\n";
    const after = "[runtime]\ngpu_layers = 32\nthreads = 8\n";

    expect(changedLineIndex(before, after)).toBe(1);
  });

  it("points at the last line of an inserted block", () => {
    const before = "[language]\ntarget = \"es\"\n";
    const after = "[language]\ntarget = \"es\"\n\n[runtime]\nthreads = 8\n";

    expect(changedLineIndex(before, after)).toBe(4);
  });

  it("has nothing to point at when the text is identical or only lost lines", () => {
    const text = "[ocr]\ndpi = 300\n";

    expect(changedLineIndex(text, text)).toBeNull();
    expect(changedLineIndex("[ocr]\ndpi = 300\nextra = 1\n", text)).toBeNull();
  });

  it("has nothing to point at without a previous text", () => {
    expect(changedLineIndex(null, "[ocr]\n")).toBeNull();
  });
});

describe("configLines", () => {
  it("classifies sections, comments and entries and marks the changed line", () => {
    const lines = configLines("# mine\n[ocr]\ndpi = 400\n", 2);

    expect(lines).toEqual([
      { text: "# mine", kind: CONFIG_LINE_KIND.COMMENT, changed: false },
      { text: "[ocr]", kind: CONFIG_LINE_KIND.SECTION, changed: false },
      { text: "dpi = 400", kind: CONFIG_LINE_KIND.ENTRY, changed: true },
    ]);
  });
});
