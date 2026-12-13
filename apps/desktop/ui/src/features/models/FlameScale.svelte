<script lang="ts">
  import { m } from "../../shared/i18n";
  import type { TierDto } from "../../shared/ipc";
  import { TIER_DESCRIPTION, TIER_TITLE } from "./tier-labels";
  import type { FlameTier } from "./types";

  interface ScaleTier extends FlameTier {
    readonly installed?: boolean;
    readonly description?: string;
  }

  interface Props {
    tiers: readonly ScaleTier[];
    selected?: TierDto;
    onSelect?: (tier: TierDto) => void;
  }

  let { tiers, selected, onSelect }: Props = $props();

  const FLAME_STATUS = {
    INSTALLED: "installed",
    RECOMMENDED: "recommended",
    ABOVE_HARDWARE: "aboveHardware",
  } as const;

  type FlameStatus = (typeof FLAME_STATUS)[keyof typeof FLAME_STATUS];

  const FLAME_OUTLINE = "M33 3C35 15 48 21 49 36C50 51 41 61 31 61C20 61 13 52 13 42C13 32 20 27 22 19C26 24 27 30 26 35C31 30 35 19 33 3Z";
  const FLAME_CORE = "M32 35C36 40 39 44 39 49C39 54 36 57 32 57C28 57 25 54 25 50C25 45 29 41 32 35Z";
  const FLAME_SIZE = [52, 76, 104, 128] as const;
  const FLAME_STROKE = [2.5, 2, 1.8, 1.6] as const;
  const ABOVE_HARDWARE_DASH = "3 3";

  const STATUS_TEXT: Record<FlameStatus, () => string> = {
    [FLAME_STATUS.INSTALLED]: () => m["models.tier.installed"](),
    [FLAME_STATUS.RECOMMENDED]: () => m["models.tier.recommended"](),
    [FLAME_STATUS.ABOVE_HARDWARE]: () => m["models.tier.aboveHardware"](),
  };

  const STATUS_CLASS = {
    [FLAME_STATUS.INSTALLED]: "text-success",
    [FLAME_STATUS.RECOMMENDED]: "text-accent-strong",
    [FLAME_STATUS.ABOVE_HARDWARE]: "text-ember-ink",
  } as const satisfies Record<FlameStatus, string>;

  const lit = $derived(selected ?? tiers.find((item) => item.recommended)?.tier);
  const hardwareLimit = $derived(tiers.findIndex((item, index) => index > 0 && !item.fits && tiers[index - 1]?.fits));
  const scaleId = $props.id();

  function statusOf(item: ScaleTier): FlameStatus | null {
    if (!item.fits) {
      return FLAME_STATUS.ABOVE_HARDWARE;
    }
    if (item.installed) {
      return FLAME_STATUS.INSTALLED;
    }
    return item.recommended ? FLAME_STATUS.RECOMMENDED : null;
  }

  function sizeAt(index: number): number {
    return FLAME_SIZE[Math.min(index, FLAME_SIZE.length - 1)] ?? FLAME_SIZE[0];
  }

  function strokeAt(index: number): number {
    return FLAME_STROKE[Math.min(index, FLAME_STROKE.length - 1)] ?? FLAME_STROKE[0];
  }
</script>

<ul
  class="m-0 grid w-full max-w-onboarding list-none grid-cols-2 gap-y-10 p-0 md:grid-cols-4"
  role={onSelect ? "radiogroup" : undefined}
  aria-label={m["models.tier.scale.label"]()}
>
  {#each tiers as item, index (item.tier)}
    {@const isLit = lit === item.tier}
    {@const status = statusOf(item)}
    {@const descriptionId = `${scaleId}-${item.tier}`}
    <li
      class={["flex flex-col", index === hardwareLimit && "border-s-(length:--control-border) border-dashed border-ember"]}
      role={onSelect ? "none" : undefined}
    >
      <svelte:element
        this={onSelect ? "button" : "div"}
        type={onSelect ? "button" : undefined}
        role={onSelect ? "radio" : undefined}
        aria-checked={onSelect ? isLit : undefined}
        aria-label={onSelect ? TIER_TITLE[item.tier]() : undefined}
        aria-describedby={onSelect ? descriptionId : undefined}
        onclick={onSelect ? () => onSelect(item.tier) : undefined}
        class={[
          "flex flex-col items-center gap-5 bg-transparent px-4 text-center font-ui text-ink",
          onSelect && "cursor-pointer rounded-piece focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus",
        ]}
      >
        <span class="flex h-flame-stage items-end" aria-hidden="true">
          <svg width={sizeAt(index)} height={sizeAt(index)} viewBox="0 0 64 64">
            {#if isLit}
              <path class="fill-accent" d={FLAME_OUTLINE} />
              <path class="fill-surface" d={FLAME_CORE} />
            {:else if item.fits}
              <path class="fill-none stroke-muted" stroke-width={strokeAt(index)} d={FLAME_OUTLINE} />
            {:else}
              <path class="fill-none stroke-unlit" stroke-width={strokeAt(index)} stroke-dasharray={ABOVE_HARDWARE_DASH} d={FLAME_OUTLINE} />
            {/if}
          </svg>
        </span>
        <span class={["w-full", isLit ? "h-wick bg-accent" : "h-px bg-unlit"]} aria-hidden="true"></span>
        <span
          class={[
            "font-book text-tier",
            isLit ? "text-accent-strong" : item.fits ? "text-ink" : "text-muted",
          ]}
        >
          {TIER_TITLE[item.tier]()}
        </span>
      </svelte:element>
      <span class="flex flex-col items-center gap-5 px-4 pt-5 text-center font-ui">
        <span id={descriptionId} class={["text-ui leading-ui", isLit ? "text-ink" : "text-muted"]}>
          {item.description ?? TIER_DESCRIPTION[item.tier]()}
        </span>
        {#if status}
          <span class={["text-label font-semibold", STATUS_CLASS[status]]}>{STATUS_TEXT[status]()}</span>
        {/if}
      </span>
    </li>
  {/each}
</ul>
