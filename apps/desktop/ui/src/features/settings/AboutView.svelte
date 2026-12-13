<script lang="ts">
  import { formatPercent, m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, Logo } from "../../shared/ui";
  import { UPDATE_PHASE, type UpdatePhase } from "./updates.svelte";

  interface Props {
    version: string;
    phase: UpdatePhase;
    onCheck: () => void;
    onInstall: () => void;
    onStar: () => void;
    onReport: () => void;
  }

  let { version, phase, onCheck, onInstall, onStar, onReport }: Props = $props();

  const ABOUT_LOGO_SIZE = 44;

  const status = $derived.by(() => {
    switch (phase.kind) {
      case UPDATE_PHASE.CHECKING:
        return m["about.update.checking"]();
      case UPDATE_PHASE.UP_TO_DATE:
        return m["about.update.upToDate"]();
      case UPDATE_PHASE.AVAILABLE:
        return m["about.update.available"]({ version: phase.version });
      case UPDATE_PHASE.INSTALLING:
        return m["about.update.installing"]({ percent: formatPercent(phase.fraction) });
      case UPDATE_PHASE.READY:
        return m["about.update.ready"]();
      case UPDATE_PHASE.FAILED:
        return m["about.update.failed"]();
      default:
        return "";
    }
  });
  const busy = $derived(
    phase.kind === UPDATE_PHASE.CHECKING || phase.kind === UPDATE_PHASE.INSTALLING || phase.kind === UPDATE_PHASE.READY,
  );
</script>

<div class="flex flex-col gap-5 border-t border-rule py-setting-row">
  <div class="flex items-center gap-4">
    <Logo size={ABOUT_LOGO_SIZE} />
    <div class="flex min-w-0 flex-col gap-1">
      {#if version}
        <p class="text-ui-large font-semibold text-ink">{m["settings.about.version"]({ version })}</p>
      {/if}
      <p class="text-label text-muted">{m["settings.about.madeBy"]()}</p>
    </div>
  </div>
  <p class="text-label text-muted">{m["about.privacy"]()}</p>
  <p class="text-note text-muted">{m["about.credits"]()}</p>
  <div class="flex flex-wrap items-center gap-3">
    <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onStar}>{m["settings.about.star"]()}</Button>
    <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onReport}>{m["settings.about.report"]()}</Button>
    {#if phase.kind === UPDATE_PHASE.AVAILABLE}
      <Button size={BUTTON_SIZE.COMPACT} onclick={onInstall}>{m["about.update.install"]()}</Button>
    {:else}
      <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} disabled={busy} onclick={onCheck}
        >{m["about.update.check"]()}</Button
      >
    {/if}
  </div>
  <p role="status" aria-live="polite" class="text-label text-muted">{status}</p>
</div>
