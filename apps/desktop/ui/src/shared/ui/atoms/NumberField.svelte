<script lang="ts">
  import { FIELD_FONT, FIELD_FONT_CLASS } from "./field";
  import { NUMBER_FIELD_WIDTH, NUMBER_FIELD_WIDTH_CLASS, parseNumberInput, type NumberFieldWidth } from "./number-field";

  interface Props {
    label: string;
    value: number | null;
    min?: number;
    max?: number;
    step?: number;
    placeholder?: string;
    width?: NumberFieldWidth;
    disabled?: boolean;
    onChange?: (value: number | null) => void;
  }

  let { label, value, min, max, step, placeholder, width = NUMBER_FIELD_WIDTH.REGULAR, disabled = false, onChange }: Props = $props();

  const EMPTY_INPUT = "";

  const inputId = $props.id();

  function handleChange(event: Event & { currentTarget: HTMLInputElement }) {
    const parsed = parseNumberInput(event.currentTarget.value, min, max);
    event.currentTarget.value = parsed === null ? EMPTY_INPUT : String(parsed);
    onChange?.(parsed);
  }
</script>

<label for={inputId} class="flex flex-col gap-1 font-ui text-label text-muted">
  {label}
  <input
    id={inputId}
    type="number"
    class={[
      "h-setting-control rounded-piece border-(length:--control-border) border-control bg-raised px-2.5 text-ink placeholder:text-disabled disabled:cursor-not-allowed disabled:text-disabled",
      FIELD_FONT_CLASS[FIELD_FONT.UI],
      NUMBER_FIELD_WIDTH_CLASS[width],
    ]}
    value={value ?? EMPTY_INPUT}
    {min}
    {max}
    {step}
    {placeholder}
    {disabled}
    onchange={handleChange}
  />
</label>
