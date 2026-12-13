<script lang="ts">
  import { m } from "../../shared/i18n";
  import type { SnippetDto } from "../../shared/ipc";

  interface Props {
    snippet: SnippetDto;
  }

  let { snippet }: Props = $props();
</script>

<span
  >{#if snippet.clippedStart}{m["search.ellipsis"]()}{/if}{snippet.before}<mark
    class="rounded-mark bg-soft font-semibold text-inherit underline decoration-accent decoration-2 underline-offset-4">{snippet.matched}</mark
  >{snippet.after}{#if snippet.clippedEnd}{m["search.ellipsis"]()}{/if}</span
>
