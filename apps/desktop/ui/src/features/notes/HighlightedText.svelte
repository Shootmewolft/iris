<script lang="ts">
  import { m } from "../../shared/i18n";
  import { HIGHLIGHT_CLASS, MARK_STYLE_CLASS, segmentsFor, type TextMark } from "./notes-model";

  interface Props {
    text: string;
    marks?: readonly TextMark[];
  }

  let { text, marks = [] }: Props = $props();

  const segments = $derived(segmentsFor(text, marks));
</script>

{#each segments as segment, index (index)}{#if segment.mark}<mark
      class={[segment.mark.note === undefined ? MARK_STYLE_CLASS.PLAIN : MARK_STYLE_CLASS.NOTED, HIGHLIGHT_CLASS[segment.mark.color]]}
      title={segment.mark.note === undefined ? undefined : m["notes.mark.noted"]({ note: segment.mark.note })}>{segment.text}</mark
    >{:else}{segment.text}{/if}{/each}
