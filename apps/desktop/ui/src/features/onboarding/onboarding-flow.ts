import type { ModelDto, ModelStateDto, ModelsOverviewDto, TierDto } from "../../shared/ipc";
import { TEXT_SIZE, type TextSize } from "../../shared/theme";
import { MODEL_STATE, TIER, TIER_ORDER, primaryModelFor } from "../models";
import { ONBOARDING_STEPS, type OnboardingStep, type TierChoice } from "./types";

const FIRST_STEP_NUMBER = 1;

export const TEXT_SIZE_ORDER: readonly TextSize[] = [TEXT_SIZE.SMALL, TEXT_SIZE.MEDIUM, TEXT_SIZE.LARGE, TEXT_SIZE.EXTRA_LARGE];

export function textSizeIndex(size: TextSize): number {
  return Math.max(TEXT_SIZE_ORDER.indexOf(size), 0);
}

export function textSizeAt(index: number): TextSize {
  const clamped = Math.min(Math.max(Math.round(index), 0), TEXT_SIZE_ORDER.length - 1);
  return TEXT_SIZE_ORDER[clamped] ?? TEXT_SIZE.MEDIUM;
}

export function stepNumber(step: OnboardingStep): number {
  return ONBOARDING_STEPS.indexOf(step) + FIRST_STEP_NUMBER;
}

export function nextStep(step: OnboardingStep): OnboardingStep {
  const index = ONBOARDING_STEPS.indexOf(step);
  return ONBOARDING_STEPS[Math.min(index + 1, ONBOARDING_STEPS.length - 1)] ?? step;
}

export function previousStep(step: OnboardingStep): OnboardingStep {
  const index = ONBOARDING_STEPS.indexOf(step);
  return ONBOARDING_STEPS[Math.max(index - 1, 0)] ?? step;
}

export function tierChoices(overview: ModelsOverviewDto): TierChoice[] {
  return TIER_ORDER.map((tier) => ({
    tier,
    fits: overview.fittingTiers.includes(tier),
    recommended: overview.recommendedTier === tier,
    model: primaryModelFor(overview.models, tier),
  }));
}

export function defaultTier(overview: ModelsOverviewDto): TierDto {
  const choices = tierChoices(overview).filter((choice) => choice.model !== undefined);
  const recommended = choices.find((choice) => choice.recommended);
  const highestFitting = choices.filter((choice) => choice.fits).at(-1);
  return recommended?.tier ?? highestFitting?.tier ?? TIER.BASIC;
}

export function readsOnBasicMeanwhile(models: readonly ModelDto[], chosenId: string): boolean {
  const basic = primaryModelFor(models, TIER.BASIC);
  return basic !== undefined && basic.id !== chosenId;
}

function remainingBytes(model: ModelDto): number {
  const state: ModelStateDto = model.state;
  switch (state.kind) {
    case MODEL_STATE.INSTALLED:
      return 0;
    case MODEL_STATE.PARTIAL:
    case MODEL_STATE.DOWNLOADING:
      return Math.max(model.sizeBytes - state.downloadedBytes, 0);
    case MODEL_STATE.AVAILABLE:
      return model.sizeBytes;
  }
}

export function bytesToDownload(models: readonly ModelDto[], plan: readonly string[]): number {
  return models.filter((model) => plan.includes(model.id)).reduce((total, model) => total + remainingBytes(model), 0);
}

export function hasSpaceFor(overview: ModelsOverviewDto, plan: readonly string[]): boolean {
  const free = overview.hardware.freeDiskBytes;
  return free === null || free >= bytesToDownload(overview.models, plan);
}
