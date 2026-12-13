<script lang="ts">
  import { m } from "../../../shared/i18n";
  import { formatBytes } from "../../../shared/i18n/format";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../../shared/ui";
  import type { DiskFullDetails } from "../models-mapping";

  interface Props {
    modelName: string;
    details: DiskFullDetails;
    folder: string | null;
    onResume: () => void;
    onChooseFolder: () => void;
  }

  let { modelName, details, folder, onResume, onChooseFolder }: Props = $props();

  const PERCENT = 100;

  const body = $derived.by(() => {
    const amounts = { name: modelName, downloaded: formatBytes(details.downloadedBytes), total: formatBytes(details.totalBytes) };
    return details.bytesToFree === null
      ? m["models.diskFull.bodyUnknown"](amounts)
      : m["models.diskFull.body"]({ ...amounts, needed: formatBytes(details.bytesToFree) });
  });
</script>

<div class="flex gap-5 rounded-panel bg-raised px-6 py-5.5 text-ink" role="alert">
  <span class="w-wick flex-none rounded-mark bg-error" aria-hidden="true"></span>
  <div class="flex min-w-0 flex-1 flex-col gap-2.5">
    <span class="text-ui-lead font-semibold">{m["models.diskFull.title"]()}</span>
    <span class="text-ui leading-ui text-muted">{body}</span>
    {#if folder}
      <span class="font-mono text-label break-all text-ink">{folder}</span>
    {/if}
    <div
      class="h-1 overflow-hidden rounded-mark bg-rule"
      role="progressbar"
      aria-label={m["models.diskFull.progress"]({ name: modelName })}
      aria-valuemin={0}
      aria-valuemax={PERCENT}
      aria-valuenow={Math.round(details.fraction * PERCENT)}
    >
      <div class="h-full bg-error" style:width={`${details.fraction * PERCENT}%`}></div>
    </div>
    <div class="flex flex-wrap gap-2.5 pt-1">
      <Button size={BUTTON_SIZE.COMPACT} variant={BUTTON_VARIANT.SECONDARY} onclick={onChooseFolder}>{m["models.diskFull.chooseFolder"]()}</Button>
      <Button size={BUTTON_SIZE.COMPACT} onclick={onResume}>{m["models.diskFull.resume"]()}</Button>
    </div>
  </div>
</div>
