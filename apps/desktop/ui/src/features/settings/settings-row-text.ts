import { m } from "../../shared/i18n";
import { SETTING_ROW, type SettingRow } from "./settings-rows";

const ROW_TEXT: Record<SettingRow, () => readonly string[]> = {
  [SETTING_ROW.UI_LANGUAGE]: () => [m["settings.uiLanguage.title"](), m["settings.uiLanguage.hint"]()],
  [SETTING_ROW.TARGET]: () => [m["settings.target.title"](), m["settings.target.hint"]()],
  [SETTING_ROW.SOURCE]: () => [m["settings.source.title"](), m["settings.source.hint"]()],
  [SETTING_ROW.THEME]: () => [m["app.theme.label"](), m["settings.theme.hint"]()],
  [SETTING_ROW.TEXT_SIZE]: () => [m["settings.textSize.label"](), m["settings.textSize.hint"]()],
  [SETTING_ROW.DATABASE]: () => [m["settings.database.title"](), m["settings.database.hint"]()],
  [SETTING_ROW.MODELS_DIR]: () => [m["settings.modelsDir.title"](), m["settings.modelsDir.hint"]()],
  [SETTING_ROW.IMAGE_CACHE]: () => [m["settings.imageCache.title"](), m["settings.imageCache.hint"]()],
  [SETTING_ROW.BACKUP]: () => [m["backup.title"](), m["settings.backup.hint"]()],
  [SETTING_ROW.ORIGIN]: () => [m["settings.origin.title"](), m["settings.origin.hint"]()],
  [SETTING_ROW.ACCELERATION]: () => [m["settings.acceleration.title"](), m["settings.acceleration.hint"]()],
  [SETTING_ROW.GPU_LAYERS]: () => [m["settings.gpuLayers.title"](), m["settings.gpuLayers.hint"]()],
  [SETTING_ROW.PARAMETERS]: () => [
    m["settings.parameters.title"](),
    m["settings.parameters.hint"](),
    m["settings.context.label"](),
    m["settings.threads.label"](),
    m["settings.temperature.label"](),
  ],
  [SETTING_ROW.MEMORY]: () => [m["settings.memory.title"](), m["settings.memory.hint"]()],
  [SETTING_ROW.PACE]: () => [
    m["settings.pace.title"](),
    m["settings.pace.hint"](),
    m["settings.lookAhead.label"](),
    m["settings.contextParagraphs.label"](),
  ],
  [SETTING_ROW.INSTRUCTIONS]: () => [m["settings.instructions.title"](), m["settings.instructions.hint"]()],
  [SETTING_ROW.SKIP]: () => [
    m["settings.skip.title"](),
    m["settings.skip.hint"](),
    m["settings.skip.code"](),
    m["settings.skip.formula"](),
    m["settings.skip.urls"](),
    m["settings.skip.bibliography"](),
  ],
  [SETTING_ROW.OCR]: () => [
    m["settings.ocr.title"](),
    m["settings.ocr.hint"](),
    m["settings.ocr.engineTesseract"](),
    m["settings.ocr.flagBelow"](),
  ],
  [SETTING_ROW.DEVELOPER]: () => [m["settings.developer.title"](), m["settings.developer.hint"]()],
  [SETTING_ROW.LAN]: () => [m["settings.lan.title"](), m["settings.lan.hint"](), m["settings.lan.toggle"]()],
  [SETTING_ROW.ABOUT]: () => [m["about.title"](), m["settings.about.madeBy"]()],
};

export function rowTexts(row: SettingRow): readonly string[] {
  return ROW_TEXT[row]();
}
