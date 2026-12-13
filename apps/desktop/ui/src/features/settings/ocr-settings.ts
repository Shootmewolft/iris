import type { OcrEngineDto, OcrFlagBelowDto } from "../../shared/ipc";

export const OCR_ENGINE = {
  OCRS: "ocrs",
  TESSERACT: "tesseract",
} as const satisfies Record<string, OcrEngineDto>;

export type OcrEngine = (typeof OCR_ENGINE)[keyof typeof OCR_ENGINE];

export const OCR_FLAG_BELOW = {
  BELOW_70: "below70",
  BELOW_85: "below85",
} as const satisfies Record<string, OcrFlagBelowDto>;

export type OcrFlagBelow = (typeof OCR_FLAG_BELOW)[keyof typeof OCR_FLAG_BELOW];

const OCR_ENGINES: readonly string[] = Object.values(OCR_ENGINE);
const OCR_FLAG_BELOW_CHOICES: readonly string[] = Object.values(OCR_FLAG_BELOW);

export function isOcrEngine(value: string): value is OcrEngine {
  return OCR_ENGINES.includes(value);
}

export function isOcrFlagBelow(value: string): value is OcrFlagBelow {
  return OCR_FLAG_BELOW_CHOICES.includes(value);
}
