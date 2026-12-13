<script lang="ts">
  const DEFAULT_RANGE_STEP = 1;

  interface Props {
    label: string;
    min: number;
    max: number;
    step?: number;
    value: number;
    readout: string;
    disabled?: boolean;
    onInput?: (value: number) => void;
    onChange?: (value: number) => void;
  }

  let { label, min, max, step = DEFAULT_RANGE_STEP, value, readout, disabled = false, onInput, onChange }: Props = $props();
</script>

<div class="flex items-center gap-3.5">
  <input
    type="range"
    aria-label={label}
    aria-valuetext={readout}
    class="min-w-0 flex-1 accent-accent disabled:cursor-not-allowed"
    {min}
    {max}
    {step}
    {value}
    {disabled}
    oninput={(event) => onInput?.(Number(event.currentTarget.value))}
    onchange={(event) => onChange?.(Number(event.currentTarget.value))}
  />
  <span class="min-w-readout font-mono text-label text-ink">{readout}</span>
</div>
