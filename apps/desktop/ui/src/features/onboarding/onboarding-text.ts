export const INLINE_PLACEHOLDER = "\u0000";

const HOME_SHORTHAND = "~";
const PATH_SEPARATORS = ["/", "\\"] as const;
const LANGUAGE_DISPLAY: Intl.DisplayNamesOptions = { type: "language" };

export interface SplitText {
  readonly before: string;
  readonly after: string;
}

export function splitAroundPlaceholder(text: string, placeholder: string): SplitText {
  const index = text.indexOf(placeholder);
  if (index < 0) {
    return { before: text, after: "" };
  }
  return { before: text.slice(0, index), after: text.slice(index + placeholder.length) };
}

export function capitalize(text: string, locale: string): string {
  const [first = "", ...rest] = Array.from(text);
  return first.toLocaleUpperCase(locale) + rest.join("");
}

export function autonym(languageCode: string): string {
  const name = new Intl.DisplayNames([languageCode], LANGUAGE_DISPLAY).of(languageCode) ?? languageCode;
  return capitalize(name, languageCode);
}

export function displayPath(path: string, home: string | null): string {
  if (home === null || !path.startsWith(home)) {
    return path;
  }
  const rest = path.slice(home.length);
  const separator = PATH_SEPARATORS.find((candidate) => rest.startsWith(candidate));
  return separator === undefined ? path : HOME_SHORTHAND + rest;
}
