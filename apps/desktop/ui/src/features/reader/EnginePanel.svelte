<script lang="ts">
  import { m } from "../../shared/i18n";

  interface Props {
    summary: string;
    ahead?: string;
  }

  let { summary, ahead }: Props = $props();

  const headingId = $props.id();
</script>

<section class="flex flex-col gap-1.5 border-t border-rule pt-4.5 font-ui" aria-labelledby={headingId} role="status">
  <h2 id={headingId} class="m-0 text-label font-semibold text-ink">{m["reader.engine.title"]()}</h2>
  <p class="m-0 text-label leading-ui text-muted">
    {summary}
    {#if ahead}{ahead}{/if}
  </p>
</section>
