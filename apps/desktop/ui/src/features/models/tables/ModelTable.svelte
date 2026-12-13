<script lang="ts">
  import { m } from "../../../shared/i18n";
  import type { ModelDto } from "../../../shared/ipc";
  import ModelRow from "../ModelRow.svelte";
  import type { ModelAction } from "../types";
  import { CELL_CLASS, HEADER_CELL_CLASS, type ModelTableKind } from "./model-table";

  interface Props {
    title: string;
    table: ModelTableKind;
    models: readonly ModelDto[];
    emptyText: string;
    onAction: (modelId: string, action: ModelAction) => void;
  }

  let { title, table, models, emptyText, onAction }: Props = $props();

  const COLUMN_COUNT = 4;
  const headingId = $props.id();
</script>

<section class="flex flex-col gap-4">
  <h2 id={headingId} class="m-0 font-book text-entry-title font-medium">{title}</h2>
  <table class="w-full border-separate border-spacing-0" aria-labelledby={headingId}>
    <thead>
      <tr>
        <th scope="col" class={[HEADER_CELL_CLASS, "w-21/50"]}>{m["models.table.model"]()}</th>
        <th scope="col" class={[HEADER_CELL_CLASS, "w-9/50"]}>{m["models.table.tier"]()}</th>
        <th scope="col" class={[HEADER_CELL_CLASS, "w-3/20"]}>{m["models.table.size"]()}</th>
        <th scope="col" class={[HEADER_CELL_CLASS, "w-1/4"]}><span class="sr-only">{m["models.table.actions"]()}</span></th>
      </tr>
    </thead>
    <tbody>
      {#each models as model (model.id)}
        <ModelRow {model} {table} {onAction} />
      {:else}
        <tr class="group">
          <td class={[CELL_CLASS, "text-muted"]} colspan={COLUMN_COUNT}>{emptyText}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>
