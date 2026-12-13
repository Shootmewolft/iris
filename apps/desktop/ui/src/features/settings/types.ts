import type { TextSize, ThemePreference } from "../../shared/theme";

export const UI_LANGUAGE_SYSTEM = "system";

export interface ReaderSettings {
  readonly uiLanguage: string;
  readonly targetLang: string;
  readonly theme: ThemePreference;
  readonly textSize: TextSize;
}
