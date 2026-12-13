<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, Logo } from "../../shared/ui";

  interface Props {
    version: string;
    notes: readonly string[];
    installing: boolean;
    failed: boolean;
    onRestart: () => void;
    onLater: () => void;
  }

  let { version, notes, installing, failed, onRestart, onLater }: Props = $props();

  const CARD_LOGO_SIZE = 28;
  const notesId = $props.id();
</script>

<div
  class="flex w-full max-w-update-card flex-col gap-3.5 rounded-update-card bg-raised px-6 py-5.5 font-ui text-ink shadow-floating"
  role="status"
>
  <div class="flex items-center gap-3">
    <Logo size={CARD_LOGO_SIZE} />
    <span class="font-book text-brand">{m["updates.card.title"]({ version })}</span>
  </div>
  <p class="m-0 text-ui leading-ui text-muted">{m["updates.card.body"]()}</p>
  {#if notes.length > 0}
    <span id={notesId} class="sr-only">{m["updates.card.notes"]()}</span>
    <ul class="m-0 list-disc ps-4.5 text-ui leading-book text-ink-soft" aria-labelledby={notesId}>
      {#each notes as note, index (index)}
        <li>{note}</li>
      {/each}
    </ul>
  {/if}
  {#if failed}
    <p class="m-0 text-label text-error-ink" role="alert">{m["updates.card.failed"]()}</p>
  {/if}
  <div class="flex items-center gap-4 pt-1">
    <Button size={BUTTON_SIZE.COMPACT} disabled={installing || failed} aria-busy={installing} onclick={onRestart}>
      {installing ? m["updates.card.restarting"]() : m["updates.card.restart"]()}
    </Button>
    <span class="text-ui">
      <Button variant={BUTTON_VARIANT.TEXT} disabled={installing} onclick={onLater}>{m["updates.card.later"]()}</Button>
    </span>
  </div>
</div>
