import type { ModelDto, ModelsOverviewDto, TierDto } from "../../shared/ipc";
import { MODEL_STATE, TIER } from "../models";
import {
  bytesToDownload,
  defaultTier,
  hasSpaceFor,
  nextStep,
  previousStep,
  readsOnBasicMeanwhile,
  stepNumber,
  TEXT_SIZE_ORDER,
  textSizeAt,
  textSizeIndex,
  tierChoices,
} from "./onboarding-flow";
import { TEXT_SIZE } from "../../shared/theme";
import { ONBOARDING_STEP } from "./types";

const GB = 1_000_000_000;

function model(overrides: Partial<ModelDto>): ModelDto {
  return {
    id: "hy-mt2-1.8b-q4-k-m",
    displayName: "Hy-MT2 1.8B",
    tier: TIER.MEDIUM,
    role: "primary",
    format: "gguf",
    license: "apache2",
    attributionRequired: false,
    sizeBytes: GB,
    pairs: null,
    supportsPair: true,
    state: { kind: MODEL_STATE.AVAILABLE },
    fits: true,
    recommended: false,
    preferred: false,
    active: false,
    ...overrides,
  };
}

const BASIC = model({ id: "opus-mt-en-es", tier: TIER.BASIC, format: "opusMt", sizeBytes: 300_000_000 });
const MEDIUM = model({ recommended: true });
const HIGH = model({ id: "hy-mt2-7b-q4-k-m", tier: TIER.HIGH, sizeBytes: 5 * GB });

function overview(models: ModelDto[], recommendedTier: TierDto = TIER.MEDIUM, freeDiskBytes: number | null = 200 * GB): ModelsOverviewDto {
  return {
    hardware: {
      totalRamBytes: 16 * GB,
      availableRamBytes: 10 * GB,
      cpuLogicalCores: 8,
      gpuName: null,
      gpuKind: null,
      vramBytes: null,
      freeDiskBytes,
    },
    recommendedTier,
    fittingTiers: [TIER.BASIC, TIER.MEDIUM, TIER.HIGH],
    models,
    preferredModel: null,
    activeModel: null,
    sourceLang: "en",
    targetLang: "es",
  };
}

describe("onboarding steps", () => {
  it("goes from welcome to tier, then storage and reading, then the first document", () => {
    expect(stepNumber(ONBOARDING_STEP.WELCOME)).toBe(1);
    expect(stepNumber(ONBOARDING_STEP.TIER)).toBe(2);
    expect(stepNumber(ONBOARDING_STEP.STORAGE)).toBe(3);
    expect(stepNumber(ONBOARDING_STEP.DOCUMENT)).toBe(4);
    expect(nextStep(ONBOARDING_STEP.WELCOME)).toBe(ONBOARDING_STEP.TIER);
    expect(nextStep(ONBOARDING_STEP.TIER)).toBe(ONBOARDING_STEP.STORAGE);
    expect(nextStep(ONBOARDING_STEP.STORAGE)).toBe(ONBOARDING_STEP.DOCUMENT);
    expect(nextStep(ONBOARDING_STEP.DOCUMENT)).toBe(ONBOARDING_STEP.DOCUMENT);
    expect(previousStep(ONBOARDING_STEP.STORAGE)).toBe(ONBOARDING_STEP.TIER);
    expect(previousStep(ONBOARDING_STEP.WELCOME)).toBe(ONBOARDING_STEP.WELCOME);
  });
});

describe("text size slider", () => {
  it("maps every slider position to a text size and back", () => {
    expect(TEXT_SIZE_ORDER.map((size) => textSizeAt(textSizeIndex(size)))).toEqual([...TEXT_SIZE_ORDER]);
    expect(textSizeIndex(TEXT_SIZE.SMALL)).toBe(0);
    expect(textSizeIndex(TEXT_SIZE.EXTRA_LARGE)).toBe(TEXT_SIZE_ORDER.length - 1);
  });

  it("clamps positions outside the slider", () => {
    expect(textSizeAt(-1)).toBe(TEXT_SIZE.SMALL);
    expect(textSizeAt(TEXT_SIZE_ORDER.length)).toBe(TEXT_SIZE.EXTRA_LARGE);
  });
});

describe("tierChoices", () => {
  it("pairs every tier with its usable primary model", () => {
    const choices = tierChoices(overview([BASIC, MEDIUM, HIGH]));

    expect(choices.map((choice) => [choice.tier, choice.model?.id, choice.fits, choice.recommended])).toEqual([
      [TIER.BASIC, BASIC.id, true, false],
      [TIER.MEDIUM, MEDIUM.id, true, true],
      [TIER.HIGH, HIGH.id, true, false],
      [TIER.MAX, undefined, false, false],
    ]);
  });
});

describe("defaultTier", () => {
  it("starts on the recommended tier", () => {
    expect(defaultTier(overview([BASIC, MEDIUM, HIGH]))).toBe(TIER.MEDIUM);
  });

  it("falls back to the highest fitting tier with a usable model", () => {
    expect(defaultTier(overview([BASIC, HIGH], TIER.MEDIUM))).toBe(TIER.HIGH);
  });

  it("falls back to basic when nothing else is usable", () => {
    expect(defaultTier(overview([], TIER.MEDIUM))).toBe(TIER.BASIC);
  });
});

describe("readsOnBasicMeanwhile", () => {
  it("is true when basic translates the pair and a bigger model was chosen", () => {
    expect(readsOnBasicMeanwhile([BASIC, MEDIUM], MEDIUM.id)).toBe(true);
    expect(readsOnBasicMeanwhile([BASIC, MEDIUM], BASIC.id)).toBe(false);
    expect(readsOnBasicMeanwhile([model({ ...BASIC, supportsPair: false }), MEDIUM], MEDIUM.id)).toBe(false);
  });
});

describe("disk space", () => {
  it("adds the bytes still missing from every planned download", () => {
    const partial = model({ ...MEDIUM, state: { kind: MODEL_STATE.PARTIAL, downloadedBytes: GB / 2 } });

    expect(bytesToDownload([BASIC, partial], [BASIC.id, partial.id])).toBe(300_000_000 + GB / 2);
  });

  it("checks the plan against the free space", () => {
    expect(hasSpaceFor(overview([HIGH], TIER.HIGH, 6 * GB), [HIGH.id])).toBe(true);
    expect(hasSpaceFor(overview([HIGH], TIER.HIGH, 4 * GB), [HIGH.id])).toBe(false);
    expect(hasSpaceFor(overview([HIGH], TIER.HIGH, null), [HIGH.id])).toBe(true);
  });
});
