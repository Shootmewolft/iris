<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_VARIANT, Button } from "../../shared/ui";
  import { requeuedLabel } from "./glossary-labels";
  import { TERM_SCOPE, type GlossaryRow, type TermScope } from "./glossary-mapping";
  import { COLUMN_WIDTH_CLASS, TABLE_CLASS } from "./glossary-style";
  import type { RecentChange } from "./glossary.svelte";

  interface Props {
    rows: readonly GlossaryRow[];
    sourceLang?: string;
    targetLang?: string;
    recentChange?: RecentChange;
    onEdit: (row: GlossaryRow) => void;
    onDelete: (row: GlossaryRow) => void;
  }

  let { rows, sourceLang, targetLang, recentChange, onEdit, onDelete }: Props = $props();

  const NOTHING_REQUEUED = 0;

  const SCOPE_LABEL: Record<TermScope, () => string> = {
    [TERM_SCOPE.DOCUMENT]: () => m["glossary.table.scopeDocument"](),
    [TERM_SCOPE.GLOBAL]: () => m["glossary.table.scopeGlobal"](),
  };

  function changeOf(row: GlossaryRow): RecentChange | undefined {
    return recentChange?.rowId === row.id && recentChange.requeued > NOTHING_REQUEUED ? recentChange : undefined;
  }
</script>

{#if rows.length > 0}
  <div class="overflow-x-auto">
    <table class={TABLE_CLASS.table} aria-label={m["glossary.table.label"]()}>
      <thead>
        <tr>
          <th scope="col" class={[TABLE_CLASS.head, COLUMN_WIDTH_CLASS.source]}>{m["glossary.table.source"]()}</th>
          <th scope="col" class={[TABLE_CLASS.head, COLUMN_WIDTH_CLASS.translation]}>{m["glossary.table.translation"]()}</th>
          <th scope="col" class={[TABLE_CLASS.head, COLUMN_WIDTH_CLASS.scope]}>{m["glossary.table.scope"]()}</th>
          <th scope="col" class={[TABLE_CLASS.head, COLUMN_WIDTH_CLASS.paragraphs]}>{m["glossary.table.paragraphs"]()}</th>
        </tr>
      </thead>
      <tbody>
        {#each rows as row (row.id)}
          {@const change = changeOf(row)}
          <tr class="group/row">
            <th scope="row" class={[TABLE_CLASS.cell, TABLE_CLASS.original]} lang={sourceLang}>{row.source}</th>
            <td class={TABLE_CLASS.cell}>
              {#if row.translation === undefined}
                <span class={TABLE_CLASS.muted}>{m["glossary.table.keptOriginal"]()}</span>
              {:else}
                <span class={TABLE_CLASS.translation} lang={targetLang}>{row.translation}</span>
              {/if}
            </td>
            <td class={TABLE_CLASS.cell}>
              <span class="flex flex-col">
                {#if change}
                  <span class={TABLE_CLASS.changed}>{requeuedLabel(change.requeued)}</span>
                {:else}
                  <span class={TABLE_CLASS.muted}>{SCOPE_LABEL[row.scope]()}</span>
                {/if}
                {#if row.overridden}
                  <span class={TABLE_CLASS.note}>{m["glossary.table.overridden"]()}</span>
                {/if}
              </span>
            </td>
            <td class={TABLE_CLASS.cell}>
              <span class={TABLE_CLASS.numericCell}>
                <span class={TABLE_CLASS.actions}>
                  <Button variant={BUTTON_VARIANT.TEXT} aria-label={m["glossary.table.edit"]({ term: row.source })} onclick={() => onEdit(row)}>
                    {m["glossary.table.editShort"]()}
                  </Button>
                  <Button variant={BUTTON_VARIANT.TEXT} aria-label={m["glossary.table.delete"]({ term: row.source })} onclick={() => onDelete(row)}>
                    {m["glossary.table.deleteShort"]()}
                  </Button>
                </span>
                <span class={TABLE_CLASS.numeric}>{row.paragraphs}</span>
              </span>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else}
  <p class="m-0 font-ui text-ui text-muted">{m["glossary.table.empty"]()}</p>
{/if}
