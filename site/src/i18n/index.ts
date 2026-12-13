import { en } from "./en";
import { es, type Copy } from "./es";
import { LOCALE, type Locale } from "./locales";

const COPY: Record<Locale, Copy> = {
  [LOCALE.ES]: es,
  [LOCALE.EN]: en,
};

export function copyFor(locale: Locale): Copy {
  return COPY[locale];
}

export type { Copy };
export * from "./locales";
