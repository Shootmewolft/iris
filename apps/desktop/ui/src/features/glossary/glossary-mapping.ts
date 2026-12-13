import type { GlossaryEntryDto, RenderingDto, TermDraftDto, TermRefDto, TermScopeDto } from "../../shared/ipc";

export const TERM_SCOPE = {
  GLOBAL: "global",
  DOCUMENT: "document",
} as const satisfies Record<string, TermScopeDto>;

export type TermScope = TermScopeDto;

export const RENDERING_KIND = {
  TRANSLATE: "translate",
  KEEP_ORIGINAL: "keepOriginal",
} as const satisfies Record<string, RenderingDto["kind"]>;

export interface GlossaryRow {
  readonly id: string;
  readonly source: string;
  readonly translation?: string;
  readonly scope: TermScope;
  readonly paragraphs: number;
  readonly overridden: boolean;
}

export interface TermValues {
  readonly source: string;
  readonly translation: string;
  readonly keepOriginal: boolean;
  readonly scope: TermScope;
}

const ID_SEPARATOR = ":";
const NO_TRANSLATION = "";

export const EMPTY_TERM: TermValues = { source: "", translation: NO_TRANSLATION, keepOriginal: false, scope: TERM_SCOPE.DOCUMENT };

export function toGlossaryRow(entry: GlossaryEntryDto): GlossaryRow {
  return {
    id: rowIdOf(entry.scope, entry.source),
    source: entry.source,
    translation: entry.rendering.kind === RENDERING_KIND.TRANSLATE ? entry.rendering.text : undefined,
    scope: entry.scope,
    paragraphs: entry.paragraphs,
    overridden: entry.overridden,
  };
}

export function isBlankTerm(values: TermValues): boolean {
  return values.source.trim() === "" || (!values.keepOriginal && values.translation.trim() === "");
}

export function termRef(row: GlossaryRow): TermRefDto {
  return { scope: row.scope, source: row.source };
}

export function toTermDraft(values: TermValues, replacing?: GlossaryRow): TermDraftDto {
  const rendering: RenderingDto = values.keepOriginal
    ? { kind: RENDERING_KIND.KEEP_ORIGINAL }
    : { kind: RENDERING_KIND.TRANSLATE, text: values.translation.trim() };
  return {
    scope: values.scope,
    source: values.source.trim(),
    rendering,
    replacing: replacing ? termRef(replacing) : null,
  };
}

export function valuesOf(row: GlossaryRow): TermValues {
  return {
    source: row.source,
    translation: row.translation ?? NO_TRANSLATION,
    keepOriginal: row.translation === undefined,
    scope: row.scope,
  };
}

export function rowIdOf(scope: TermScope, source: string): string {
  return [scope, source.trim().toLocaleLowerCase()].join(ID_SEPARATOR);
}

export function rowsInScope(rows: readonly GlossaryRow[], scope: TermScope): GlossaryRow[] {
  return rows.filter((row) => row.scope === scope);
}

export function rowsMatching(rows: readonly GlossaryRow[], query: string): GlossaryRow[] {
  const needle = query.trim().toLocaleLowerCase();
  if (needle === "") {
    return [...rows];
  }
  return rows.filter((row) => [row.source, row.translation ?? NO_TRANSLATION].some((text) => text.toLocaleLowerCase().includes(needle)));
}

export function toDocumentNumber(documentId: string | null): number | null {
  return documentId === null ? null : Number(documentId);
}
