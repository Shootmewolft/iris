export const NUMBER_FIELD_WIDTH = {
  NARROW: "narrow",
  REGULAR: "regular",
  WIDE: "wide",
} as const;

export type NumberFieldWidth = (typeof NUMBER_FIELD_WIDTH)[keyof typeof NUMBER_FIELD_WIDTH];

export const NUMBER_FIELD_WIDTH_CLASS = {
  [NUMBER_FIELD_WIDTH.NARROW]: "w-number-narrow",
  [NUMBER_FIELD_WIDTH.REGULAR]: "w-number-regular",
  [NUMBER_FIELD_WIDTH.WIDE]: "w-number-wide",
} as const satisfies Record<NumberFieldWidth, string>;

export function parseNumberInput(raw: string, min?: number, max?: number): number | null {
  const trimmed = raw.trim();
  if (trimmed === "") {
    return null;
  }
  const parsed = Number(trimmed);
  if (!Number.isFinite(parsed)) {
    return null;
  }
  const atLeastMin = min === undefined ? parsed : Math.max(min, parsed);
  return max === undefined ? atLeastMin : Math.min(max, atLeastMin);
}
