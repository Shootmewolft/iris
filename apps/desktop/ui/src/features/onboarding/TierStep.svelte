<script lang="ts">
  import { m } from "../../shared/i18n";
  import { formatBytes } from "../../shared/i18n/format";
  import type { HardwareDto, TierDto } from "../../shared/ipc";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { FlameScale, TIER, TIER_TITLE, isInstalled } from "../models";
  import { hardwareSentence } from "../models/HardwareSummary.svelte";
  import OnboardingFrame from "./OnboardingFrame.svelte";
  import { INLINE_PLACEHOLDER, splitAroundPlaceholder } from "./onboarding-text";
  import type { TierChoice } from "./types";

  interface Props {
    step: number;
    hardware: HardwareDto;
    choices: readonly TierChoice[];
    selected: TierDto;
    basicMeanwhile: boolean;
    onSelect: (tier: TierDto) => void;
    onConfirm: (modelId: string) => void;
    onConnectExternal: () => void;
  }

  let { step, hardware, choices, selected, basicMeanwhile, onSelect, onConfirm, onConnectExternal }: Props = $props();

  const SIZED_DESCRIPTION: Record<TierDto, (size: string) => string> = {
    [TIER.BASIC]: (size) => m["onboarding.tier.basic.description"]({ size }),
    [TIER.MEDIUM]: (size) => m["onboarding.tier.medium.description"]({ size }),
    [TIER.HIGH]: (size) => m["onboarding.tier.high.description"]({ size }),
    [TIER.MAX]: (size) => m["onboarding.tier.max.description"]({ size }),
  };

  const chosen = $derived(choices.find((candidate) => candidate.tier === selected)?.model);
  const basic = $derived(choices.find((candidate) => candidate.tier === TIER.BASIC)?.model);
  const aheadTier = $derived(choices.find((candidate) => candidate.recommended)?.tier ?? selected);
  const scale = $derived(
    choices.map((choice) => ({
      tier: choice.tier,
      fits: choice.fits,
      recommended: choice.recommended,
      installed: choice.model !== undefined && isInstalled(choice.model),
      description: choice.model ? SIZED_DESCRIPTION[choice.tier](formatBytes(choice.model.sizeBytes)) : m["onboarding.tier.unavailable"](),
    })),
  );
  const intro = $derived(m["onboarding.tier.intro"]({ hardware: hardwareSentence(hardware), tier: TIER_TITLE[aheadTier]() }));
  const external = $derived(splitAroundPlaceholder(m["onboarding.tier.external"]({ link: INLINE_PLACEHOLDER }), INLINE_PLACEHOLDER));
  const downloadsChosen = $derived(chosen !== undefined && selected !== TIER.BASIC && !isInstalled(chosen));
</script>

<OnboardingFrame {step} title={m["onboarding.tier.title"]()} {intro}>
  <FlameScale tiers={scale} {selected} {onSelect} />
  <div class="flex flex-col items-center gap-4 text-center">
    <div class="flex flex-wrap justify-center gap-3">
      {#if basic && selected !== TIER.BASIC}
        <Button variant={BUTTON_VARIANT.SECONDARY} onclick={() => onConfirm(basic.id)}>{m["onboarding.tier.keepBasic"]()}</Button>
      {/if}
      {#if chosen}
        <Button onclick={() => onConfirm(chosen.id)}>
          {isInstalled(chosen)
            ? m["onboarding.tier.use"]({ tier: TIER_TITLE[selected]() })
            : m["onboarding.tier.download"]({ tier: TIER_TITLE[selected](), size: formatBytes(chosen.sizeBytes) })}
        </Button>
      {/if}
    </div>
    <p class="m-0 max-w-onboarding-note text-ui leading-prose text-muted">
      {#if downloadsChosen}
        <span>{basicMeanwhile ? m["onboarding.tier.meanwhile"]() : m["onboarding.tier.meanwhileNoBasic"]()}</span>
      {/if}
      {external.before}<button
        type="button"
        class="cursor-pointer rounded-piece bg-transparent p-0 text-accent hover:text-accent-strong focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
        onclick={onConnectExternal}>{m["onboarding.tier.externalLink"]()}</button
      >{external.after}
    </p>
  </div>
</OnboardingFrame>
