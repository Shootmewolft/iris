<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { BACKGROUND_STATUS, BACKGROUND_STATUS_LABEL, backgroundLabel, completedFraction, type BackgroundView } from "./background";

  interface Props {
    progress?: BackgroundView;
    onStart: () => void;
    onPause: () => void;
  }

  let { progress, onStart, onPause }: Props = $props();

  const PERCENT = 100;
  const MIN_VALUE = 0;
  const width = $derived(progress ? `${Math.round(completedFraction(progress) * PERCENT)}%` : undefined);
</script>

<div class="flex w-full flex-wrap items-center gap-3 font-ui text-label text-muted">
  {#if progress}
    <div
      class="h-wick w-40 flex-none overflow-hidden rounded-mark bg-control"
      role="progressbar"
      aria-label={m["background.progressLabel"]()}
      aria-valuemin={MIN_VALUE}
      aria-valuemax={progress.total}
      aria-valuenow={progress.translated}
      aria-valuetext={backgroundLabel(progress)}
    >
      <div class={["h-full", progress.status === BACKGROUND_STATUS.RUNNING ? "bg-ember" : "bg-accent"]} style:width></div>
    </div>
    <span>{backgroundLabel(progress)}</span>
    <span>{BACKGROUND_STATUS_LABEL[progress.status]()}</span>
    {#if progress.status === BACKGROUND_STATUS.RUNNING}
      <Button variant={BUTTON_VARIANT.TEXT} size={BUTTON_SIZE.COMPACT} onclick={onPause}>{m["background.action.pause"]()}</Button>
    {:else if progress.status === BACKGROUND_STATUS.PAUSED}
      <Button variant={BUTTON_VARIANT.TEXT} size={BUTTON_SIZE.COMPACT} onclick={onStart}>{m["background.action.resume"]()}</Button>
    {/if}
  {:else}
    <Button variant={BUTTON_VARIANT.TEXT} size={BUTTON_SIZE.COMPACT} onclick={onStart}>{m["background.action.start"]()}</Button>
  {/if}
</div>
