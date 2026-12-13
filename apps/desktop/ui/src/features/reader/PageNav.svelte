<script lang="ts">
  import { m } from "../../shared/i18n";
  import { RESPONSIVE_CLASS } from "./reader-layout";
  import type { PageRange } from "./types";

  interface Props {
    currentPage: number;
    pageCount: number;
    ready?: PageRange;
    readyOnlyWidest?: boolean;
    onPrevious: () => void;
    onNext: () => void;
  }

  let { currentPage, pageCount, ready, readyOnlyWidest = false, onPrevious, onNext }: Props = $props();

  const FIRST_PAGE = 1;
  const STEP = 1;
  const LINK_CLASS = "rounded-piece font-medium hover:underline hover:underline-offset-4";

  const readyText = $derived(
    ready === undefined
      ? undefined
      : ready.first === ready.last
        ? m["reader.section.readyOne"]({ page: ready.first })
        : m["reader.section.readyRange"]({ first: ready.first, last: ready.last }),
  );
</script>

<nav
  class="flex items-baseline justify-between gap-4 border-t border-rule ps-(--reading-indent) pt-5 font-ui text-ui font-medium"
  aria-label={m["reader.section.pagesNav"]()}
>
  {#if currentPage > FIRST_PAGE}
    <button type="button" class={[LINK_CLASS, "text-muted"]} onclick={onPrevious}>
      {m["reader.section.pageLink"]({ page: currentPage - STEP })}
    </button>
  {:else}
    <span></span>
  {/if}
  {#if readyText}
    <span class={["text-center text-muted", readyOnlyWidest && RESPONSIVE_CLASS.widestText]}>{readyText}</span>
  {/if}
  {#if currentPage < pageCount}
    <button type="button" class={[LINK_CLASS, "text-ink"]} onclick={onNext}>
      {m["reader.section.pageLink"]({ page: currentPage + STEP })}
    </button>
  {:else}
    <span></span>
  {/if}
</nav>
