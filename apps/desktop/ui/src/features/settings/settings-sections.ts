import { matchesQuery } from "./settings-filter";
import { SETTING_ROW, type SettingRow } from "./settings-rows";

export const SETTINGS_SECTION = {
  LANGUAGE: "language",
  READING: "reading",
  STORAGE: "storage",
  ENGINE: "engine",
  TRANSLATION: "translation",
  ADVANCED: "advanced",
  ABOUT: "about",
} as const;

export type SettingsSection = (typeof SETTINGS_SECTION)[keyof typeof SETTINGS_SECTION];

export const SECTION_ROWS: Record<SettingsSection, readonly SettingRow[]> = {
  [SETTINGS_SECTION.LANGUAGE]: [SETTING_ROW.UI_LANGUAGE, SETTING_ROW.TARGET, SETTING_ROW.SOURCE],
  [SETTINGS_SECTION.READING]: [SETTING_ROW.THEME, SETTING_ROW.TEXT_SIZE],
  [SETTINGS_SECTION.STORAGE]: [SETTING_ROW.DATABASE, SETTING_ROW.MODELS_DIR, SETTING_ROW.IMAGE_CACHE, SETTING_ROW.BACKUP],
  [SETTINGS_SECTION.ENGINE]: [
    SETTING_ROW.ORIGIN,
    SETTING_ROW.ACCELERATION,
    SETTING_ROW.GPU_LAYERS,
    SETTING_ROW.PARAMETERS,
    SETTING_ROW.MEMORY,
  ],
  [SETTINGS_SECTION.TRANSLATION]: [SETTING_ROW.PACE, SETTING_ROW.INSTRUCTIONS, SETTING_ROW.SKIP],
  [SETTINGS_SECTION.ADVANCED]: [SETTING_ROW.OCR, SETTING_ROW.DEVELOPER, SETTING_ROW.LAN],
  [SETTINGS_SECTION.ABOUT]: [SETTING_ROW.ABOUT],
};

export function shownRows(query: string, textsOf: (row: SettingRow) => readonly string[]): ReadonlySet<SettingRow> {
  return new Set(Object.values(SETTING_ROW).filter((row) => matchesQuery(query, ...textsOf(row))));
}

export function shownSections(rows: ReadonlySet<SettingRow>): ReadonlySet<SettingsSection> {
  return new Set(
    (Object.keys(SECTION_ROWS) as SettingsSection[]).filter((section) => SECTION_ROWS[section].some((row) => rows.has(row))),
  );
}
