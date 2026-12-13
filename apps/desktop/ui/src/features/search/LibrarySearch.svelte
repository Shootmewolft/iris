<script lang="ts">
  import { onDestroy } from "svelte";
  import { m } from "../../shared/i18n";
  import { SEARCH_SCOPE_LIBRARY } from "./search-scope";
  import { isSearchable, libraryHitLabel, type SearchItem } from "./search-mapping";
  import { SearchState } from "./search.svelte";
  import SnippetText from "./SnippetText.svelte";

  interface Props {
    query: string;
    onOpen: (item: SearchItem) => void;
    search?: SearchState;
  }

  let { query, onOpen, search = new SearchState() }: Props = $props();

  const headingId = $props.id();
  const active = $derived(isSearchable(query));

  $effect(() => {
    if (isSearchable(query)) {
      search.schedule(SEARCH_SCOPE_LIBRARY, query);
    } else {
      search.clear();
    }
  });

  onDestroy(() => search.clear());
</script>

{#if active && (search.searched || search.items.length > 0)}
  <section class="flex flex-col gap-3" aria-labelledby={headingId}>
    <h2 id={headingId} class="m-0 font-ui text-label font-semibold text-muted">{m["library.search.textHits"]()}</h2>
    {#if search.notice}
      <p class="m-0 font-ui text-label text-muted">{search.notice}</p>
    {/if}
    {#if search.items.length > 0}
      <ul class="m-0 flex list-none flex-col p-0" aria-label={m["search.library.results"]()}>
        {#each search.items as item (item.id)}
          <li class="border-t border-rule">
            <button
              type="button"
              class="flex w-full flex-col items-start gap-1 rounded-piece px-2 py-3 text-start text-ink hover:bg-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
              onclick={() => onOpen(item)}
            >
              <span class="font-ui text-label text-muted">{libraryHitLabel(item)}</span>
              <span class="font-book text-original"><SnippetText snippet={item.snippet} /></span>
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="m-0 font-ui text-ui text-muted" role="status">{m["search.library.empty"]()}</p>
    {/if}
  </section>
{/if}
