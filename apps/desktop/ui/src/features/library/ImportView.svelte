<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_VARIANT, Button, WICK_MOTION_CLASS, WICK_STATE, WICK_STATE_CLASS } from "../../shared/ui";
  import { IMPORT_STEP_STATE, type ImportStepState, type ImportStepView } from "./import-progress";

  interface Props {
    title: string;
    steps: readonly ImportStepView[];
    ready: boolean;
    previewUrl?: string;
    animated?: boolean;
    onStart: () => void;
    onBackground: () => void;
  }

  let { title, steps, ready, previewUrl, animated = true, onStart, onBackground }: Props = $props();

  const STEP_WICK_CLASS = {
    [IMPORT_STEP_STATE.DONE]: WICK_STATE_CLASS[WICK_STATE.TRANSLATED],
    [IMPORT_STEP_STATE.ACTIVE]: WICK_STATE_CLASS[WICK_STATE.TRANSLATING],
    [IMPORT_STEP_STATE.PENDING]: WICK_STATE_CLASS[WICK_STATE.QUEUED],
  } as const satisfies Record<ImportStepState, string>;

  const STEP_LABEL: Record<ImportStepState, () => string> = {
    [IMPORT_STEP_STATE.DONE]: () => m["library.import.step.done"](),
    [IMPORT_STEP_STATE.ACTIVE]: () => m["library.import.step.active"](),
    [IMPORT_STEP_STATE.PENDING]: () => m["library.import.step.pending"](),
  };

  const PERCENT = 100;
  const MIN_VALUE = 0;
  const MAX_VALUE = 1;
  const motionClass = $derived(animated ? WICK_MOTION_CLASS.FLICKER : WICK_MOTION_CLASS.STILL);
</script>

<div class="flex w-full justify-center pt-7 pb-16 text-ink">
  <div class="flex w-full max-w-import flex-wrap items-start gap-16">
    <figure
      class="m-0 flex shrink grow-0 basis-(--container-import-preview) rotate-(--page-tilt) flex-col gap-2.5 rounded-badge bg-raised p-6 shadow-floating"
      aria-label={m["library.import.previewLabel"]()}
    >
      <figcaption class="font-ui text-note text-muted">{m["library.import.previewPage"]()}</figcaption>
      {#if previewUrl}
        <img class="w-full" src={previewUrl} alt={m["library.import.previewLabel"]()} />
      {:else}
        <span class="aspect-3/4 w-full" aria-hidden="true"></span>
      {/if}
    </figure>

    <div class="flex flex-1 basis-(--container-import-steps) flex-col gap-8">
      <div class="flex flex-col gap-2.5">
        <h1 class="m-0 font-book text-import-title font-medium tracking-import-title">{m["library.import.title"]({ title })}</h1>
        <p class="m-0 text-ui-large leading-prose text-muted">{m["library.import.body"]()}</p>
      </div>

      <ol class="m-0 flex list-none flex-col gap-4.5 p-0">
        {#each steps as step (step.id)}
          <li class="flex gap-4.5">
            <span
              role="img"
              aria-label={STEP_LABEL[step.state]()}
              class={[
                "w-wick flex-none rounded-mark",
                STEP_WICK_CLASS[step.state],
                step.state === IMPORT_STEP_STATE.ACTIVE && motionClass,
              ]}
            ></span>
            <div class={["flex flex-1 flex-col", step.fraction === undefined ? "gap-0.5" : "gap-2"]}>
              <span class={["text-ui-large font-semibold", step.state === IMPORT_STEP_STATE.PENDING && "text-muted"]}>{step.title}</span>
              {#if step.fraction !== undefined}
                <div
                  class="h-1 overflow-hidden rounded-mark bg-rule"
                  role="progressbar"
                  aria-label={m["library.import.progressLabel"]()}
                  aria-valuemin={MIN_VALUE}
                  aria-valuemax={MAX_VALUE}
                  aria-valuenow={step.fraction}
                >
                  <div class="h-full bg-ember" style:width={`${Math.round(step.fraction * PERCENT)}%`}></div>
                </div>
              {/if}
              {#if step.detail}
                <span class="text-label text-muted">{step.detail}</span>
              {/if}
            </div>
          </li>
        {/each}
      </ol>

      <div class="flex flex-wrap gap-3">
        <Button disabled={!ready} onclick={onStart}>{m["library.import.start"]()}</Button>
        <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onBackground}>{m["library.import.background"]()}</Button>
      </div>
    </div>
  </div>
</div>
