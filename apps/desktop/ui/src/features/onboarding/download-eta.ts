export const DOWNLOAD_ESTIMATE = {
  UNKNOWN: "unknown",
  UNDER_MINUTE: "underMinute",
  MINUTES: "minutes",
} as const;

export interface DownloadSample {
  readonly at: number;
  readonly bytes: number;
}

export type DownloadEstimate =
  | { readonly kind: typeof DOWNLOAD_ESTIMATE.UNKNOWN }
  | { readonly kind: typeof DOWNLOAD_ESTIMATE.UNDER_MINUTE }
  | { readonly kind: typeof DOWNLOAD_ESTIMATE.MINUTES; readonly minutes: number };

const MILLISECONDS_PER_MINUTE = 60_000;
const ONE_MINUTE = 1;

export function estimateDownload(start: DownloadSample, latest: DownloadSample, totalBytes: number): DownloadEstimate {
  const elapsed = latest.at - start.at;
  const received = latest.bytes - start.bytes;
  if (elapsed <= 0 || received <= 0) {
    return { kind: DOWNLOAD_ESTIMATE.UNKNOWN };
  }
  const bytesPerMinute = (received / elapsed) * MILLISECONDS_PER_MINUTE;
  const minutesLeft = Math.max(totalBytes - latest.bytes, 0) / bytesPerMinute;
  if (minutesLeft < ONE_MINUTE) {
    return { kind: DOWNLOAD_ESTIMATE.UNDER_MINUTE };
  }
  return { kind: DOWNLOAD_ESTIMATE.MINUTES, minutes: Math.ceil(minutesLeft) };
}
