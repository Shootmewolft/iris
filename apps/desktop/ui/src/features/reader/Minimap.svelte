<script lang="ts">
  import { m } from "../../shared/i18n";
  import { KEY } from "../../shared/keyboard/keys";
  import { tickLabel, type MinimapTick } from "./overview-mapping";
  import { RESPONSIVE_CLASS } from "./reader-layout";

  interface Props {
    ticks: readonly MinimapTick[];
    summary?: string;
    onSelectPage: (page: number) => void;
  }

  let { ticks, summary, onSelectPage }: Props = $props();

  const STEP = { [KEY.ARROW_UP]: -1, [KEY.ARROW_DOWN]: 1 } as const;
  const TAB_STOP = 0;
  const OUT_OF_TAB_ORDER = -1;
  const FIRST_TICK = 0;
  const LAST_OFFSET = 1;

  const TICK_CLASS = {
    base: "h-wick flex-none rounded-mark",
    lit: "bg-accent",
    unlit: "bg-unlit",
    current: "bg-ink w-4 min-[900px]:w-11",
    other: "w-2.5 min-[900px]:w-6",
  } as const;

  let buttons: HTMLButtonElement[] = $state([]);

  const tabStop = $derived(Math.max(FIRST_TICK, ticks.findIndex((tick) => tick.current)));

  function isStepKey(key: string): key is keyof typeof STEP {
    return key in STEP;
  }

  function moveFocus(event: KeyboardEvent, index: number) {
    if (!isStepKey(event.key)) {
      return;
    }
    event.preventDefault();
    const next = Math.min(ticks.length - LAST_OFFSET, Math.max(FIRST_TICK, index + STEP[event.key]));
    buttons[next]?.focus();
  }
</script>

<nav class="sticky top-0 flex flex-none flex-col gap-3.5 self-start pt-2 min-[900px]:max-w-reader-side min-[900px]:grow min-[900px]:basis-reader-side-min" aria-label={m["reader.minimap.label"]()}>
  <span class={[RESPONSIVE_CLASS.wideBlock, "font-ui text-label font-semibold text-ink"]}>{m["reader.minimap.title"]()}</span>
  <ol class="m-0 flex list-none flex-col gap-1 p-0">
    {#each ticks as tick, index (tick.firstPage)}
      <li class="flex h-1 items-center">
        <button
          bind:this={buttons[index]}
          type="button"
          class="flex h-1 min-w-0 items-center gap-2.5 rounded-mark text-start"
          tabindex={index === tabStop ? TAB_STOP : OUT_OF_TAB_ORDER}
          aria-current={tick.current ? "page" : undefined}
          onclick={() => onSelectPage(tick.firstPage)}
          onkeydown={(event) => moveFocus(event, index)}
        >
          <span class={[TICK_CLASS.base, tick.current ? TICK_CLASS.current : [TICK_CLASS.other, tick.lit ? TICK_CLASS.lit : TICK_CLASS.unlit]]} aria-hidden="true"></span>
          <span class="sr-only">{tickLabel(tick)}</span>
          {#if tick.label}
            <span class={[RESPONSIVE_CLASS.wideText, "truncate font-ui text-note leading-tight text-muted"]}>{tick.label}</span>
          {/if}
        </button>
      </li>
    {/each}
  </ol>
  {#if summary}
    <span class={[RESPONSIVE_CLASS.wideBlock, "font-ui text-note leading-ui text-muted"]}>{summary}</span>
  {/if}
</nav>
