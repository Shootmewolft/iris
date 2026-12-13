export const LOCALE = {
  ES: "es",
  EN: "en",
} as const;

export type Locale = (typeof LOCALE)[keyof typeof LOCALE];

export const DEFAULT_LOCALE: Locale = LOCALE.ES;

export const LOCALES: readonly Locale[] = [LOCALE.ES, LOCALE.EN];

export const OPEN_GRAPH_LOCALE: Record<Locale, string> = {
  [LOCALE.ES]: "es_ES",
  [LOCALE.EN]: "en_US",
};

export const SECTION_ID = {
  CONTENT: "content",
  HOW: "how",
  PRIVACY: "privacy",
  REQUIREMENTS: "requirements",
  QUESTIONS: "questions",
  DOWNLOAD: "download",
} as const;

export function localeHome(locale: Locale): string {
  const base = import.meta.env.BASE_URL.endsWith("/") ? import.meta.env.BASE_URL : `${import.meta.env.BASE_URL}/`;
  return locale === DEFAULT_LOCALE ? base : `${base}${locale}/`;
}
