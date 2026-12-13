<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_VARIANT, Button, Wick } from "../../shared/ui";
  import { BOOK_TABLE_CLASS } from "./book-table-style";
  import { PARAGRAPH_CLASS } from "./paragraph-style";
  import { bodyRows, headerRows, numericColumns, type TableGrid } from "./table-grid";
  import { PARAGRAPH_STATE, type ParagraphState, type ReaderTable } from "./types";

  interface Props {
    id: string;
    table: ReaderTable;
    paragraphState: ParagraphState;
    sourceLang: string;
    targetLang: string;
    wickAnimated?: boolean;
    focused?: boolean;
    originalOpen?: boolean;
    onRetry: (paragraphId: string) => void;
    onEdit?: (paragraphId: string) => void;
  }

  let {
    id,
    table,
    paragraphState,
    sourceLang,
    targetLang,
    wickAnimated = true,
    focused = false,
    originalOpen = $bindable(false),
    onRetry,
    onEdit,
  }: Props = $props();

  const TRANSLATION_VISIBLE_STATES: ReadonlySet<ParagraphState> = new Set([
    PARAGRAPH_STATE.TRANSLATED,
    PARAGRAPH_STATE.EDITED,
    PARAGRAPH_STATE.STALE,
  ]);

  let root: HTMLDivElement | undefined = $state();

  $effect(() => {
    if (focused) {
      root?.focus();
    }
  });

  const originalId = $props.id();
  const translation = $derived(TRANSLATION_VISIBLE_STATES.has(paragraphState) ? table.translation : undefined);
  const showsOriginal = $derived(translation !== undefined && originalOpen);

  function togglesOnClick(node: HTMLElement) {
    node.addEventListener("click", toggleOriginal);
    return () => node.removeEventListener("click", toggleOriginal);
  }

  function toggleOriginal() {
    if (translation !== undefined) {
      originalOpen = !originalOpen;
    }
  }
</script>

{#snippet grid(shown: TableGrid, lang: string, label: string, tone: string)}
  {@const numeric = numericColumns(shown)}
  <div class={BOOK_TABLE_CLASS.scroller}>
    <table class={[BOOK_TABLE_CLASS.table, tone]} {lang} aria-label={label}>
      {#if headerRows(shown).length > 0}
        <thead>
          {#each headerRows(shown) as row, rowIndex (rowIndex)}
            <tr>
              {#each row as cell, column (column)}
                <th scope="col" class={[BOOK_TABLE_CLASS.head, numeric.has(column) && BOOK_TABLE_CLASS.numeric]}>{cell.text}</th>
              {/each}
            </tr>
          {/each}
        </thead>
      {/if}
      <tbody>
        {#each bodyRows(shown) as row, rowIndex (rowIndex)}
          <tr>
            {#each row as cell, column (column)}
              <td class={[BOOK_TABLE_CLASS.cell, numeric.has(column) && BOOK_TABLE_CLASS.numeric]}>{cell.text}</td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/snippet}

<div
  bind:this={root}
  class={[PARAGRAPH_CLASS.block, focused && PARAGRAPH_CLASS.focused]}
  tabindex="-1"
>
  <Wick state={paragraphState} animated={wickAnimated} />
  <div class={PARAGRAPH_CLASS.content}>
    {#if translation !== undefined}
      <div {@attach togglesOnClick}>
        {@render grid(translation, targetLang, m["reader.table.label"](), BOOK_TABLE_CLASS.translation)}
      </div>
      <div class={PARAGRAPH_CLASS.actions}>
        <Button
          variant={BUTTON_VARIANT.TEXT}
          aria-expanded={originalOpen}
          aria-controls={originalId}
          onclick={toggleOriginal}>{originalOpen ? m["reader.table.hideOriginal"]() : m["reader.table.showOriginal"]()}</Button
        >
        {#if onEdit}
          <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onEdit(id)}>{m["reader.paragraph.edit"]()}</Button>
        {/if}
      </div>
    {:else}
      {@render grid(table.source, sourceLang, m["reader.table.label"](), BOOK_TABLE_CLASS.source)}
    {/if}

    {#if showsOriginal}
      <div id={originalId} class={BOOK_TABLE_CLASS.original}>
        {@render grid(table.source, sourceLang, m["reader.table.original"](), BOOK_TABLE_CLASS.source)}
      </div>
    {/if}

    {#if paragraphState === PARAGRAPH_STATE.STALE}
      <span class={PARAGRAPH_CLASS.note}>{m["reader.paragraph.staleNote"]()}</span>
    {:else if paragraphState === PARAGRAPH_STATE.ERROR}
      <span class={PARAGRAPH_CLASS.errorMessage}>{m["reader.table.error"]()}</span>
      <div class={PARAGRAPH_CLASS.actions}>
        <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onRetry(id)}>{m["reader.paragraph.retry"]()}</Button>
      </div>
    {/if}
  </div>
</div>
