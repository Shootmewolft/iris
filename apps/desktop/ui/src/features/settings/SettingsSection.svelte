<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    children: Snippet;
  }

  let { title, children }: Props = $props();

  const titleId = $props.id();
</script>

<section class="flex flex-col" aria-labelledby={titleId}>
  <h2 id={titleId} class="pb-4 font-book text-screen-title font-medium text-ink">{title}</h2>
  {@render children()}
</section>
