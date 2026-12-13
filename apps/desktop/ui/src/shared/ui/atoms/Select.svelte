<script lang="ts">
  import { FIELD_CLASS, FIELD_FONT, FIELD_FONT_CLASS } from "./field";
  import type { SelectOption } from "./select";

  interface Props {
    label: string;
    options: readonly SelectOption[];
    value?: string;
    disabled?: boolean;
    labelHidden?: boolean;
    onChange?: (value: string) => void;
  }

  let { label, options, value = $bindable(""), disabled = false, labelHidden = false, onChange }: Props = $props();

  const selectId = $props.id();
</script>

<div class={FIELD_CLASS.wrapper}>
  <label class={labelHidden ? FIELD_CLASS.hiddenLabel : FIELD_CLASS.label} for={selectId}>{label}</label>
  <select id={selectId} class={[FIELD_CLASS.control, FIELD_FONT_CLASS[FIELD_FONT.UI]]} bind:value {disabled} onchange={() => onChange?.(value)}>
    {#each options as option (option.value)}
      <option value={option.value} disabled={option.disabled}>{option.label}</option>
    {/each}
  </select>
</div>
