export const SEARCH_SHORTCUT_KEY = "k";

export type HeaderLink = {
  readonly id: string;
  readonly label: string;
};

export type HeaderSearch = {
  readonly label: string;
  readonly placeholder: string;
  readonly value: string;
  readonly onInput: (value: string) => void;
  readonly onSubmit?: (value: string) => void;
};

export function isSearchShortcut(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey">): boolean {
  return (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === SEARCH_SHORTCUT_KEY;
}
