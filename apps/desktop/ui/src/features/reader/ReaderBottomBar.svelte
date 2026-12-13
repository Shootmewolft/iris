<script lang="ts">
  import { m } from "../../shared/i18n";
  import type { PageRange } from "./types";

  interface Props {
    termCount: number;
    glossaryOpen: boolean;
    glossaryPanelId: string;
    ready?: PageRange;
    onToggleGlossary: () => void;
  }

  let { termCount, glossaryOpen, glossaryPanelId, ready, onToggleGlossary }: Props = $props();

  const readyText = $derived(
    ready === undefined
      ? undefined
      : ready.first === ready.last
        ? m["reader.bottomBar.readyOne"]({ page: ready.first })
        : m["reader.bottomBar.readyRange"]({ first: ready.first, last: ready.last }),
  );
</script>

<div class="flex items-center gap-2.5 rounded-panel bg-raised px-3 py-2.5 font-ui text-label shadow-floating">
  <button
    type="button"
    class="h-mode-switch rounded-pill border-(length:--control-border) border-rule px-3.5 font-semibold whitespace-nowrap text-ink hover:border-ink"
    aria-expanded={glossaryOpen}
    aria-controls={glossaryPanelId}
    onclick={onToggleGlossary}>{m["reader.bottomBar.glossary"]({ count: termCount })}</button
  >
  {#if readyText}
    <span class="flex-1 text-end text-muted">{readyText}</span>
  {/if}
</div>
