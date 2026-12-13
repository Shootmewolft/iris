import { m } from "../../shared/i18n";
import type { SearchHitDto } from "../../shared/ipc";
import { MATCH_SIDE, hitHint, isSearchable, libraryHitLabel, searchNotice, toSearchItem } from "./search-mapping";

const HIT = {
  document: { id: 3, title: null, fileName: "datos.pdf" },
  section: 4,
  blockId: 40,
  side: MATCH_SIDE.ORIGINAL,
  snippet: { before: "The ", matched: "engine", after: " runs", clippedStart: false, clippedEnd: true },
} as unknown as SearchHitDto;

describe("search mapping", () => {
  it("maps a hit to its page, paragraph and side", () => {
    expect(toSearchItem(HIT)).toEqual({
      id: "3-40-original",
      documentId: 3,
      documentTitle: "datos.pdf",
      section: 4,
      page: 5,
      paragraphId: "40",
      side: MATCH_SIDE.ORIGINAL,
      snippet: HIT.snippet,
    });
  });

  it("says whether the hit matched the original or the translation", () => {
    const item = toSearchItem(HIT);
    expect(hitHint(item)).toBe(m["search.hit.original"]({ page: 5 }));
    expect(hitHint({ ...item, side: MATCH_SIDE.TRANSLATION })).toBe(m["search.hit.translation"]({ page: 5 }));
    expect(libraryHitLabel(item)).toBe(m["search.library.hitOriginal"]({ title: "datos.pdf", page: 5 }));
  });

  it("warns that pages not yet read are not indexed only while coverage is partial", () => {
    expect(searchNotice({ indexedSections: 2, totalSections: 9 })).toBe(m["search.notice.partial"]({ indexed: 2, total: 9 }));
    expect(searchNotice({ indexedSections: 9, totalSections: 9 })).toBeUndefined();
  });

  it("needs at least two characters to search", () => {
    expect(isSearchable(" a ")).toBe(false);
    expect(isSearchable("ab")).toBe(true);
  });
});
