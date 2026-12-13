<script lang="ts">
  import { m } from "../../shared/i18n";
  import { Callout } from "../../shared/ui";
  import { BACKGROUND_STATUS } from "./background";
  import {
    BADGE_LABEL,
    PROGRESS_TONE,
    damagedNotice,
    positionLabel,
    progressStatus,
    scannedNote,
    sizeLabel,
    type ProgressTone,
  } from "./library-mapping";
  import { SEGMENT, type LibraryDocument, type Segment } from "./types";

  interface Props {
    document: LibraryDocument;
    now: Date;
    onSelect: (documentId: string) => void;
    onStartBackground?: (documentId: string) => void;
    onPauseBackground?: (documentId: string) => void;
    onExport?: (documentId: string) => void;
    onRetranslate?: (documentId: string) => void;
    onDelete?: (documentId: string) => void;
    onRetryDamaged?: (documentId: string) => void;
  }

  let { document, now, onSelect, onStartBackground, onPauseBackground, onExport, onRetranslate, onDelete, onRetryDamaged }: Props =
    $props();

  const SEGMENT_CLASS = {
    [SEGMENT.LIT]: "bg-accent",
    [SEGMENT.UNLIT]: "bg-control",
  } as const satisfies Record<Segment, string>;

  const TONE_CLASS = {
    [PROGRESS_TONE.QUIET]: "text-muted",
    [PROGRESS_TONE.ACTIVE]: "text-ember-ink",
  } as const satisfies Record<ProgressTone, string>;

  const MIN_VALUE = 0;
  const ACTION_CLASS =
    "rounded-piece text-ink underline underline-offset-4 hover:text-accent-strong focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus";

  const status = $derived(progressStatus(document));
  const running = $derived(document.background?.status === BACKGROUND_STATUS.RUNNING);
  const paused = $derived(document.background?.status === BACKGROUND_STATUS.PAUSED);
  const damaged = $derived(document.health ? damagedNotice(document.health) : undefined);
  const scanned = $derived(document.health ? scannedNote(document.health) : undefined);
  const canTranslate = $derived(document.background?.status !== BACKGROUND_STATUS.COMPLETED && document.progress?.complete !== true);
</script>

<div class="group relative flex flex-wrap items-center gap-x-10 gap-y-3 py-7 text-ink">
  <div class="flex min-w-0 flex-1 basis-(--container-entry-main) flex-col gap-1.5">
    <span class="flex flex-wrap items-baseline gap-3">
      <button
        type="button"
        class="rounded-piece text-start font-book text-entry-title text-ink after:absolute hover:text-accent-strong after:inset-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
        onclick={() => onSelect(document.id)}
      >
        {document.title}
      </button>
      {#if document.badge}
        <span class="rounded-badge bg-chip px-2 py-0.75 font-ui text-note font-semibold text-ink-soft">{BADGE_LABEL[document.badge]()}</span>
      {/if}
    </span>
    <span class="text-ui text-muted"><span>{sizeLabel(document)}</span> <span>{positionLabel(document, now)}</span></span>
    {#if scanned}
      <span class="text-label text-muted">{scanned}</span>
    {/if}
  </div>
  <div class="flex shrink grow-0 basis-(--container-entry-progress) flex-col gap-2">
    {#if document.progress}
      <div
        class="flex h-5 items-stretch gap-0.5"
        role="progressbar"
        aria-label={m["library.item.progressLabel"]({ title: document.title })}
        aria-valuemin={MIN_VALUE}
        aria-valuemax={document.pageCount}
        aria-valuenow={document.progress.translatedPages}
      >
        {#each document.progress.segments as segment, index (index)}
          <span class={["flex-1 rounded-segment", SEGMENT_CLASS[segment]]}></span>
        {/each}
      </div>
    {/if}
    <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 text-label">
      {#if status}
        <span class={TONE_CLASS[status.tone]}>{status.label}</span>
      {/if}
      <span
        class="relative z-10 ms-auto flex gap-4 font-semibold opacity-0 group-focus-within:opacity-100 group-hover:opacity-100"
        role="group"
        aria-label={m["library.item.actions"]({ title: document.title })}
      >
        {#if onStartBackground && onPauseBackground}
          {#if running}
            <button type="button" class={ACTION_CLASS} onclick={() => onPauseBackground(document.id)}>{m["background.action.pause"]()}</button>
          {:else if paused}
            <button type="button" class={ACTION_CLASS} onclick={() => onStartBackground(document.id)}>{m["background.action.resume"]()}</button>
          {:else if canTranslate}
            <button type="button" class={ACTION_CLASS} onclick={() => onStartBackground(document.id)}>{m["background.action.start"]()}</button>
          {/if}
        {/if}
        {#if onExport}
          <button type="button" class={ACTION_CLASS} onclick={() => onExport(document.id)}>{m["library.item.export"]()}</button>
        {/if}
        {#if onRetranslate}
          <button type="button" class={ACTION_CLASS} onclick={() => onRetranslate(document.id)}>{m["library.item.retranslate"]()}</button>
        {/if}
        {#if onDelete}
          <button type="button" class={ACTION_CLASS} onclick={() => onDelete(document.id)}>{m["library.item.delete"]()}</button>
        {/if}
      </span>
    </div>
  </div>
  {#if damaged}
    <div class="relative z-10 basis-full">
      <Callout
        title={damaged.title}
        body={damaged.body}
        actionLabel={m["library.health.retry"]()}
        onAction={onRetryDamaged ? () => onRetryDamaged(document.id) : undefined}
      />
    </div>
  {/if}
</div>
