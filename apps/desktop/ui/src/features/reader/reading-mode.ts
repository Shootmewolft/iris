import { m } from "../../shared/i18n";

export const READING_MODE = {
  READING: "reading",
  DUAL: "dual",
  ORIGINAL: "original",
} as const;

export type ReadingMode = (typeof READING_MODE)[keyof typeof READING_MODE];

export const READING_MODE_ORDER = [READING_MODE.READING, READING_MODE.DUAL, READING_MODE.ORIGINAL] as const satisfies readonly ReadingMode[];

export const READING_MODE_LABEL: Record<ReadingMode, () => string> = {
  [READING_MODE.READING]: () => m["reader.mode.reading"](),
  [READING_MODE.DUAL]: () => m["reader.mode.dual"](),
  [READING_MODE.ORIGINAL]: () => m["reader.mode.original"](),
};

const NEXT_STEP = 1;

export function nextReadingMode(mode: ReadingMode): ReadingMode {
  const index = READING_MODE_ORDER.indexOf(mode);
  return READING_MODE_ORDER[(index + NEXT_STEP) % READING_MODE_ORDER.length] ?? READING_MODE.READING;
}

export function toggledDualMode(mode: ReadingMode): ReadingMode {
  return mode === READING_MODE.DUAL ? READING_MODE.READING : READING_MODE.DUAL;
}

export function showsPage(mode: ReadingMode): boolean {
  return mode !== READING_MODE.READING;
}

export function showsTranslation(mode: ReadingMode): boolean {
  return mode !== READING_MODE.ORIGINAL;
}
