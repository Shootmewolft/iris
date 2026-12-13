import { commands, type SearchScopeDto } from "../../shared/ipc";
import { SEARCH_DEBOUNCE_MS, isSearchable, searchNotice, toSearchItem, type SearchItem } from "./search-mapping";

export class SearchState {
  items = $state<readonly SearchItem[]>([]);
  notice = $state<string | undefined>(undefined);
  searched = $state(false);
  #request = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #delayMs: number;

  constructor(delayMs: number = SEARCH_DEBOUNCE_MS) {
    this.#delayMs = delayMs;
  }

  schedule(scope: SearchScopeDto, query: string): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.run(scope, query), this.#delayMs);
  }

  async run(scope: SearchScopeDto, query: string): Promise<void> {
    const request = ++this.#request;
    if (!isSearchable(query)) {
      this.items = [];
      this.notice = undefined;
      this.searched = false;
      return;
    }
    try {
      const results = await commands.searchRun(scope, query);
      if (request === this.#request) {
        this.items = results.hits.map(toSearchItem);
        this.notice = searchNotice(results);
        this.searched = true;
      }
    } catch {
      if (request === this.#request) {
        this.items = [];
        this.searched = true;
      }
    }
  }

  clear(): void {
    clearTimeout(this.#timer);
    this.#request += 1;
    this.items = [];
    this.notice = undefined;
    this.searched = false;
  }
}
