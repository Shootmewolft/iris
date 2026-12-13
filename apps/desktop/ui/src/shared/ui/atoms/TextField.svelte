<script lang="ts">
  import { FIELD_CLASS, FIELD_FONT, FIELD_FONT_CLASS, FIELD_TYPE, type FieldFont, type FieldType } from "./field";

  interface Props {
    label: string;
    value?: string;
    placeholder?: string;
    font?: FieldFont;
    type?: FieldType;
    readonly?: boolean;
    disabled?: boolean;
  }

  let {
    label,
    value = $bindable(""),
    placeholder,
    font = FIELD_FONT.UI,
    type = FIELD_TYPE.TEXT,
    readonly = false,
    disabled = false,
  }: Props = $props();

  const inputId = $props.id();
</script>

<div class={FIELD_CLASS.wrapper}>
  <label class={FIELD_CLASS.label} for={inputId}>{label}</label>
  <input
    id={inputId}
    {type}
    class={[FIELD_CLASS.control, FIELD_FONT_CLASS[font]]}
    bind:value
    {placeholder}
    {readonly}
    {disabled}
    spellcheck="false"
  />
</div>
