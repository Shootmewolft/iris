import { m } from "../../shared/i18n";
import type { DownloadFailureDto, ModelLicenseDto, TierDto } from "../../shared/ipc";
import { DOWNLOAD_FAILURE, MODEL_LICENSE, TIER } from "./types";

export const TIER_TITLE: Record<TierDto, () => string> = {
  [TIER.BASIC]: () => m["models.tier.basic.title"](),
  [TIER.MEDIUM]: () => m["models.tier.medium.title"](),
  [TIER.HIGH]: () => m["models.tier.high.title"](),
  [TIER.MAX]: () => m["models.tier.max.title"](),
};

export const TIER_DESCRIPTION: Record<TierDto, () => string> = {
  [TIER.BASIC]: () => m["models.tier.basic.description"](),
  [TIER.MEDIUM]: () => m["models.tier.medium.description"](),
  [TIER.HIGH]: () => m["models.tier.high.description"](),
  [TIER.MAX]: () => m["models.tier.max.description"](),
};

export const LICENSE_LABEL: Record<ModelLicenseDto, () => string> = {
  [MODEL_LICENSE.APACHE_2]: () => m["models.license.apache2"](),
  [MODEL_LICENSE.MIT]: () => m["models.license.mit"](),
  [MODEL_LICENSE.CC_BY_4]: () => m["models.license.ccBy4"](),
};

export const FAILURE_MESSAGE: Record<DownloadFailureDto, () => string> = {
  [DOWNLOAD_FAILURE.UNKNOWN_MODEL]: () => m["models.error.unknownModel"](),
  [DOWNLOAD_FAILURE.NOT_ALLOWED]: () => m["models.error.notAllowed"](),
  [DOWNLOAD_FAILURE.NOT_FOUND]: () => m["models.error.notFound"](),
  [DOWNLOAD_FAILURE.NETWORK]: () => m["models.error.network"](),
  [DOWNLOAD_FAILURE.INTEGRITY]: () => m["models.error.integrity"](),
  [DOWNLOAD_FAILURE.DISK_FULL]: () => m["models.error.diskFull"](),
  [DOWNLOAD_FAILURE.STORAGE]: () => m["models.error.storage"](),
};
