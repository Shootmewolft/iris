<script lang="ts">
  import { m } from "../../shared/i18n";
  import { KEY } from "../../shared/keyboard/keys";
  import SnippetText from "../search/SnippetText.svelte";
  import {
    PALETTE_GROUP_LABEL,
    PALETTE_GROUP_ORDER,
    paletteItems,
    type PaletteCommand,
    type PaletteItem,
    type PaletteStudy,
    type PaletteTerm,
  } from "./command-palette";
  import type { OutlineChapter } from "./overview-mapping";
  import { RESPONSIVE_CLASS } from "./reader-layout";
  import type { ReadingMode } from "./reading-mode";
  import { READER_ACTION, READER_SHORTCUTS } from "./shortcuts";
  import type { ReaderChapter } from "./types";

  interface Props {
    documentTitle: string;
    position: string;
    compactPosition: string;
    chapters: readonly OutlineChapter[];
    pageCount: number;
    mode: ReadingMode;
    canOpenSettings: boolean;
    canOpenGlossary?: boolean;
    terms?: readonly PaletteTerm[];
    canExport?: boolean;
    canRetranslateDocument?: boolean;
    study?: PaletteStudy;
    chapter?: ReaderChapter;
    searchMode?: boolean;
    open?: boolean;
    onCommand: (command: PaletteCommand) => void;
  }

  let {
    documentTitle,
    position,
    compactPosition,
    chapters,
    pageCount,
    mode,
    canOpenSettings,
    canOpenGlossary = false,
    terms = [],
    canExport = false,
    canRetranslateDocument = false,
    study,
    chapter,
    searchMode = $bindable(false),
    open = $bindable(false),
    onCommand,
  }: Props = $props();

  const FIRST_OPTION = 0;
  const STEP = 1;
  const ID_SEPARATOR = "-";
  const KBD_CLASS = "rounded-piece bg-chip px-2 py-1 font-ui text-note font-medium whitespace-nowrap text-muted";
  const ACTIVE_KBD_CLASS = "rounded-piece bg-raised px-2 py-1 font-ui text-note font-medium whitespace-nowrap text-accent-strong";
  const ROW_WICK_CLASS = { base: "h-5.5 w-wick flex-none rounded-mark", lit: "bg-accent", unlit: "bg-control" } as const;

  const baseId = $props.id();
  const listboxId = [baseId, "listbox"].join(ID_SEPARATOR);

  let query = $state("");
  let activeIndex = $state(FIRST_OPTION);
  let input: HTMLInputElement | undefined = $state();
  let trigger: HTMLButtonElement | undefined = $state();

  const items = $derived(
    paletteItems({ query, chapters, pageCount, mode, canOpenSettings, canOpenGlossary, terms, canExport, canRetranslateDocument, chapter, study: { ...study, searchOnly: searchMode } }),
  );
  const notice = $derived(searchMode || items.some((item) => item.snippet !== undefined) ? study?.searchNotice : undefined);
  const groups = $derived(
    PALETTE_GROUP_ORDER.map((group) => ({ group, items: items.filter((item) => item.group === group) })).filter(
      (entry) => entry.items.length > 0,
    ),
  );
  const active = $derived(items[Math.min(activeIndex, items.length - STEP)]);

  $effect(() => {
    if (open) {
      input?.focus();
    }
  });

  function optionId(item: PaletteItem): string {
    return [baseId, item.id].join(ID_SEPARATOR);
  }

  function close() {
    open = false;
    searchMode = false;
    query = "";
    study?.onQueryChange?.(query);
    activeIndex = FIRST_OPTION;
    trigger?.focus();
  }

  function run(item: PaletteItem) {
    close();
    onCommand(item.command);
  }

  function move(step: number) {
    if (active === undefined) {
      return;
    }
    activeIndex = (items.indexOf(active) + step + items.length) % items.length;
  }

  function handleKey(event: KeyboardEvent) {
    if (event.key === KEY.ARROW_DOWN) {
      event.preventDefault();
      move(STEP);
    } else if (event.key === KEY.ARROW_UP) {
      event.preventDefault();
      move(-STEP);
    } else if (event.key === KEY.ENTER) {
      event.preventDefault();
      if (active) {
        run(active);
      }
    } else if (event.key === KEY.ESCAPE) {
      event.preventDefault();
      close();
    } else if (event.key === KEY.TAB) {
      event.preventDefault();
    }
  }
</script>

<button
  bind:this={trigger}
  type="button"
  class="flex h-command-bar-narrow min-w-0 shrink grow-0 basis-title-bar items-center gap-2.5 rounded-panel bg-raised ps-3.5 pe-1.5 text-start shadow-floating hover:bg-chip sm:h-command-bar sm:gap-3.5 sm:ps-4 sm:pe-2"
  aria-haspopup="dialog"
  aria-keyshortcuts={READER_SHORTCUTS[READER_ACTION.PALETTE].ariaKeys}
  onclick={() => (open = true)}
>
  <span class="flex min-w-0 flex-1 items-baseline gap-3 overflow-hidden whitespace-nowrap">
    <span class="truncate font-book text-doc-title text-ink">{documentTitle}</span>
    <span class={[RESPONSIVE_CLASS.smallUpText, "text-label text-muted"]}>{position}</span>
    <span class={[RESPONSIVE_CLASS.smallOnlyText, "text-label text-muted"]}>{compactPosition}</span>
  </span>
  <kbd class={[RESPONSIVE_CLASS.smallUpText, KBD_CLASS]}>{READER_SHORTCUTS[READER_ACTION.PALETTE].label()}</kbd>
</button>

{#if open}
  <div class="fixed inset-0 z-10 flex justify-center bg-overlay px-6 pt-18" role="presentation" onclick={(event) => event.target === event.currentTarget && close()}>
    <div
      class="flex max-h-full w-full max-w-palette flex-col self-start overflow-hidden rounded-panel bg-raised font-ui text-ink shadow-dialog"
      role="dialog"
      aria-modal="true"
      aria-label={m["reader.palette.label"]()}
    >
      <div class="flex h-palette-input items-center gap-3 border-b border-rule px-5">
        <svg class="size-5 flex-none text-muted" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true">
          <circle cx="11" cy="11" r="7" />
          <path d="M20 20l-4-4" />
        </svg>
        <input
          bind:this={input}
          bind:value={query}
          class="min-w-0 flex-1 border-none bg-transparent font-ui text-book-row text-ink outline-none placeholder:text-muted"
          type="text"
          role="combobox"
          autocomplete="off"
          spellcheck="false"
          aria-label={searchMode ? m["reader.palette.searchInput"]() : m["reader.palette.input"]()}
          placeholder={searchMode ? m["reader.palette.searchInput"]() : m["reader.palette.input"]()}
          aria-expanded="true"
          aria-controls={listboxId}
          aria-activedescendant={active ? optionId(active) : undefined}
          oninput={() => {
            activeIndex = FIRST_OPTION;
            study?.onQueryChange?.(query);
          }}
          onkeydown={handleKey}
        />
        <kbd class={KBD_CLASS}>{READER_SHORTCUTS[READER_ACTION.CLOSE].label()}</kbd>
      </div>
      {#if notice}
        <p class="m-0 border-b border-rule px-5 py-2.5 text-note text-muted" role="status">{notice}</p>
      {/if}
      <div class="flex max-h-96 flex-col overflow-y-auto px-2 pt-2.5 pb-3" id={listboxId} role="listbox" aria-label={m["reader.palette.label"]()}>
        {#each groups as entry (entry.group)}
          {@const labelId = [baseId, entry.group].join(ID_SEPARATOR)}
          <div class="flex flex-col" role="group" aria-labelledby={labelId}>
            <span class="px-3.5 pt-3.5 pb-1.5 text-note font-semibold text-muted" id={labelId}>{PALETTE_GROUP_LABEL[entry.group]()}</span>
            {#each entry.items as item (item.id)}
              {@const isActive = item === active}
              <div
                class={["flex gap-3.5 rounded-card px-3.5 py-2.5", item.translation !== undefined ? "items-baseline" : "items-center", isActive && "bg-soft"]}
                id={optionId(item)}
                role="option"
                tabindex="-1"
                aria-selected={isActive}
                onmousedown={(event) => event.preventDefault()}
                onclick={() => run(item)}
                onkeydown={handleKey}
              >
                {#if item.lit !== undefined}
                  <span class={[ROW_WICK_CLASS.base, item.lit ? ROW_WICK_CLASS.lit : ROW_WICK_CLASS.unlit]} aria-hidden="true"></span>
                {/if}
                {#if item.snippet}
                  <span class="line-clamp-2 min-w-0 flex-1 font-book text-original">
                    <SnippetText snippet={item.snippet} />
                  </span>
                {:else if item.translation !== undefined}
                  <span class="font-book text-original text-accent-strong italic">{item.label}</span>
                  <span class="min-w-0 flex-1 truncate font-book text-original">{item.translation}</span>
                {:else if item.lit !== undefined}
                  <span class="min-w-0 flex-1 truncate font-book text-book-row">{item.label}</span>
                {:else}
                  <span class="min-w-0 flex-1 truncate text-ui-large">{item.label}</span>
                {/if}
                {#if item.hint}
                  <span class={["text-label whitespace-nowrap", isActive && item.lit !== undefined ? "text-accent-strong" : "text-muted"]}>{item.hint}</span>
                {/if}
                {#if item.keys}
                  <kbd class={KBD_CLASS}>{item.keys}</kbd>
                {:else if isActive}
                  <kbd class={ACTIVE_KBD_CLASS}>{READER_SHORTCUTS[READER_ACTION.CONFIRM].label()}</kbd>
                {/if}
              </div>
            {/each}
          </div>
        {:else}
          <p class="m-0 px-3.5 py-2.5 text-ui text-muted">{m["reader.palette.empty"]()}</p>
        {/each}
      </div>
      <div class="flex flex-wrap gap-5 border-t border-rule px-5 py-3 text-note text-muted">
        <span>{m["reader.palette.hintMove"]()}</span>
        <span>{m["reader.palette.hintOpen"]()}</span>
        <span>{m["reader.palette.hintClose"]()}</span>
      </div>
    </div>
  </div>
{/if}
