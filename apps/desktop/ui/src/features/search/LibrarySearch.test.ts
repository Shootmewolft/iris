import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { commands, type SearchResultsDto } from "../../shared/ipc";
import LibrarySearch from "./LibrarySearch.svelte";
import { MATCH_SIDE } from "./search-mapping";
import { SEARCH_SCOPE_LIBRARY } from "./search-scope";
import { SearchState } from "./search.svelte";

vi.mock("../../shared/ipc", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../shared/ipc")>();
  return { ...actual, commands: { searchRun: vi.fn() } };
});

const NO_DELAY = 0;
const RESULTS = {
  hits: [
    {
      document: { id: 3, title: "Datos", fileName: "datos.pdf" },
      section: 4,
      blockId: 40,
      side: MATCH_SIDE.TRANSLATION,
      snippet: { before: "El ", matched: "motor", after: " guarda", clippedStart: false, clippedEnd: false },
    },
  ],
  indexedSections: 2,
  totalSections: 9,
} as unknown as SearchResultsDto;

describe("LibrarySearch", () => {
  it("searches the whole library for the header query and opens a result at its paragraph", async () => {
    vi.mocked(commands.searchRun).mockResolvedValue(RESULTS);
    const onOpen = vi.fn();
    render(LibrarySearch, { query: "MOTOR", onOpen, search: new SearchState(NO_DELAY) });

    expect(screen.queryByRole("searchbox")).not.toBeInTheDocument();
    const result = await screen.findByRole("button", { name: /motor/ });

    expect(commands.searchRun).toHaveBeenLastCalledWith(SEARCH_SCOPE_LIBRARY, "MOTOR");
    expect(result).toHaveTextContent(m["search.library.hitTranslation"]({ title: "Datos", page: 5 }));
    expect(screen.getByText(m["search.notice.partial"]({ indexed: 2, total: 9 }))).toBeInTheDocument();
    await userEvent.click(result);
    expect(onOpen).toHaveBeenCalledWith(expect.objectContaining({ documentId: 3, section: 4, paragraphId: "40" }));
  });

  it("shows nothing and does not search while the query is too short", async () => {
    vi.mocked(commands.searchRun).mockClear();
    render(LibrarySearch, { query: "m", onOpen: vi.fn(), search: new SearchState(NO_DELAY) });

    await new Promise((resolve) => setTimeout(resolve, NO_DELAY));

    expect(commands.searchRun).not.toHaveBeenCalled();
    expect(screen.queryByText(m["library.search.textHits"]())).not.toBeInTheDocument();
  });
});
