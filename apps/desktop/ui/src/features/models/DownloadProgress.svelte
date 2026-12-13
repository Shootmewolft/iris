<script lang="ts">
  import { m } from "../../shared/i18n";
  import { formatBytes, formatPercent } from "../../shared/i18n/format";
  import type { ModelStateDto } from "../../shared/ipc";
  import { downloadedFraction } from "./models-mapping";

  interface Props {
    name: string;
    sizeBytes: number;
    state: ModelStateDto;
  }

  let { name, sizeBytes, state }: Props = $props();

  const PERCENT = 100;

  const fraction = $derived(downloadedFraction(state, sizeBytes));
  const downloaded = $derived(fraction === null ? 0 : Math.round(fraction * sizeBytes));
</script>

{#if fraction !== null}
  <div class="flex flex-col gap-1">
    <div
      class="h-1 w-full overflow-hidden rounded-mark bg-unlit"
      role="progressbar"
      aria-label={m["models.progress.label"]({ name })}
      aria-valuemin={0}
      aria-valuemax={PERCENT}
      aria-valuenow={Math.round(fraction * PERCENT)}
    >
      <div class="h-full bg-accent" style:width={`${fraction * PERCENT}%`}></div>
    </div>
    <span class="text-label text-muted">
      {m["models.progress"]({
        downloaded: formatBytes(downloaded),
        total: formatBytes(sizeBytes),
        percent: formatPercent(fraction),
      })}
    </span>
  </div>
{/if}
