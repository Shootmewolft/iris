import { m } from "../../shared/i18n";
import type { MatchSideDto, SearchHitDto, SearchResultsDto, SnippetDto } from "../../shared/ipc";

export const MATCH_SIDE = {
  ORIGINAL: "original",
  TRANSLATION: "translation",
} as const satisfies Record<string, MatchSideDto>;

export type MatchSide = (typeof MATCH_SIDE)[keyof typeof MATCH_SIDE];

export const MIN_QUERY_LENGTH = 2;
export const SEARCH_DEBOUNCE_MS = 200;

const PAGE_OFFSET = 1;
const ID_SEPARATOR = "-";

export interface SearchItem {
  readonly id: string;
  readonly documentId: number;
  readonly documentTitle: string;
  readonly section: number;
  readonly page: number;
  readonly paragraphId: string;
  readonly side: MatchSide;
  readonly snippet: SnippetDto;
}

export function toSearchItem(hit: SearchHitDto): SearchItem {
  return {
    id: [hit.document.id, hit.blockId, hit.side].join(ID_SEPARATOR),
    documentId: hit.document.id,
    documentTitle: hit.document.title ?? hit.document.fileName,
    section: hit.section,
    page: hit.section + PAGE_OFFSET,
    paragraphId: String(hit.blockId),
    side: hit.side,
    snippet: hit.snippet,
  };
}

export function searchNotice(results: Pick<SearchResultsDto, "indexedSections" | "totalSections">): string | undefined {
  return results.indexedSections < results.totalSections
    ? m["search.notice.partial"]({ indexed: results.indexedSections, total: results.totalSections })
    : undefined;
}

export function hitHint(item: SearchItem): string {
  return item.side === MATCH_SIDE.ORIGINAL ? m["search.hit.original"]({ page: item.page }) : m["search.hit.translation"]({ page: item.page });
}

export function libraryHitLabel(item: SearchItem): string {
  const values = { title: item.documentTitle, page: item.page };
  return item.side === MATCH_SIDE.ORIGINAL ? m["search.library.hitOriginal"](values) : m["search.library.hitTranslation"](values);
}

export function isSearchable(query: string): boolean {
  return query.trim().length >= MIN_QUERY_LENGTH;
}
