import type { SearchScopeDto } from "../../shared/ipc";

export const SEARCH_SCOPE_KIND = {
  DOCUMENT: "document",
  LIBRARY: "library",
} as const satisfies Record<string, SearchScopeDto["kind"]>;

export const SEARCH_SCOPE_LIBRARY: SearchScopeDto = { kind: SEARCH_SCOPE_KIND.LIBRARY };

export function documentScope(documentId: number): SearchScopeDto {
  return { kind: SEARCH_SCOPE_KIND.DOCUMENT, documentId };
}
