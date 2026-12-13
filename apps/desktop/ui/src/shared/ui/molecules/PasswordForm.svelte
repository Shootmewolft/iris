<script lang="ts">
  import { m } from "../../i18n";
  import Button from "../atoms/Button.svelte";
  import { BUTTON_TYPE, BUTTON_VARIANT } from "../atoms/button";
  import { FIELD_TYPE } from "../atoms/field";
  import TextField from "../atoms/TextField.svelte";

  interface Props {
    wrong: boolean;
    busy: boolean;
    onSubmit: (password: string) => void;
    onCancel: () => void;
  }

  let { wrong, busy, onSubmit, onCancel }: Props = $props();

  let password = $state("");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (password.length > 0) {
      onSubmit(password);
    }
  }
</script>

<form class="relative flex gap-5 rounded-panel bg-raised px-6 py-5.5 text-ink" role="alert" onsubmit={submit}>
  <span class="w-wick flex-none rounded-mark bg-error" aria-hidden="true"></span>
  <div class="flex min-w-0 flex-1 flex-col gap-2.5 pe-8">
    <span class="text-card-title font-semibold">{m["password.title"]()}</span>
    <span class="text-ui leading-ui text-muted">{m["password.body"]()}</span>
    <div class="flex items-end gap-2">
      <div class="min-w-0 flex-1">
        <TextField label={m["password.label"]()} type={FIELD_TYPE.PASSWORD} bind:value={password} disabled={busy} />
      </div>
      <Button variant={BUTTON_VARIANT.PRIMARY} type={BUTTON_TYPE.SUBMIT} disabled={busy}>{m["password.submit"]()}</Button>
    </div>
    {#if wrong}
      <p class="m-0 text-label text-error-ink">{m["password.wrong"]()}</p>
    {/if}
  </div>
  <button
    type="button"
    class="absolute end-4 top-4 flex size-8 items-center justify-center rounded-pill text-muted hover:text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
    aria-label={m["password.dismiss"]()}
    onclick={onCancel}
  >
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
      <path d="M6 6l12 12M18 6L6 18" />
    </svg>
  </button>
</form>
