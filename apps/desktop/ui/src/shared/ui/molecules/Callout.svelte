<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import { BUTTON_SIZE, BUTTON_VARIANT } from "../atoms/button";
  import { CALLOUT_ROLE, CALLOUT_TONE, CALLOUT_TONE_CLASS, type CalloutTone } from "./callout";

  interface Props {
    tone?: CalloutTone;
    title: string;
    body: string;
    actionLabel?: string;
    onAction?: () => void;
    secondaryActionLabel?: string;
    onSecondaryAction?: () => void;
  }

  let {
    tone = CALLOUT_TONE.ERROR,
    title,
    body,
    actionLabel,
    onAction,
    secondaryActionLabel,
    onSecondaryAction,
  }: Props = $props();

  const toneClass = $derived(CALLOUT_TONE_CLASS[tone]);
  const hasAction = $derived(Boolean(actionLabel && onAction));
  const hasSecondaryAction = $derived(Boolean(secondaryActionLabel && onSecondaryAction));
</script>

<div class={["flex gap-5 rounded-panel px-6 py-5 text-ink", toneClass.surface]} role={CALLOUT_ROLE[tone]}>
  <span class={["w-wick flex-none rounded-mark", toneClass.accent]} aria-hidden="true"></span>
  <div class="flex min-w-0 flex-col gap-2">
    <span class={["text-ui-large font-semibold", toneClass.title]}>{title}</span>
    <span class="text-ui leading-ui text-muted">{body}</span>
    {#if hasAction || hasSecondaryAction}
      <div class="flex flex-wrap gap-3 pt-2">
        {#if hasAction}
          <Button variant={BUTTON_VARIANT.PRIMARY} size={BUTTON_SIZE.COMPACT} onclick={onAction}>{actionLabel}</Button>
        {/if}
        {#if hasSecondaryAction}
          <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onSecondaryAction}>
            {secondaryActionLabel}
          </Button>
        {/if}
      </div>
    {/if}
  </div>
</div>
