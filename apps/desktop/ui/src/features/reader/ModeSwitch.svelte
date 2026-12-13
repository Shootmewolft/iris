<script lang="ts">
  import { m } from "../../shared/i18n";
  import { READING_MODE_LABEL, READING_MODE_ORDER, nextReadingMode, type ReadingMode } from "./reading-mode";
  import { MODE_PILL_CLASS, RESPONSIVE_CLASS } from "./reader-layout";

  interface Props {
    mode: ReadingMode;
    onChange: (mode: ReadingMode) => void;
  }

  let { mode, onChange }: Props = $props();
</script>

<div class={[RESPONSIVE_CLASS.wideOnly, "items-center gap-1"]} role="group" aria-label={m["reader.mode.label"]()}>
  {#each READING_MODE_ORDER as option (option)}
    <button
      type="button"
      class={[MODE_PILL_CLASS.base, option === mode ? MODE_PILL_CLASS.active : MODE_PILL_CLASS.idle]}
      aria-pressed={option === mode}
      onclick={() => onChange(option)}>{READING_MODE_LABEL[option]()}</button
    >
  {/each}
</div>
<button
  type="button"
  class={[RESPONSIVE_CLASS.narrowOnly, "items-center", MODE_PILL_CLASS.compactBase, MODE_PILL_CLASS.active]}
  aria-label={m["reader.mode.cycle"]({ mode: READING_MODE_LABEL[mode]() })}
  onclick={() => onChange(nextReadingMode(mode))}>{READING_MODE_LABEL[mode]()}</button
>
