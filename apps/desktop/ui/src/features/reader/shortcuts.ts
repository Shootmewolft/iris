import { m } from "../../shared/i18n";
import { KEY } from "../../shared/keyboard/keys";

export const READER_ACTION = {
  PALETTE: "palette",
  PREVIOUS_PAGE: "previousPage",
  NEXT_PAGE: "nextPage",
  NEXT_PARAGRAPH: "nextParagraph",
  PREVIOUS_PARAGRAPH: "previousParagraph",
  SHOW_ORIGINAL: "showOriginal",
  EDIT: "edit",
  TOGGLE_DUAL: "toggleDual",
  CLOSE: "close",
  CONFIRM: "confirm",
  EXPORT: "export",
  SEARCH: "search",
  NOTE: "note",
  TRANSLATE_CHAPTER: "translateChapter",
} as const;

export type ReaderAction = (typeof READER_ACTION)[keyof typeof READER_ACTION];

export interface Shortcut {
  readonly key: string;
  readonly command: boolean;
  readonly ariaKeys: string;
  readonly label: () => string;
  readonly global: boolean;
}

export const READER_SHORTCUTS = {
  [READER_ACTION.PALETTE]: { key: "k", command: true, ariaKeys: "Control+K", label: () => m["reader.keys.palette"](), global: true },
  [READER_ACTION.PREVIOUS_PAGE]: { key: KEY.ARROW_LEFT, command: false, ariaKeys: KEY.ARROW_LEFT, label: () => m["reader.keys.previousPage"](), global: true },
  [READER_ACTION.NEXT_PAGE]: { key: KEY.ARROW_RIGHT, command: false, ariaKeys: KEY.ARROW_RIGHT, label: () => m["reader.keys.nextPage"](), global: true },
  [READER_ACTION.NEXT_PARAGRAPH]: { key: "j", command: false, ariaKeys: "J", label: () => m["reader.keys.nextParagraph"](), global: true },
  [READER_ACTION.PREVIOUS_PARAGRAPH]: { key: "k", command: false, ariaKeys: "K", label: () => m["reader.keys.previousParagraph"](), global: true },
  [READER_ACTION.SHOW_ORIGINAL]: { key: "o", command: false, ariaKeys: "O", label: () => m["reader.keys.showOriginal"](), global: true },
  [READER_ACTION.EDIT]: { key: "e", command: false, ariaKeys: "E", label: () => m["reader.keys.edit"](), global: true },
  [READER_ACTION.TOGGLE_DUAL]: { key: "m", command: false, ariaKeys: "M", label: () => m["reader.keys.dual"](), global: true },
  [READER_ACTION.CLOSE]: { key: KEY.ESCAPE, command: false, ariaKeys: KEY.ESCAPE, label: () => m["reader.keys.close"](), global: true },
  [READER_ACTION.CONFIRM]: { key: KEY.ENTER, command: false, ariaKeys: KEY.ENTER, label: () => m["reader.keys.enter"](), global: false },
  [READER_ACTION.EXPORT]: { key: "e", command: true, ariaKeys: "Control+E", label: () => m["reader.keys.export"](), global: true },
  [READER_ACTION.SEARCH]: { key: "f", command: true, ariaKeys: "Control+F", label: () => m["reader.keys.search"](), global: true },
  [READER_ACTION.NOTE]: { key: "n", command: false, ariaKeys: "N", label: () => m["reader.keys.note"](), global: true },
  [READER_ACTION.TRANSLATE_CHAPTER]: { key: "t", command: true, ariaKeys: "Control+T", label: () => m["reader.keys.translateChapter"](), global: true },
} as const satisfies Record<ReaderAction, Shortcut>;

const GLOBAL_ACTIONS = (Object.keys(READER_SHORTCUTS) as ReaderAction[]).filter((action) => READER_SHORTCUTS[action].global);

const SINGLE_CHARACTER = 1;

export type ShortcutPress = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey">;

export function readerActionFor(press: ShortcutPress): ReaderAction | undefined {
  if (press.altKey) {
    return undefined;
  }
  const command = press.ctrlKey || press.metaKey;
  const key = press.key.length === SINGLE_CHARACTER ? press.key.toLowerCase() : press.key;
  return GLOBAL_ACTIONS.find((action) => READER_SHORTCUTS[action].key === key && READER_SHORTCUTS[action].command === command);
}
