import type { ModelDto, TierDto } from "../../shared/ipc";
import type { DownloadEstimate } from "./download-eta";

export const ONBOARDING_STEP = {
  WELCOME: "welcome",
  TIER: "tier",
  STORAGE: "storage",
  DOCUMENT: "document",
} as const;

export type OnboardingStep = (typeof ONBOARDING_STEP)[keyof typeof ONBOARDING_STEP];

export const ONBOARDING_STEPS: readonly OnboardingStep[] = [
  ONBOARDING_STEP.WELCOME,
  ONBOARDING_STEP.TIER,
  ONBOARDING_STEP.STORAGE,
  ONBOARDING_STEP.DOCUMENT,
];

export const STORAGE_KIND = {
  DATABASE: "database",
  MODELS: "models",
} as const;

export type StorageKind = (typeof STORAGE_KIND)[keyof typeof STORAGE_KIND];

export interface StorageLocations {
  readonly databasePath: string;
  readonly modelsDir: string;
  readonly homeDir: string | null;
  readonly freeBytes: number | null;
}

export const PROJECT = {
  AUTHOR: "Alvaro Pedrozo",
  AUTHOR_INITIALS: "AP",
} as const;

export interface TierChoice {
  readonly tier: TierDto;
  readonly fits: boolean;
  readonly recommended: boolean;
  readonly model: ModelDto | undefined;
}

export interface FirstDocument {
  readonly documentId: number;
  readonly section: number;
}

export interface FirstStepDownload {
  readonly tierTitle: string;
  readonly downloadedBytes: number;
  readonly totalBytes: number;
  readonly estimate: DownloadEstimate;
}
