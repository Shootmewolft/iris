<script lang="ts">
  import { m } from "../../shared/i18n";
  import { ERROR_CODE, type ErrorCode, type ExportSummaryDto, type SectionOverviewDto } from "../../shared/ipc";
  import { BUTTON_VARIANT, Button, CALLOUT_TONE, Callout, Dialog } from "../../shared/ui";
  import { DIALOG_SIZE } from "../../shared/ui/molecules/dialog";
  import { LAYOUT_LABEL, MISSING_LABEL, TARGET_LABEL } from "./export-labels";
  import {
    EXPORT_LAYOUT,
    EXPORT_LAYOUT_ORDER,
    EXPORT_RANGE,
    EXPORT_TARGET,
    MISSING_POLICY,
    MISSING_POLICY_ORDER,
    RANGE_KIND,
    exportRange,
    missingPages,
    type ExportChapter,
    type ExportLayout,
    type ExportRangeChoice,
    type ExportTarget,
    type MissingPolicy,
  } from "./export-options";
  import { EXPORT_PHASE, type ExportChoices, type ExportPhase, type ExportProgress } from "./export.svelte";

  interface Props {
    targets: readonly ExportTarget[];
    phase: ExportPhase;
    title?: string;
    chapter?: ExportChapter;
    sections?: readonly SectionOverviewDto[];
    summary?: ExportSummaryDto;
    path?: string;
    failure?: ErrorCode;
    progress?: ExportProgress;
    onExport: (choices: ExportChoices) => void;
    onRetry: () => void;
    onClose: () => void;
  }

  let { targets, phase, title, chapter, sections = [], summary, path, failure, progress, onExport, onRetry, onClose }: Props = $props();

  const NONE = 0;
  const FIRST_PAGE = 1;
  const NO_PAGE = 0;
  const ID_SEPARATOR = "-";
  const GROUP_SUFFIX = { LAYOUT: "layout", MISSING: "missing" } as const;
  const WHOLE_BOOK = { kind: RANGE_KIND.WHOLE_BOOK } as const;
  const LEGEND_CLASS = "p-0 text-ui-large font-semibold";
  const OPTION_CLASS = {
    base: "flex cursor-pointer gap-3 rounded-card px-4 py-3.5",
    idle: "border-(length:--control-border) border-control",
    selected: "border-2 border-accent bg-soft",
  } as const;
  const DESCRIPTION_CLASS = {
    idle: "text-muted",
    selected: "text-accent-strong",
  } as const;
  const CHOICE_CLASS = "flex cursor-pointer items-center gap-2.5 text-ui";
  const CONTROL_CLASS = "rounded-piece border-(length:--control-border) border-control bg-raised font-ui text-ui text-ink";

  let target = $state<ExportTarget>(EXPORT_TARGET.EPUB);
  let layout = $state<ExportLayout>(EXPORT_LAYOUT.TRANSLATION_ONLY);
  let rangeChoice = $state<ExportRangeChoice>(EXPORT_RANGE.WHOLE_BOOK);
  let firstPage = $state<number>(FIRST_PAGE);
  let lastPage = $state<number | undefined>(undefined);
  let includeNotes = $state(true);
  let missing = $state<MissingPolicy>(MISSING_POLICY.TRANSLATE_FIRST);

  const formatGroup = $props.id();
  const layoutGroup = [formatGroup, GROUP_SUFFIX.LAYOUT].join(ID_SEPARATOR);
  const missingGroup = [formatGroup, GROUP_SUFFIX.MISSING].join(ID_SEPARATOR);
  const exporting = $derived(phase === EXPORT_PHASE.EXPORTING);
  const bookExport = $derived(target !== EXPORT_TARGET.SAME_FORMAT);
  const pageCount = $derived(sections.length);
  const rangeOptions = $derived(
    [
      { value: EXPORT_RANGE.WHOLE_BOOK, label: m["export.range.wholeBook"](), shown: true },
      { value: EXPORT_RANGE.CHAPTER, label: chapter ? m["export.range.chapter"]({ number: chapter.number }) : "", shown: chapter !== undefined },
      { value: EXPORT_RANGE.PAGES, label: m["export.range.pages"](), shown: pageCount > NONE },
    ].filter((option) => option.shown),
  );
  const range = $derived(
    bookExport ? exportRange(rangeChoice, { chapter, firstPage, lastPage: lastPage ?? pageCount, pageCount }) : WHOLE_BOOK,
  );
  const missingCount = $derived(bookExport && range ? missingPages(sections, range) : NONE);
  const errorBody = $derived(failure === ERROR_CODE.EXPORT_UNSUPPORTED ? m["export.error.unsupported"]() : m["export.error.body"]());
  const dialogTitle = $derived(
    phase === EXPORT_PHASE.DONE ? m["export.done.title"]() : phase === EXPORT_PHASE.QUEUED ? m["export.queued.title"]() : m["export.title"](),
  );

  function pageFrom(event: Event & { currentTarget: HTMLInputElement }): number {
    const value = event.currentTarget.valueAsNumber;
    return Number.isNaN(value) ? NO_PAGE : value;
  }

  function submit() {
    if (range) {
      onExport({ target, layout, range, includeNotes, missing });
    }
  }
</script>

<Dialog title={dialogTitle} subtitle={title} size={DIALOG_SIZE.LARGE} {onClose}>
  {#if phase === EXPORT_PHASE.DONE}
    <p class="m-0 flex flex-col gap-1 text-ui">
      <span class="text-muted">{m["export.done.savedTo"]()}</span>
      <span class="font-mono text-label break-all">{path}</span>
    </p>
    {#if summary && summary.untranslated > NONE}
      <Callout
        tone={CALLOUT_TONE.WARNING}
        title={m["export.untranslated.title"]({ count: summary.untranslated })}
        body={m["export.untranslated.body"]()}
      />
    {/if}
    <div class="flex justify-end">
      <Button variant={BUTTON_VARIANT.PRIMARY} onclick={onClose}>{m["export.done.close"]()}</Button>
    </div>
  {:else if phase === EXPORT_PHASE.QUEUED}
    <p class="m-0 text-ui leading-ui text-muted">{m["export.queued.body"]()}</p>
    {#if progress}
      <p class="m-0 text-ui leading-ui text-ink" aria-live="polite">{m["export.queued.progress"](progress)}</p>
    {/if}
    <div class="flex justify-end">
      <Button variant={BUTTON_VARIANT.PRIMARY} onclick={onClose}>{m["export.done.close"]()}</Button>
    </div>
  {:else}
    <fieldset class="m-0 flex flex-col border-0 p-0" disabled={exporting}>
      <legend class={[LEGEND_CLASS, "mb-3"]}>{m["export.format.legend"]()}</legend>
      <div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
        {#each targets as option (option)}
          {@const selected = target === option}
          <label class={[OPTION_CLASS.base, selected ? OPTION_CLASS.selected : OPTION_CLASS.idle]}>
            <input type="radio" class="mt-1 accent-accent" name={formatGroup} value={option} bind:group={target} />
            <span class="flex flex-col gap-0.5">
              <span class="text-ui-large font-semibold">{TARGET_LABEL[option].title()}</span>
              <span class={["text-label", selected ? DESCRIPTION_CLASS.selected : DESCRIPTION_CLASS.idle]}>{TARGET_LABEL[option].description()}</span>
            </span>
          </label>
        {/each}
      </div>
    </fieldset>

    {#if bookExport}
      <div class="grid grid-cols-1 gap-6 sm:grid-cols-2">
        <fieldset class="m-0 flex flex-col gap-2.5 border-0 p-0" disabled={exporting}>
          <legend class={[LEGEND_CLASS, "mb-2.5"]}>{m["export.layout.legend"]()}</legend>
          {#each EXPORT_LAYOUT_ORDER as option (option)}
            <label class={CHOICE_CLASS}>
              <input type="radio" class="accent-accent" name={layoutGroup} value={option} bind:group={layout} />
              <span>{LAYOUT_LABEL[option]()}</span>
            </label>
          {/each}
        </fieldset>

        <fieldset class="m-0 flex min-w-0 flex-col gap-2.5 border-0 p-0" disabled={exporting}>
          <legend class={[LEGEND_CLASS, "mb-2.5"]}>{m["export.include.legend"]()}</legend>
          <select class={[CONTROL_CLASS, "h-10 px-2.5"]} aria-label={m["export.range.label"]()} bind:value={rangeChoice}>
            {#each rangeOptions as option (option.value)}
              <option value={option.value}>{option.label}</option>
            {/each}
          </select>
          {#if rangeChoice === EXPORT_RANGE.PAGES}
            <div class="flex gap-2.5">
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-label font-semibold">
                {m["export.range.firstPage"]()}
                <input
                  type="number"
                  class={[CONTROL_CLASS, "h-10 px-2.5"]}
                  min={FIRST_PAGE}
                  max={pageCount}
                  value={firstPage}
                  oninput={(event) => (firstPage = pageFrom(event))}
                />
              </label>
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-label font-semibold">
                {m["export.range.lastPage"]()}
                <input
                  type="number"
                  class={[CONTROL_CLASS, "h-10 px-2.5"]}
                  min={FIRST_PAGE}
                  max={pageCount}
                  value={lastPage ?? pageCount}
                  oninput={(event) => (lastPage = pageFrom(event))}
                />
              </label>
            </div>
            {#if range === undefined}
              <span class="text-label text-error-ink" role="alert">{m["export.range.invalid"]({ total: pageCount })}</span>
            {/if}
          {/if}
          <label class={CHOICE_CLASS}>
            <input type="checkbox" class="accent-accent" bind:checked={includeNotes} />
            <span>{m["export.include.notes"]()}</span>
          </label>
        </fieldset>
      </div>

      {#if missingCount > NONE}
        <div class="flex gap-4 rounded-card bg-warn-surface px-4.5 py-4">
          <span class="w-wick flex-none rounded-mark bg-ember" aria-hidden="true"></span>
          <fieldset class="m-0 flex flex-col gap-2.5 border-0 p-0" disabled={exporting}>
            <legend class="mb-2.5 p-0 text-ui font-semibold text-warn-ink">{m["export.missing.title"]({ count: missingCount })}</legend>
            {#each MISSING_POLICY_ORDER as option (option)}
              <label class={CHOICE_CLASS}>
                <input type="radio" class="accent-accent" name={missingGroup} value={option} bind:group={missing} />
                <span>{MISSING_LABEL[option]()}</span>
              </label>
            {/each}
          </fieldset>
        </div>
      {/if}
    {/if}

    {#if phase === EXPORT_PHASE.FAILED}
      <Callout title={m["export.error.title"]()} body={errorBody} actionLabel={m["export.error.retry"]()} onAction={onRetry} />
    {/if}

    {#if exporting}
      <p class="m-0 text-ui text-muted" role="status" aria-live="polite">{m["export.progress"]()}</p>
    {/if}

    <div class="flex justify-end gap-3">
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onClose}>{m["export.cancel"]()}</Button>
      <Button variant={BUTTON_VARIANT.PRIMARY} disabled={exporting || range === undefined} onclick={submit}>
        {m["export.submit"]({ format: TARGET_LABEL[target].title() })}
      </Button>
    </div>
  {/if}
</Dialog>
