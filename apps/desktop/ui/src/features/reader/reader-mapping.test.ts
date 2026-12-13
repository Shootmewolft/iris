import { describe, expect, it } from "vitest";
import type { BlockDto } from "../../shared/ipc";
import { applyDone, applyFailed, applyStarted, toParagraph, toParagraphs } from "./reader-mapping";
import { BLOCK_KIND, PARAGRAPH_FAILURE, PARAGRAPH_STATE } from "./types";

const queued: BlockDto = {
  id: 7,
  order: 0,
  kind: "paragraph",
  source: "Writes are fast.",
  display: { kind: "source" },
  state: "queued",
  failure: null,
  provenance: null,
  editedAt: null,
  ocrConfidence: null,
};

const PROVENANCE = { engine: "sidecar:hy", promptVersion: 1, durationMs: 4_250 };

describe("toParagraph", () => {
  it("maps a queued paragraph to a queued text paragraph", () => {
    expect(toParagraph(queued)).toEqual({
      id: "7",
      kind: BLOCK_KIND.TEXT,
      state: PARAGRAPH_STATE.QUEUED,
      sourceText: "Writes are fast.",
      translatedText: undefined,
    });
  });

  it("shows the translation when the block is done", () => {
    const done: BlockDto = { ...queued, state: "done", display: { kind: "translated", text: "Escribir es rápido.", engine: "x" } };
    expect(toParagraph(done)).toMatchObject({ state: PARAGRAPH_STATE.TRANSLATED, translatedText: "Escribir es rápido." });
  });

  it("carries why a failed paragraph could not be translated", () => {
    const failed: BlockDto = { ...queued, state: "failed", failure: "timeout" };
    expect(toParagraph(failed)).toMatchObject({ state: PARAGRAPH_STATE.ERROR, failure: PARAGRAPH_FAILURE.TIMEOUT });
    expect(toParagraph(queued).failure).toBeUndefined();
  });

  it("carries when the user edited the paragraph", () => {
    const edited: BlockDto = { ...queued, state: "done", display: { kind: "edited", text: "Mío." }, editedAt: 1_700_000_000 };
    expect(toParagraph(edited)).toMatchObject({ state: PARAGRAPH_STATE.EDITED, editedAt: 1_700_000_000 });
    expect(toParagraph(queued).editedAt).toBeUndefined();
  });

  it("carries the provenance of the shown translation", () => {
    const done: BlockDto = { ...queued, state: "done", display: { kind: "translated", text: "Hola.", engine: "x" }, provenance: PROVENANCE };
    expect(toParagraph(done).provenance).toEqual(PROVENANCE);
    expect(toParagraph(queued).provenance).toBeUndefined();
  });

  it("marks user edits as edited", () => {
    const edited: BlockDto = { ...queued, state: "done", display: { kind: "edited", text: "Mío." } };
    expect(toParagraph(edited)).toMatchObject({ state: PARAGRAPH_STATE.EDITED, translatedText: "Mío." });
  });

  it("keeps showing a stale translation while it is queued again", () => {
    const stale: BlockDto = { ...queued, state: "queued", display: { kind: "stale", text: "Viejo.", engine: "x" } };
    expect(toParagraph(stale)).toMatchObject({ state: PARAGRAPH_STATE.STALE, translatedText: "Viejo." });
  });

  it("maps failures to the error state", () => {
    expect(toParagraph({ ...queued, state: "failed", failure: "timeout" }).state).toBe(PARAGRAPH_STATE.ERROR);
  });

  it("maps code and formulas to code blocks and headings to headings", () => {
    expect(toParagraph({ ...queued, kind: "code", state: "untranslatable" }).kind).toBe(BLOCK_KIND.CODE);
    expect(toParagraph({ ...queued, kind: "formula", state: "untranslatable" }).kind).toBe(BLOCK_KIND.CODE);
    expect(toParagraph({ ...queued, kind: "heading" }).kind).toBe(BLOCK_KIND.HEADING);
  });
});

describe("event reducers", () => {
  it("applies started, done and failed only to the matching block", () => {
    const other: BlockDto = { ...queued, id: 8 };
    const started = applyStarted([queued, other], 7);
    expect(started.map((block) => block.state)).toEqual(["translating", "queued"]);
    const done = applyDone(started, 7, { kind: "translated", text: "Hecho.", engine: "x" }, PROVENANCE);
    expect(done[0]).toMatchObject({ state: "done", display: { kind: "translated", text: "Hecho." }, provenance: PROVENANCE });
    const failed = applyFailed(done, 8, "engineUnavailable");
    expect(failed[1]).toMatchObject({ state: "failed", failure: "engineUnavailable" });
  });
});

const SOURCE_GRID = JSON.stringify({ header_rows: 1, rows: [[{ text: "Design" }], [{ text: "410" }]] });
const SPANISH_GRID = JSON.stringify({ header_rows: 1, rows: [[{ text: "Diseño" }], [{ text: "410" }]] });

describe("tables and figures", () => {
  it("maps a table block to a table with its parsed grids", () => {
    const table: BlockDto = { ...queued, kind: "table", source: SOURCE_GRID, state: "done", display: { kind: "translated", text: SPANISH_GRID, engine: "x" } };
    const paragraph = toParagraph(table);
    expect(paragraph.kind).toBe(BLOCK_KIND.TABLE);
    expect(paragraph.table?.source.rows[0]?.[0]?.text).toBe("Design");
    expect(paragraph.table?.translation?.rows[0]?.[0]?.text).toBe("Diseño");
  });

  it("keeps an untranslated table without a translated grid", () => {
    const paragraph = toParagraph({ ...queued, kind: "table", source: SOURCE_GRID });
    expect(paragraph.table?.translation).toBeUndefined();
  });

  it("falls back to text when a table block holds no valid grid", () => {
    const paragraph = toParagraph({ ...queued, kind: "table", source: "Design 410" });
    expect(paragraph.kind).toBe(BLOCK_KIND.TEXT);
    expect(paragraph.table).toBeUndefined();
  });

  it("gives a figure the translated caption that follows it as alt text", () => {
    const figure: BlockDto = { ...queued, id: 1, kind: "figure", source: "", state: "untranslatable" };
    const caption: BlockDto = { ...queued, id: 2, kind: "caption", source: "Figure 1: the log.", state: "done", display: { kind: "translated", text: "Figura 1: el registro.", engine: "x" } };
    const [mapped] = toParagraphs([figure, caption]);
    expect(mapped?.kind).toBe(BLOCK_KIND.FIGURE);
    expect(mapped?.figureAlt).toBe("Figura 1: el registro.");
  });

  it("uses the original caption before the figure when none follows", () => {
    const caption: BlockDto = { ...queued, id: 2, kind: "caption", source: "Figure 1: the log." };
    const figure: BlockDto = { ...queued, id: 3, kind: "figure", source: "", state: "untranslatable" };
    expect(toParagraphs([caption, figure])[1]?.figureAlt).toBe("Figure 1: the log.");
    expect(toParagraphs([figure])[0]?.figureAlt).toBeUndefined();
  });
});

describe("low OCR confidence", () => {
  const FLAG_BELOW = 0.7;
  const LOW = 0.42;

  it("flags a recognized paragraph whose confidence is below the threshold", () => {
    const [paragraph] = toParagraphs([{ ...queued, ocrConfidence: LOW }], FLAG_BELOW);

    expect(paragraph?.lowOcrConfidence).toBe(LOW);
  });

  it("leaves paragraphs at or above the threshold and text-layer paragraphs unflagged", () => {
    const paragraphs = toParagraphs(
      [
        { ...queued, ocrConfidence: FLAG_BELOW },
        { ...queued, id: 8, ocrConfidence: 0.95 },
        { ...queued, id: 9 },
      ],
      FLAG_BELOW,
    );

    expect(paragraphs.map((paragraph) => paragraph.lowOcrConfidence)).toEqual([undefined, undefined, undefined]);
  });

  it("flags nothing without a threshold", () => {
    const [paragraph] = toParagraphs([{ ...queued, ocrConfidence: LOW }], null);

    expect(paragraph?.lowOcrConfidence).toBeUndefined();
  });
});
