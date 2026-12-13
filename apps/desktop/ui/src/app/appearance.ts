import { baseLocale, extractLocaleFromNavigator, getLocale, isLocale, setLocale } from "../shared/i18n";
import { applyTextSize, themeState } from "../shared/theme";
import type { ReaderSettings } from "../features/settings";
import { LOCALE_ACTION, localeAction } from "./ui-language";

export function applyAppearance(settings: ReaderSettings): void {
  themeState.setPreference(settings.theme);
  applyTextSize(document.documentElement, settings.textSize);
  const systemLocale = extractLocaleFromNavigator() ?? baseLocale;
  const action = localeAction(settings.uiLanguage, getLocale(), systemLocale);
  if (action.kind === LOCALE_ACTION.SET && isLocale(action.locale)) {
    void setLocale(action.locale);
  }
}
