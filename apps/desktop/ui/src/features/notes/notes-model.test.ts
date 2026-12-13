import type { NoteDto } from "../../shared/ipc";
import {
  HIGHLIGHT_COLOR,
  TEXT_SIDE,
  TEXT_SIDE_ATTRIBUTE,
  notesByParagraph,
  segmentsFor,
  selectionWithin,
  toNoteEntry,
  type TextMark,
} from "./notes-model";

const MARK: TextMark = { id: 1, start: 3, end: 8, color: HIGHLIGHT_COLOR.AMBER };

function note(overrides: Partial<NoteDto>): NoteDto {
  return {
    id: 7,
    section: 2,
    blockOrder: 1,
    blockId: 40,
    target: { kind: "passage", side: TEXT_SIDE.TRANSLATION, start: 3, end: 8, quote: "motor", color: HIGHLIGHT_COLOR.VIOLET },
    text: "",
    createdAt: 1,
    updatedAt: 1,
    placement: { kind: "anchored", side: TEXT_SIDE.TRANSLATION, start: 3, end: 8, moved: false },
    excerpt: "Un motor guarda datos.",
    ...overrides,
  };
}

describe("segmentsFor", () => {
  it("returns the whole text when there are no marks", () => {
    expect(segmentsFor("Un motor", [])).toEqual([{ text: "Un motor" }]);
  });

  it("splits the text around a mark", () => {
    expect(segmentsFor("Un motor rápido", [MARK])).toEqual([{ text: "Un " }, { text: "motor", mark: MARK }, { text: " rápido" }]);
  });

  it("counts offsets in characters, not UTF-16 units", () => {
    const mark: TextMark = { ...MARK, start: 2, end: 4 };
    expect(segmentsFor("𝔸𝔹𝕮𝔻", [mark])).toEqual([{ text: "𝔸𝔹" }, { text: "𝕮𝔻", mark }]);
  });

  it("clips overlapping marks so text is never repeated", () => {
    const second: TextMark = { id: 2, start: 5, end: 10, color: HIGHLIGHT_COLOR.GRAY };
    const segments = segmentsFor("Un motor rápido", [MARK, second]);
    expect(segments.map((segment) => segment.text).join("")).toBe("Un motor rápido");
    expect(segments[2]).toEqual({ text: " r", mark: second });
  });

  it("ignores marks beyond the text", () => {
    expect(segmentsFor("corto", [{ ...MARK, start: 9, end: 12 }])).toEqual([{ text: "corto" }]);
  });
});

describe("notesByParagraph", () => {
  it("groups anchored highlights by side and paragraph notes by block", () => {
    const grouped = notesByParagraph([
      note({}),
      note({ id: 8, target: { kind: "paragraph" }, placement: { kind: "paragraph" }, text: "revisar" }),
      note({ id: 9, placement: { kind: "orphaned" } }),
      note({ id: 10, blockId: null }),
    ]);
    expect(grouped.get("40")).toEqual({
      translation: [{ id: 7, start: 3, end: 8, color: HIGHLIGHT_COLOR.VIOLET, note: undefined }],
      original: [],
      notes: [{ id: 8, text: "revisar" }],
    });
    expect(grouped.size).toBe(1);
  });
});

describe("toNoteEntry", () => {
  it("maps page, quote and orphaned state", () => {
    expect(toNoteEntry(note({ placement: { kind: "orphaned" }, text: "ojo" }))).toEqual({
      id: 7,
      section: 2,
      page: 3,
      paragraphId: "40",
      quote: "motor",
      excerpt: "Un motor guarda datos.",
      side: TEXT_SIDE.TRANSLATION,
      color: HIGHLIGHT_COLOR.VIOLET,
      text: "ojo",
      orphaned: true,
    });
  });
});

describe("selectionWithin", () => {
  function paragraph(): HTMLElement {
    const root = document.createElement("div");
    root.innerHTML = `<span ${TEXT_SIDE_ATTRIBUTE}="translation">Un <mark>motor</mark> rápido</span>`;
    document.body.append(root);
    return root;
  }

  it("returns side, character offsets and quote of a selection inside the paragraph", () => {
    const root = paragraph();
    const range = document.createRange();
    const mark = root.querySelector("mark")!;
    range.setStart(mark.firstChild!, 0);
    range.setEnd(mark.nextSibling!, 4);
    const selection = window.getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);

    expect(selectionWithin(root, selection)).toEqual({ side: TEXT_SIDE.TRANSLATION, start: 3, end: 12, quote: "motor ráp" });
    root.remove();
  });

  it("ignores an empty selection", () => {
    const root = paragraph();
    window.getSelection()!.removeAllRanges();
    expect(selectionWithin(root, window.getSelection())).toBeUndefined();
    root.remove();
  });
});
