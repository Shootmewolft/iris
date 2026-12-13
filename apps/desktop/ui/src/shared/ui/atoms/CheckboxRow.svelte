<script lang="ts">
  import { CHECKBOX_SIZE, CHECKBOX_SIZE_CLASS, type CheckboxSize } from "./checkbox-row";

  interface Props {
    label: string;
    checked: boolean;
    disabled?: boolean;
    size?: CheckboxSize;
    onChange?: (checked: boolean) => void;
  }

  let { label, checked, disabled = false, size = CHECKBOX_SIZE.REGULAR, onChange }: Props = $props();

  const sizeClass = $derived(CHECKBOX_SIZE_CLASS[size]);
</script>

<label
  class={[
    "flex items-center font-ui text-ink has-disabled:cursor-not-allowed has-disabled:text-disabled",
    sizeClass.row,
  ]}
>
  <input
    type="checkbox"
    class={["flex-none accent-accent disabled:cursor-not-allowed", sizeClass.box]}
    {checked}
    {disabled}
    onchange={(event) => onChange?.(event.currentTarget.checked)}
  />
  <span>{label}</span>
</label>
