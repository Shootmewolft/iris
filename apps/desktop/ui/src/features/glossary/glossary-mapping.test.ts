import type { GlossaryEntryDto } from "../../shared/ipc";
import {
  TERM_SCOPE,
  isBlankTerm,
  rowIdOf,
  rowsInScope,
  rowsMatching,
  toDocumentNumber,
  termRef,
  toGlossaryRow,
  toTermDraft,
  valuesOf,
  type GlossaryRow,
} from "./glossary-mapping";

const TRANSLATED: GlossaryEntryDto = {
  source: "storage engine",
  rendering: { kind: "translate", text: "motor de almacenamiento" },
  scope: "document",
  paragraphs: 48,
  overridden: false,
};

const KEPT: GlossaryEntryDto = {
  source: "closure",
  rendering: { kind: "keepOriginal" },
  scope: "global",
  paragraphs: 9,
  overridden: true,
};

describe("glossary mapping", () => {
  it("maps a translated term to a row", () => {
    expect(toGlossaryRow(TRANSLATED)).toEqual({
      id: "document:storage engine",
      source: "storage engine",
      translation: "motor de almacenamiento",
      scope: TERM_SCOPE.DOCUMENT,
      paragraphs: 48,
      overridden: false,
    });
  });

  it("maps a keep-original term to a row without translation", () => {
    expect(toGlossaryRow(KEPT)).toMatchObject({ id: "global:closure", translation: undefined, overridden: true });
  });

  it("builds a translate draft with trimmed text", () => {
    expect(toTermDraft({ source: " log ", translation: " registro ", keepOriginal: false, scope: TERM_SCOPE.GLOBAL })).toEqual({
      scope: TERM_SCOPE.GLOBAL,
      source: "log",
      rendering: { kind: "translate", text: "registro" },
      replacing: null,
    });
  });

  it("builds a keep-original draft that replaces the edited row", () => {
    const row = toGlossaryRow(TRANSLATED);
    expect(toTermDraft({ source: "storage engine", translation: "", keepOriginal: true, scope: TERM_SCOPE.GLOBAL }, row)).toEqual({
      scope: TERM_SCOPE.GLOBAL,
      source: "storage engine",
      rendering: { kind: "keepOriginal" },
      replacing: { scope: TERM_SCOPE.DOCUMENT, source: "storage engine" },
    });
  });

  it("treats a missing source or translation as blank unless kept original", () => {
    expect(isBlankTerm({ source: "  ", translation: "x", keepOriginal: false, scope: TERM_SCOPE.GLOBAL })).toBe(true);
    expect(isBlankTerm({ source: "log", translation: " ", keepOriginal: false, scope: TERM_SCOPE.GLOBAL })).toBe(true);
    expect(isBlankTerm({ source: "log", translation: "", keepOriginal: true, scope: TERM_SCOPE.GLOBAL })).toBe(false);
  });

  it("refers to a row by scope and source and restores its form values", () => {
    const row: GlossaryRow = toGlossaryRow(KEPT);
    expect(termRef(row)).toEqual({ scope: TERM_SCOPE.GLOBAL, source: "closure" });
    expect(valuesOf(row)).toEqual({ source: "closure", translation: "", keepOriginal: true, scope: TERM_SCOPE.GLOBAL });
  });

  it("filters rows by scope", () => {
    const rows = [toGlossaryRow(TRANSLATED), toGlossaryRow(KEPT)];
    expect(rowsInScope(rows, TERM_SCOPE.GLOBAL).map((row) => row.source)).toEqual(["closure"]);
    expect(rowsInScope(rows, TERM_SCOPE.DOCUMENT).map((row) => row.source)).toEqual(["storage engine"]);
  });

  it("filters rows by a query on the original or the translation, ignoring case and blanks", () => {
    const rows = [toGlossaryRow(TRANSLATED), toGlossaryRow(KEPT)];
    expect(rowsMatching(rows, "  CLOS ").map((row) => row.source)).toEqual(["closure"]);
    expect(rowsMatching(rows, "almacenamiento").map((row) => row.source)).toEqual(["storage engine"]);
    expect(rowsMatching(rows, "   ")).toHaveLength(2);
    expect(rowsMatching(rows, "replica")).toHaveLength(0);
  });

  it("identifies a row by its scope and lowercased source", () => {
    expect(rowIdOf(TERM_SCOPE.DOCUMENT, "Storage Engine")).toBe(toGlossaryRow(TRANSLATED).id);
  });

  it("reads the document id given by the shell", () => {
    expect(toDocumentNumber("12")).toBe(12);
    expect(toDocumentNumber(null)).toBeNull();
  });
});
