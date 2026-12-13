<script lang="ts">
  import { FIELD_CLASS, FIELD_FONT, FIELD_FONT_CLASS, type FieldFont } from "./field";

  interface Props {
    label: string;
    value?: string;
    rows?: number;
    font?: FieldFont;
    lang?: string;
    disabled?: boolean;
    describedBy?: string;
    labelHidden?: boolean;
    readonly?: boolean;
  }

  const DEFAULT_ROWS = 4;

  let { label, value = $bindable(""), rows = DEFAULT_ROWS, font = FIELD_FONT.UI, lang, disabled = false, describedBy, labelHidden = false, readonly = false }: Props = $props();

  const areaId = $props.id();
</script>

<div class={FIELD_CLASS.wrapper}>
  <label class={labelHidden ? FIELD_CLASS.hiddenLabel : FIELD_CLASS.label} for={areaId}>{label}</label>
  <textarea
    id={areaId}
    class={[FIELD_CLASS.area, FIELD_FONT_CLASS[font]]}
    bind:value
    {rows}
    {lang}
    {disabled}
    {readonly}
    aria-describedby={describedBy}
  ></textarea>
</div>
