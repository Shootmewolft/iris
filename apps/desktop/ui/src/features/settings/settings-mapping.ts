import type { SettingsDto } from "../../shared/ipc";
import { UI_LANGUAGE_SYSTEM, type ReaderSettings } from "./types";

export function toReaderSettings(dto: SettingsDto): ReaderSettings {
  return {
    uiLanguage: dto.uiLanguage ?? UI_LANGUAGE_SYSTEM,
    targetLang: dto.targetLang,
    theme: dto.theme,
    textSize: dto.textSize,
  };
}

export function toSettingsDto(settings: ReaderSettings): SettingsDto {
  return {
    uiLanguage: settings.uiLanguage === UI_LANGUAGE_SYSTEM ? null : settings.uiLanguage,
    targetLang: settings.targetLang,
    theme: settings.theme,
    textSize: settings.textSize,
  };
}
