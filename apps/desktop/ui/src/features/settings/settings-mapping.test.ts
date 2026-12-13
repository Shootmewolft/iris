import { describe, expect, it } from "vitest";
import { toReaderSettings, toSettingsDto } from "./settings-mapping";
import { UI_LANGUAGE_SYSTEM } from "./types";

describe("settings mapping", () => {
  it("maps a missing interface language to follow the system and back", () => {
    const dto = { uiLanguage: null, targetLang: "es", theme: "sepia", textSize: "large" } as const;
    const settings = toReaderSettings(dto);
    expect(settings.uiLanguage).toBe(UI_LANGUAGE_SYSTEM);
    expect(toSettingsDto(settings)).toEqual(dto);
  });

  it("keeps an explicit interface language", () => {
    const dto = { uiLanguage: "en", targetLang: "fr", theme: "dark", textSize: "small" } as const;
    expect(toSettingsDto(toReaderSettings(dto))).toEqual(dto);
  });
});
