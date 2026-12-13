import type { DownloadFailureDto, ModelDto, ModelLicenseDto, ModelStateDto, TierDto } from "../../shared/ipc";

export const TIER = {
  BASIC: "basic",
  MEDIUM: "medium",
  HIGH: "high",
  MAX: "max",
} as const satisfies Record<string, TierDto>;

export const TIER_ORDER: readonly TierDto[] = [TIER.BASIC, TIER.MEDIUM, TIER.HIGH, TIER.MAX];

export const MODEL_STATE = {
  AVAILABLE: "available",
  PARTIAL: "partial",
  DOWNLOADING: "downloading",
  INSTALLED: "installed",
} as const satisfies Record<string, ModelStateDto["kind"]>;

export const MODEL_ACTION = {
  DOWNLOAD: "download",
  RESUME: "resume",
  CANCEL: "cancel",
  REMOVE: "remove",
  PREFER: "prefer",
} as const;

export type ModelAction = (typeof MODEL_ACTION)[keyof typeof MODEL_ACTION];

export const DOWNLOAD_FAILURE = {
  UNKNOWN_MODEL: "unknownModel",
  NOT_ALLOWED: "notAllowed",
  NOT_FOUND: "notFound",
  NETWORK: "network",
  INTEGRITY: "integrity",
  DISK_FULL: "diskFull",
  STORAGE: "storage",
} as const satisfies Record<string, DownloadFailureDto>;

export const MODEL_LICENSE = {
  APACHE_2: "apache2",
  MIT: "mit",
  CC_BY_4: "ccBy4",
} as const satisfies Record<string, ModelLicenseDto>;

export const MODEL_ROLE = {
  PRIMARY: "primary",
  ALTERNATIVE: "alternative",
} as const;

export interface TierGroup {
  readonly tier: TierDto;
  readonly fits: boolean;
  readonly recommended: boolean;
  readonly models: readonly ModelDto[];
}

export interface FlameTier {
  readonly tier: TierDto;
  readonly fits: boolean;
  readonly recommended: boolean;
}

export interface ModelsFailure {
  readonly modelName: string;
  readonly reason: DownloadFailureDto | null;
}
