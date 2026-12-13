<script lang="ts">
  import type { Snippet } from "svelte";
  import { m } from "../../shared/i18n";
  import { Logo } from "../../shared/ui";
  import { ONBOARDING_STEPS } from "./types";

  interface Props {
    step: number;
    title?: string;
    intro?: string;
    children: Snippet;
  }

  let { step, title, intro, children }: Props = $props();

  const FIRST_STEP = 1;
  const isFirstStep = $derived(step === FIRST_STEP);
</script>

<div
  class={[
    "flex min-h-screen w-full flex-col items-center bg-surface px-7 pt-7 pb-14 font-ui text-ink",
    isFirstStep ? "gap-14" : "gap-12",
  ]}
>
  <header class="flex w-full items-center justify-between gap-4">
    {#if isFirstStep}
      <span class="text-ui text-muted">{m["onboarding.setup"]()}</span>
    {:else}
      <span class="flex items-center gap-2.5">
        <Logo />
        <span class="font-book text-brand font-medium">{m["app.brand"]()}</span>
      </span>
    {/if}
    <div class="flex items-center gap-3">
      <span class="flex gap-1.5" aria-hidden="true">
        {#each ONBOARDING_STEPS as stepId, index (stepId)}
          <span class={["h-wick w-step-bar rounded-mark", index < step ? "bg-accent" : "bg-control"]}></span>
        {/each}
      </span>
      <span class="text-ui text-muted">
        {m["onboarding.step"]({ current: step, total: ONBOARDING_STEPS.length })}
      </span>
    </div>
  </header>
  {#if title}
    <div class="flex max-w-setup flex-col items-center gap-4 text-center">
      <h1 class="m-0 font-book text-step-title font-medium tracking-step-title">{title}</h1>
      {#if intro}
        <p class="m-0 text-ui-lead leading-prose text-muted">{intro}</p>
      {/if}
    </div>
  {/if}
  {@render children()}
</div>
