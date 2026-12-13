import { UI_LANGUAGE_SYSTEM } from "../features/settings";

export const LOCALE_ACTION = {
  KEEP: "keep",
  SET: "set",
} as const;

export type LocaleAction =
  | { readonly kind: typeof LOCALE_ACTION.KEEP }
  | { readonly kind: typeof LOCALE_ACTION.SET; readonly locale: string };

export function localeAction(uiLanguage: string, activeLocale: string, systemLocale: string): LocaleAction {
  const wanted = uiLanguage === UI_LANGUAGE_SYSTEM ? systemLocale : uiLanguage;
  return wanted === activeLocale ? { kind: LOCALE_ACTION.KEEP } : { kind: LOCALE_ACTION.SET, locale: wanted };
}
