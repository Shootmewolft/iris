<script lang="ts">
  import { m } from "../../shared/i18n";
  import type { GlossaryRow } from "./glossary-mapping";

  interface Props {
    rows: readonly GlossaryRow[];
    sourceLang: string;
    targetLang: string;
  }

  let { rows, sourceLang, targetLang }: Props = $props();

  const headingId = $props.id();
</script>

<section class="flex flex-col gap-5.5 font-ui" aria-labelledby={headingId}>
  <h2 id={headingId} class="m-0 text-label font-semibold text-ink">{m["reader.glossary.onThisPage"]()}</h2>
  {#if rows.length > 0}
    <ul class="m-0 flex list-none flex-col gap-3.5 p-0">
      {#each rows as row (row.id)}
        <li class="flex flex-col gap-0.5">
          <span class="font-book text-ui-large text-muted italic" lang={sourceLang}>{row.source}</span>
          {#if row.translation === undefined}
            <span class="text-label text-muted">{m["glossary.chip.keepOriginal"]()}</span>
          {:else}
            <span class="font-book text-book-field text-ink" lang={targetLang}>{row.translation}</span>
          {/if}
        </li>
      {/each}
    </ul>
  {:else}
    <p class="m-0 text-label leading-ui text-muted">{m["reader.glossary.empty"]()}</p>
  {/if}
</section>
