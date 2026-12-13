<script lang="ts">
  import { m } from "../shared/i18n";
  import { engineLabel } from "./engine-label";

  interface Props {
    from: string;
    to: string;
    onDismiss: () => void;
    onModels: () => void;
  }

  let { from, to, onDismiss, onModels }: Props = $props();

  const FOCUS_CLASS = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus";
</script>

<div class="fixed inset-x-4 bottom-4 z-40 mx-auto max-w-setup">
  <div class="relative flex gap-5 rounded-panel bg-raised px-6 py-5.5 text-ink shadow-notice" role="status">
    <span class="w-wick flex-none rounded-mark bg-ember" aria-hidden="true"></span>
    <div class="flex min-w-0 flex-col gap-2.5 pe-8">
      <span class="text-card-title font-semibold">{m["app.fallback.title"]({ from: engineLabel(from) })}</span>
      <span class="text-ui leading-ui text-muted">{m["app.fallback.body"]({ to: engineLabel(to) })}</span>
      <button
        type="button"
        class={["self-start rounded-piece font-ui text-label font-semibold text-ink underline underline-offset-4 hover:text-accent-strong", FOCUS_CLASS]}
        onclick={onModels}
      >
        {m["app.fallback.models"]()}
      </button>
    </div>
    <button
      type="button"
      class={["absolute end-4 top-4 flex size-8 items-center justify-center rounded-pill text-muted hover:text-ink", FOCUS_CLASS]}
      aria-label={m["app.fallback.close"]()}
      onclick={onDismiss}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
        <path d="M6 6l12 12M18 6L6 18" />
      </svg>
    </button>
  </div>
</div>
