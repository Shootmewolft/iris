const DIACRITICS = /\p{Diacritic}/gu;
const DECOMPOSED = "NFD";

function normalized(text: string): string {
  return text.normalize(DECOMPOSED).replace(DIACRITICS, "").toLocaleLowerCase();
}

export function matchesQuery(query: string, ...texts: readonly string[]): boolean {
  const needle = normalized(query.trim());
  if (needle === "") return true;
  return texts.some((text) => normalized(text).includes(needle));
}
