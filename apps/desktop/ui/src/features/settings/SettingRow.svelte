<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    hint: string;
    error?: string;
    children: Snippet;
  }

  let { title, hint, error, children }: Props = $props();
</script>

<div class="flex flex-wrap items-start gap-x-8 gap-y-3 border-t border-rule py-setting-row">
  <div class="flex min-w-0 shrink grow basis-setting-label flex-col gap-1">
    <h3 class="text-ui-large font-semibold text-ink">{title}</h3>
    <p class="text-label text-muted">{hint}</p>
  </div>
  <div class="flex min-w-0 shrink grow basis-setting-control flex-col gap-3">
    {@render children()}
    {#if error}
      <p role="alert" class="text-label text-error-ink">{error}</p>
    {/if}
  </div>
</div>
