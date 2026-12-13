export const OCR_STATUS = {
  LOADING: "loading",
  MISSING: "missing",
  INSTALLING: "installing",
  INSTALLED: "installed",
  FAILED: "failed",
} as const;

export type OcrStatus = (typeof OCR_STATUS)[keyof typeof OCR_STATUS];
