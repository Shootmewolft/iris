<script lang="ts">
  import { FIELD_FONT, FIELD_FONT_CLASS } from "./field";

  interface Props {
    label: string;
    value: string;
    actionLabel: string;
    onAction: () => void;
    disabled?: boolean;
    busy?: boolean;
  }

  let { label, value, actionLabel, onAction, disabled = false, busy = false }: Props = $props();
</script>

<div class="flex min-w-0 gap-2">
  <input
    type="text"
    readonly
    aria-label={label}
    class={[
      "h-setting-control min-w-0 flex-1 rounded-piece border-(length:--control-border) border-control bg-raised px-3 text-ink disabled:cursor-not-allowed disabled:text-disabled",
      FIELD_FONT_CLASS[FIELD_FONT.MONO],
    ]}
    {value}
    {disabled}
    spellcheck="false"
  />
  <button
    type="button"
    class="inline-flex h-setting-control flex-none items-center justify-center rounded-pill border-(length:--control-border) border-ink bg-transparent px-4 font-ui text-label font-semibold whitespace-nowrap text-ink enabled:hover:bg-chip disabled:cursor-not-allowed disabled:border-disabled disabled:text-disabled"
    disabled={disabled || busy}
    aria-busy={busy || undefined}
    onclick={onAction}>{actionLabel}</button
  >
</div>
