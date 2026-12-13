<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, Button, Logo, Select, type SelectOption } from "../../shared/ui";
  import OnboardingFrame from "./OnboardingFrame.svelte";
  import { INLINE_PLACEHOLDER, splitAroundPlaceholder } from "./onboarding-text";
  import { PROJECT } from "./types";

  interface Props {
    step: number;
    uiLanguage: string;
    uiLanguageOptions: readonly SelectOption[];
    targetLang: string;
    targetOptions: readonly SelectOption[];
    onUiLanguageChange: (uiLanguage: string) => void;
    onTargetChange: (targetLang: string) => void;
    onStart: () => void;
    onSkip: () => void;
    onStar: () => void;
  }

  let {
    step,
    uiLanguage,
    uiLanguageOptions,
    targetLang,
    targetOptions,
    onUiLanguageChange,
    onTargetChange,
    onStart,
    onSkip,
    onStar,
  }: Props = $props();

  const HERO_LOGO_SIZE = 120;
  const STAR_ICON_SIZE = 15;
  const STAR_STROKE_WIDTH = 1.8;
  const STAR_PATH = "M12 3l2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L12 16.8 6.6 19.7l1.1-6.1-4.5-4.2 6.1-.8z";

  const PROMISES = [
    { title: () => m["onboarding.welcome.private.title"](), body: () => m["onboarding.welcome.private.body"]() },
    { title: () => m["onboarding.welcome.ahead.title"](), body: () => m["onboarding.welcome.ahead.body"]() },
    { title: () => m["onboarding.welcome.offline.title"](), body: () => m["onboarding.welcome.offline.body"]() },
  ] as const;

  const skipNote = $derived(splitAroundPlaceholder(m["onboarding.skipNote"]({ skip: INLINE_PLACEHOLDER }), INLINE_PLACEHOLDER));
  const madeBy = $derived(splitAroundPlaceholder(m["onboarding.welcome.madeBy"]({ author: INLINE_PLACEHOLDER }), INLINE_PLACEHOLDER));
</script>

<OnboardingFrame {step}>
  <div class="flex max-w-welcome flex-col items-center gap-7 text-center">
    <Logo size={HERO_LOGO_SIZE} label={m["app.brand"]()} />
    <h1 class="m-0 font-book text-step-title font-medium tracking-step-title lg:text-welcome-title lg:tracking-welcome-title">{m["onboarding.welcome.title"]()}</h1>
    <p class="m-0 max-w-welcome-intro font-book text-welcome-intro text-ink-soft">{m["onboarding.welcome.intro"]()}</p>
  </div>

  <ul class="m-0 grid w-full max-w-welcome-promises list-none gap-10 p-0 md:grid-cols-3">
    {#each PROMISES as promise, index (index)}
      <li class="flex gap-4.5">
        <span class="w-wick flex-none rounded-mark bg-accent" aria-hidden="true"></span>
        <span class="flex flex-col gap-1.5">
          <span class="text-ui-lead font-semibold">{promise.title()}</span>
          <span class="text-ui leading-ui text-muted">{promise.body()}</span>
        </span>
      </li>
    {/each}
  </ul>

  <div class="flex flex-wrap justify-center gap-4">
    <div class="min-w-language-select">
      <Select label={m["onboarding.welcome.uiLanguage"]()} options={uiLanguageOptions} value={uiLanguage} onChange={onUiLanguageChange} />
    </div>
    <div class="min-w-language-select">
      <Select label={m["onboarding.welcome.target"]()} options={targetOptions} value={targetLang} onChange={onTargetChange} />
    </div>
  </div>

  <div class="flex flex-col items-center gap-3.5">
    <Button size={BUTTON_SIZE.LARGE} onclick={onStart}>{m["onboarding.welcome.start"]()}</Button>
    <p class="m-0 text-label text-muted">
      {skipNote.before}<button
        type="button"
        class="cursor-pointer rounded-piece bg-transparent p-0 text-ink underline underline-offset-4 hover:text-accent-strong focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
        onclick={onSkip}>{m["onboarding.skip"]()}</button
      >{skipNote.after}
    </p>
  </div>

  <footer class="flex flex-wrap items-center justify-center gap-2.5 text-label text-muted">
    <span class="size-7 rounded-pill bg-soft text-center text-note leading-7 font-semibold text-accent-strong" aria-hidden="true">
      {PROJECT.AUTHOR_INITIALS}
    </span>
    <span>
      {madeBy.before}<span class="font-semibold text-ink underline decoration-accent underline-offset-3">{PROJECT.AUTHOR}</span>{madeBy.after}
    </span>
    <span class="mx-1.5 h-4 w-px bg-control" aria-hidden="true"></span>
    <button
      type="button"
      onclick={onStar}
      class="inline-flex items-center gap-1.5 rounded-piece font-semibold text-accent-strong no-underline hover:underline hover:underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
    >
      <svg
        width={STAR_ICON_SIZE}
        height={STAR_ICON_SIZE}
        viewBox="0 0 24 24"
        class="fill-none stroke-current"
        stroke-width={STAR_STROKE_WIDTH}
        stroke-linejoin="round"
        aria-hidden="true"
      >
        <path d={STAR_PATH} />
      </svg>
      {m["onboarding.welcome.star"]()}
    </button>
  </footer>
</OnboardingFrame>
