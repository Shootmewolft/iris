<script lang="ts">
  import { m } from "../../shared/i18n";
  import { formatBytes } from "../../shared/i18n/format";
  import { TEXT_SIZE, TEXT_SIZE_ATTRIBUTE, THEME, THEME_ATTRIBUTE, type TextSize, type Theme } from "../../shared/theme";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, WICK_STATE, Wick } from "../../shared/ui";
  import OnboardingFrame from "./OnboardingFrame.svelte";
  import { TEXT_SIZE_ORDER, textSizeAt, textSizeIndex } from "./onboarding-flow";
  import { displayPath } from "./onboarding-text";
  import { STORAGE_KIND, type StorageKind, type StorageLocations } from "./types";

  interface Props {
    step: number;
    storage: StorageLocations | null;
    neededBytes: number;
    tierTitle: string;
    enoughSpace: boolean;
    theme: Theme;
    textSize: TextSize;
    onThemeChange: (theme: Theme) => void;
    onTextSizeChange: (textSize: TextSize) => void;
    onChangeStorage?: (kind: StorageKind) => void;
    onBack: () => void;
    onContinue: () => void;
  }

  let {
    step,
    storage,
    neededBytes,
    tierTitle,
    enoughSpace,
    theme,
    textSize,
    onThemeChange,
    onTextSizeChange,
    onChangeStorage,
    onBack,
    onContinue,
  }: Props = $props();

  const THEME_OPTIONS = [
    { theme: THEME.LIGHT, label: () => m["app.theme.light"]() },
    { theme: THEME.SEPIA, label: () => m["app.theme.sepia"]() },
    { theme: THEME.DARK, label: () => m["app.theme.dark"]() },
  ] as const;

  const TEXT_SIZE_LABEL: Record<TextSize, () => string> = {
    [TEXT_SIZE.SMALL]: () => m["settings.textSize.small"](),
    [TEXT_SIZE.MEDIUM]: () => m["settings.textSize.medium"](),
    [TEXT_SIZE.LARGE]: () => m["settings.textSize.large"](),
    [TEXT_SIZE.EXTRA_LARGE]: () => m["settings.textSize.extraLarge"](),
  };

  const SLIDER_STEP = 1;
  const SLIDER_MIN = 0;
  const sliderMax = TEXT_SIZE_ORDER.length - 1;
  const fieldId = $props.id();
  const home = $derived(storage?.homeDir ?? null);
  const freeBytes = $derived(storage?.freeBytes ?? null);

  const locations = $derived([
    {
      kind: STORAGE_KIND.DATABASE,
      label: m["onboarding.storage.database"](),
      change: m["onboarding.storage.changeDatabase"](),
      path: storage ? displayPath(storage.databasePath, home) : "",
    },
    {
      kind: STORAGE_KIND.MODELS,
      label: m["onboarding.storage.models"](),
      change: m["onboarding.storage.changeModels"](),
      path: storage ? displayPath(storage.modelsDir, home) : "",
    },
  ]);

  const modelsNote = $derived.by(() => {
    if (neededBytes > 0 && freeBytes === null) {
      return m["onboarding.storage.spaceUnknown"]({ needed: formatBytes(neededBytes), tier: tierTitle });
    }
    if (freeBytes === null) {
      return "";
    }
    if (!enoughSpace) {
      return m["onboarding.storage.lowSpace.body"]({ needed: formatBytes(neededBytes), free: formatBytes(freeBytes) });
    }
    if (neededBytes > 0) {
      return m["onboarding.storage.space"]({ needed: formatBytes(neededBytes), tier: tierTitle, free: formatBytes(freeBytes) });
    }
    return m["onboarding.storage.free"]({ free: formatBytes(freeBytes) });
  });

  const NOTE_FOR_KIND = {
    [STORAGE_KIND.DATABASE]: () => m["onboarding.storage.databaseNote"](),
    [STORAGE_KIND.MODELS]: () => modelsNote,
  } as const satisfies Record<StorageKind, () => string>;
</script>

<OnboardingFrame {step} title={m["onboarding.storage.title"]()} intro={m["onboarding.storage.intro"]()}>
  <div class="grid w-full max-w-onboarding gap-16 md:grid-cols-2">
    <section class="flex flex-col gap-5.5">
      <h2 class="m-0 font-book text-entry-title font-medium">{m["onboarding.storage.where"]()}</h2>
      {#each locations as location (location.kind)}
        {@const inputId = `${fieldId}-${location.kind}`}
        {@const lowSpace = location.kind === STORAGE_KIND.MODELS && !enoughSpace}
        <div class="flex flex-col gap-2">
          <label for={inputId} class="text-ui-large font-semibold">{location.label}</label>
          <div class="flex gap-2">
            <input
              id={inputId}
              readonly
              value={location.path}
              spellcheck="false"
              class="h-control min-w-0 flex-1 rounded-piece border-(length:--control-border) border-control bg-raised px-3 font-mono text-label text-ink"
            />
            <Button
              variant={BUTTON_VARIANT.SECONDARY}
              disabled={onChangeStorage === undefined}
              aria-label={location.change}
              onclick={() => onChangeStorage?.(location.kind)}
            >
              {m["onboarding.storage.change"]()}
            </Button>
          </div>
          <span class={["text-label", lowSpace ? "text-ember-ink" : "text-muted"]} role={lowSpace ? "alert" : undefined}>
            {NOTE_FOR_KIND[location.kind]()}
          </span>
        </div>
      {/each}
    </section>

    <section class="flex flex-col gap-5.5">
      <h2 class="m-0 font-book text-entry-title font-medium">{m["onboarding.reading.title"]()}</h2>
      <fieldset class="m-0 flex flex-col gap-2.5 border-0 p-0">
        <legend class="mb-2.5 text-ui-large font-semibold">{m["onboarding.reading.theme"]()}</legend>
        <div class="grid grid-cols-3 gap-2.5">
          {#each THEME_OPTIONS as option (option.theme)}
            {@const checked = theme === option.theme}
            <label class="flex cursor-pointer flex-col gap-2">
              <span
                {...{ [THEME_ATTRIBUTE]: option.theme }}
                class={[
                  "flex h-theme-swatch items-center rounded-piece bg-surface ps-3.5 ring-inset",
                  checked ? "ring-2 ring-accent" : "ring-1 ring-rule",
                ]}
                aria-hidden="true"
              >
                <span class="h-7 w-wick rounded-mark bg-accent"></span>
              </span>
              <span class="flex items-center gap-2 text-ui">
                <input type="radio" name={`${fieldId}-theme`} class="accent-accent" {checked} onchange={() => onThemeChange(option.theme)} />
                {option.label()}
              </span>
            </label>
          {/each}
        </div>
      </fieldset>
      <div class="flex flex-col gap-2">
        <label for={`${fieldId}-text-size`} class="text-ui-large font-semibold">{m["onboarding.reading.textSize"]()}</label>
        <div class="flex items-center gap-3.5">
          <span class="font-book text-ui-large" aria-hidden="true">{m["onboarding.reading.glyph"]()}</span>
          <input
            id={`${fieldId}-text-size`}
            type="range"
            class="flex-1 accent-accent"
            min={SLIDER_MIN}
            max={sliderMax}
            step={SLIDER_STEP}
            value={textSizeIndex(textSize)}
            aria-valuetext={TEXT_SIZE_LABEL[textSize]()}
            oninput={(event) => onTextSizeChange(textSizeAt(Number(event.currentTarget.value)))}
          />
          <span class="font-book text-preview-large" aria-hidden="true">{m["onboarding.reading.glyph"]()}</span>
        </div>
      </div>
      <div class="flex gap-5 rounded-piece bg-raised p-5" {...{ [TEXT_SIZE_ATTRIBUTE]: textSize }}>
        <Wick state={WICK_STATE.TRANSLATED} />
        <p class="m-0 font-book text-book">{m["onboarding.reading.sample"]()}</p>
      </div>
    </section>
  </div>

  <div class="flex w-full max-w-onboarding items-center justify-between gap-4">
    <Button variant={BUTTON_VARIANT.TEXT} onclick={onBack}>{m["onboarding.back"]()}</Button>
    <Button size={BUTTON_SIZE.LARGE} onclick={onContinue}>{m["onboarding.continue"]()}</Button>
  </div>
</OnboardingFrame>
