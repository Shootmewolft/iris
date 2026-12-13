<script lang="ts">
  import { languageName, m } from "../../shared/i18n";
  import { formatBytes } from "../../shared/i18n/format";
  import type { ModelDto } from "../../shared/ipc";
  import { BUTTON_SIZE, BUTTON_SIZE_CLASS, BUTTON_VARIANT, Button } from "../../shared/ui";
  import DownloadProgress from "./DownloadProgress.svelte";
  import { modelActions, splitQuant } from "./models-mapping";
  import { CELL_CLASS, MODEL_TABLE, type ModelTableKind } from "./tables/model-table";
  import { LICENSE_LABEL, TIER_TITLE } from "./tier-labels";
  import { MODEL_ACTION, MODEL_ROLE, type ModelAction } from "./types";

  interface Props {
    model: ModelDto;
    table: ModelTableKind;
    onAction: (modelId: string, action: ModelAction) => void;
  }

  let { model, table, onAction }: Props = $props();

  const QUIET_PILL_CLASS = [
    "inline-flex items-center justify-center rounded-pill border-(length:--control-border) border-control font-ui font-semibold whitespace-nowrap text-muted enabled:hover:border-ink enabled:hover:text-ink",
    BUTTON_SIZE_CLASS[BUTTON_SIZE.COMPACT],
  ];

  const TEXT_ACTIONS: readonly ModelAction[] = [MODEL_ACTION.PREFER, MODEL_ACTION.REMOVE, MODEL_ACTION.CANCEL];

  const parts = $derived(splitQuant(model.displayName));
  const actions = $derived(modelActions(model));
  const aboveHardware = $derived(table === MODEL_TABLE.CATALOG && !model.fits);

  function actionLabel(action: ModelAction): string {
    switch (action) {
      case MODEL_ACTION.DOWNLOAD:
        return model.fits ? m["models.action.download"]() : m["models.action.downloadAnyway"]();
      case MODEL_ACTION.RESUME:
        return m["models.action.resume"]();
      case MODEL_ACTION.CANCEL:
        return m["models.action.cancel"]();
      case MODEL_ACTION.REMOVE:
        return m["models.action.remove"]();
      case MODEL_ACTION.PREFER:
        return m["models.action.use"]();
    }
  }
</script>

<tr class="group">
  <th scope="row" class={[CELL_CLASS, "text-start font-semibold"]}>
    <span class="flex flex-wrap items-baseline gap-x-2">
      <span>{parts.name}</span>
      {#if parts.quant}
        <span class="font-mono text-label font-normal text-muted">{parts.quant}</span>
      {/if}
    </span>
    <span class="mt-1 flex flex-col gap-0.5 text-label font-normal text-muted">
      {#if aboveHardware}
        <span class="text-ember-ink">{m["models.catalog.slow"]()}</span>
      {/if}
      {#each model.pairs ?? [] as pair (pair.source + pair.target)}
        <span class={model.supportsPair ? undefined : "text-ember-ink"}>
          {m["models.pairOnly"]({ source: languageName(pair.source), target: languageName(pair.target) })}
        </span>
      {/each}
      {#if model.role === MODEL_ROLE.ALTERNATIVE}
        <span>{m["models.role.alternative"]()}</span>
      {/if}
      <span>{LICENSE_LABEL[model.license]()}</span>
      {#if model.attributionRequired}
        <span>{m["models.attribution"]()}</span>
      {/if}
    </span>
    <span class="mt-2 block empty:hidden">
      <DownloadProgress name={model.displayName} sizeBytes={model.sizeBytes} state={model.state} />
    </span>
  </th>
  <td class={CELL_CLASS}>{TIER_TITLE[model.tier]()}</td>
  <td class={CELL_CLASS}>{formatBytes(model.sizeBytes)}</td>
  <td class={[CELL_CLASS, "text-end"]}>
    <span class="inline-flex flex-wrap items-center justify-end gap-x-4 gap-y-2">
      {#if model.active}
        <span class="font-semibold text-accent-strong">{m["models.state.inUse"]()}</span>
      {:else if model.preferred}
        <span class="font-semibold text-muted">{m["models.state.preferred"]()}</span>
      {/if}
      {#each actions as action (action)}
        {#if TEXT_ACTIONS.includes(action)}
          <span class={action === MODEL_ACTION.PREFER ? "text-accent" : "text-muted"}>
            <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onAction(model.id, action)}>{actionLabel(action)}</Button>
          </span>
        {:else if aboveHardware}
          <button type="button" class={QUIET_PILL_CLASS} onclick={() => onAction(model.id, action)}>{actionLabel(action)}</button>
        {:else}
          <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={() => onAction(model.id, action)}>
            {actionLabel(action)}
          </Button>
        {/if}
      {/each}
    </span>
  </td>
</tr>
