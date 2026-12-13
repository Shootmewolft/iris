import { READER_ACTION, READER_SHORTCUTS, readerActionFor } from "./shortcuts";

function press(key: string, modifiers: Partial<Pick<KeyboardEvent, "ctrlKey" | "metaKey" | "altKey">> = {}) {
  return readerActionFor({ key, ctrlKey: false, metaKey: false, altKey: false, ...modifiers });
}

describe("readerActionFor", () => {
  it("opens the command bar with Ctrl+K or Cmd+K", () => {
    expect(press("k", { ctrlKey: true })).toBe(READER_ACTION.PALETTE);
    expect(press("k", { metaKey: true })).toBe(READER_ACTION.PALETTE);
  });

  it("maps the reader keys to their actions", () => {
    expect(press("ArrowLeft")).toBe(READER_ACTION.PREVIOUS_PAGE);
    expect(press("ArrowRight")).toBe(READER_ACTION.NEXT_PAGE);
    expect(press("j")).toBe(READER_ACTION.NEXT_PARAGRAPH);
    expect(press("k")).toBe(READER_ACTION.PREVIOUS_PARAGRAPH);
    expect(press("o")).toBe(READER_ACTION.SHOW_ORIGINAL);
    expect(press("M")).toBe(READER_ACTION.TOGGLE_DUAL);
    expect(press("Escape")).toBe(READER_ACTION.CLOSE);
  });

  it("translates the current chapter now with Ctrl+T", () => {
    expect(press("t", { ctrlKey: true })).toBe(READER_ACTION.TRANSLATE_CHAPTER);
    expect(press("t")).toBeUndefined();
  });

  it("edits the focused paragraph with E", () => {
    expect(press("e")).toBe(READER_ACTION.EDIT);
    expect(press("E")).toBe(READER_ACTION.EDIT);
  });

  it("ignores reader keys combined with Ctrl, Cmd or Alt", () => {
    expect(press("j", { ctrlKey: true })).toBeUndefined();
    expect(press("m", { altKey: true })).toBeUndefined();
    expect(press("ArrowRight", { metaKey: true })).toBeUndefined();
  });

  it("exports the book with Ctrl+E or Cmd+E", () => {
    expect(press("e", { ctrlKey: true })).toBe(READER_ACTION.EXPORT);
    expect(press("e", { metaKey: true })).toBe(READER_ACTION.EXPORT);
    expect(press("e")).toBe(READER_ACTION.EDIT);
  });

  it("ignores unmapped keys", () => {
    expect(press("x")).toBeUndefined();
  });
});

describe("search shortcut", () => {
  it("opens the search with Ctrl+F or Cmd+F", () => {
    expect(press("f", { ctrlKey: true })).toBe(READER_ACTION.SEARCH);
    expect(press("f", { metaKey: true })).toBe(READER_ACTION.SEARCH);
    expect(READER_SHORTCUTS[READER_ACTION.SEARCH].ariaKeys).toBe("Control+F");
  });

  it("keeps a plain F unmapped", () => {
    expect(press("f")).toBeUndefined();
  });
});

describe("note shortcut", () => {
  it("opens a note on the focused paragraph with N", () => {
    expect(press("n")).toBe(READER_ACTION.NOTE);
    expect(press("n", { ctrlKey: true })).toBeUndefined();
  });
});
