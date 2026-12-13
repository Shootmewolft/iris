<script lang="ts">
  import { untrack } from "svelte";
  import { m } from "../../shared/i18n";
  import { BUTTON_TYPE, BUTTON_VARIANT, Button, Dialog, TextArea } from "../../shared/ui";
  import {
    DEFAULT_HIGHLIGHT_COLOR,
    HIGHLIGHT_COLOR_ORDER,
    HIGHLIGHT_LABEL,
    HIGHLIGHT_SWATCH_CLASS,
    type HighlightColor,
  } from "./notes-model";

  interface Props {
    title: string;
    quote?: string;
    initialText?: string;
    initialColor?: HighlightColor;
    textRequired: boolean;
    error?: string;
    onSave: (text: string, color: HighlightColor | undefined) => void;
    onDelete?: () => void;
    onClose: () => void;
  }

  let { title, quote, initialText = "", initialColor = DEFAULT_HIGHLIGHT_COLOR, textRequired, error, onSave, onDelete, onClose }: Props = $props();

  const NOTE_ROWS = 4;
  const colorGroupId = $props.id();

  let text = $state(untrack(() => initialText));
  let color = $state<HighlightColor>(untrack(() => initialColor));
  const showsColors = $derived(quote !== undefined);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    onSave(text, showsColors ? color : undefined);
  }
</script>

<Dialog {title} {onClose}>
  <form class="flex flex-col gap-5" onsubmit={submit}>
    {#if quote !== undefined}
      <p class="m-0 font-book text-original text-ink-soft italic">{m["notes.dialog.quote"]({ quote })}</p>
      <fieldset class="m-0 flex flex-col gap-2 border-none p-0">
        <legend id={colorGroupId} class="font-ui text-label text-muted">{m["notes.dialog.color"]()}</legend>
        <div class="flex flex-wrap gap-4">
          {#each HIGHLIGHT_COLOR_ORDER as option (option)}
            <label class="flex items-center gap-2 font-ui text-ui text-ink">
              <input type="radio" name={colorGroupId} class="size-4 accent-accent" value={option} bind:group={color} />
              <span class={["size-4 rounded-mark border-2", HIGHLIGHT_SWATCH_CLASS[option]]} aria-hidden="true"></span>
              {HIGHLIGHT_LABEL[option]()}
            </label>
          {/each}
        </div>
      </fieldset>
    {/if}
    <TextArea label={textRequired ? m["notes.dialog.note"]() : m["notes.dialog.noteOptional"]()} bind:value={text} rows={NOTE_ROWS} />
    {#if error}
      <p class="m-0 font-ui text-ui leading-ui text-error-ink" role="alert">{error}</p>
    {/if}
    <div class="flex flex-wrap items-center justify-end gap-3">
      {#if onDelete}
        <Button variant={BUTTON_VARIANT.TEXT} onclick={onDelete}>{m["notes.dialog.delete"]()}</Button>
      {/if}
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onClose}>{m["notes.dialog.cancel"]()}</Button>
      <Button type={BUTTON_TYPE.SUBMIT}>{m["notes.dialog.save"]()}</Button>
    </div>
  </form>
</Dialog>
