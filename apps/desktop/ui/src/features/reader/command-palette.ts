import { m } from "../../shared/i18n";
import type { SnippetDto } from "../../shared/ipc";
import type { OutlineChapter } from "./overview-mapping";
import { READING_MODE, READING_MODE_ORDER, type ReadingMode } from "./reading-mode";
import { READER_ACTION, READER_SHORTCUTS } from "./shortcuts";
import type { ReaderChapter } from "./types";

export const PALETTE_GROUP = {
  CHAPTERS: "chapters",
  GLOSSARY: "glossary",
  ACTIONS: "actions",
  SEARCH: "search",
} as const;

export type PaletteGroup = (typeof PALETTE_GROUP)[keyof typeof PALETTE_GROUP];

export const PALETTE_GROUP_ORDER = [PALETTE_GROUP.SEARCH, PALETTE_GROUP.CHAPTERS, PALETTE_GROUP.GLOSSARY, PALETTE_GROUP.ACTIONS] as const satisfies readonly PaletteGroup[];

export const PALETTE_GROUP_LABEL: Record<PaletteGroup, () => string> = {
  [PALETTE_GROUP.CHAPTERS]: () => m["reader.palette.chapters"](),
  [PALETTE_GROUP.GLOSSARY]: () => m["reader.palette.glossary"](),
  [PALETTE_GROUP.ACTIONS]: () => m["reader.palette.actions"](),
  [PALETTE_GROUP.SEARCH]: () => m["reader.palette.search"](),
};

export const PALETTE_COMMAND = {
  GO_TO_PAGE: "goToPage",
  MODE: "mode",
  SETTINGS: "settings",
  LIBRARY: "library",
  GLOSSARY: "glossary",
  EXPORT: "export",
  NOTES: "notes",
  TRANSLATE_ALL: "translateAll",
  PAUSE_BACKGROUND: "pauseBackground",
  SEARCH_HIT: "searchHit",
  TRANSLATE_CHAPTER: "translateChapter",
  RETRANSLATE_DOCUMENT: "retranslateDocument",
} as const;

export type PaletteCommand =
  | { readonly kind: typeof PALETTE_COMMAND.GO_TO_PAGE; readonly page: number }
  | { readonly kind: typeof PALETTE_COMMAND.MODE; readonly mode: ReadingMode }
  | { readonly kind: typeof PALETTE_COMMAND.SETTINGS }
  | { readonly kind: typeof PALETTE_COMMAND.LIBRARY }
  | { readonly kind: typeof PALETTE_COMMAND.GLOSSARY }
  | { readonly kind: typeof PALETTE_COMMAND.EXPORT }
  | { readonly kind: typeof PALETTE_COMMAND.NOTES }
  | { readonly kind: typeof PALETTE_COMMAND.TRANSLATE_ALL }
  | { readonly kind: typeof PALETTE_COMMAND.PAUSE_BACKGROUND }
  | { readonly kind: typeof PALETTE_COMMAND.TRANSLATE_CHAPTER }
  | { readonly kind: typeof PALETTE_COMMAND.RETRANSLATE_DOCUMENT }
  | { readonly kind: typeof PALETTE_COMMAND.SEARCH_HIT; readonly section: number; readonly paragraphId: string };

export const PALETTE_BACKGROUND = {
  IDLE: "idle",
  RUNNING: "running",
  PAUSED: "paused",
  COMPLETED: "completed",
} as const;

export type PaletteBackground = (typeof PALETTE_BACKGROUND)[keyof typeof PALETTE_BACKGROUND];

export interface PaletteSearchHit {
  readonly id: string;
  readonly label: string;
  readonly hint: string;
  readonly snippet: SnippetDto;
  readonly section: number;
  readonly paragraphId: string;
}

export interface PaletteStudy {
  readonly canOpenNotes?: boolean;
  readonly background?: PaletteBackground;
  readonly searchHits?: readonly PaletteSearchHit[];
  readonly searchOnly?: boolean;
  readonly searchNotice?: string;
  readonly onQueryChange?: (query: string) => void;
}

export interface PaletteTerm {
  readonly source: string;
  readonly translation?: string;
  readonly paragraphs: number;
}

export interface PaletteItem {
  readonly id: string;
  readonly group: PaletteGroup;
  readonly label: string;
  readonly hint?: string;
  readonly keys?: string;
  readonly snippet?: SnippetDto;
  readonly lit?: boolean;
  readonly translation?: string;
  readonly command: PaletteCommand;
}

export interface PaletteContext {
  readonly query: string;
  readonly chapters: readonly OutlineChapter[];
  readonly pageCount: number;
  readonly mode: ReadingMode;
  readonly canOpenSettings: boolean;
  readonly canOpenGlossary?: boolean;
  readonly terms?: readonly PaletteTerm[];
  readonly canExport?: boolean;
  readonly canRetranslateDocument?: boolean;
  readonly study?: PaletteStudy;
  readonly chapter?: ReaderChapter;
}

const ITEM_ID = {
  CHAPTER: "chapter",
  GO_TO_PAGE: "go-to-page",
  MODE: "mode",
  SETTINGS: "settings",
  LIBRARY: "library",
  TERM: "term",
  GLOSSARY: "glossary",
  EXPORT: "export",
  NOTES: "notes",
  BACKGROUND: "background",
  SEARCH: "search",
  TRANSLATE_CHAPTER: "translate-chapter",
  RETRANSLATE_DOCUMENT: "retranslate-document",
} as const;

const ONE_PARAGRAPH = 1;
const ID_SEPARATOR = "-";
const FIRST_PAGE = 1;
const PAGE_NUMBER = /^\d+$/;
const DIACRITICS = /\p{Diacritic}/gu;
const DECOMPOSED = "NFD";

const MODE_ACTION_LABEL: Record<ReadingMode, () => string> = {
  [READING_MODE.READING]: () => m["reader.palette.modeReading"](),
  [READING_MODE.DUAL]: () => m["reader.palette.modeDual"](),
  [READING_MODE.ORIGINAL]: () => m["reader.palette.modeOriginal"](),
};

const MODE_ACTION_KEYS: Partial<Record<ReadingMode, () => string>> = {
  [READING_MODE.DUAL]: READER_SHORTCUTS[READER_ACTION.TOGGLE_DUAL].label,
};

function normalized(text: string): string {
  return text.normalize(DECOMPOSED).replace(DIACRITICS, "").toLocaleLowerCase().trim();
}

function typedPage(query: string, pageCount: number): number | undefined {
  const trimmed = query.trim();
  if (!PAGE_NUMBER.test(trimmed)) {
    return undefined;
  }
  const page = Number(trimmed);
  return page >= FIRST_PAGE && page <= pageCount ? page : undefined;
}

function chapterItems(chapters: readonly OutlineChapter[]): PaletteItem[] {
  return chapters.map((chapter) => ({
    id: [ITEM_ID.CHAPTER, chapter.id].join(ID_SEPARATOR),
    group: PALETTE_GROUP.CHAPTERS,
    label: chapter.title,
    hint: chapter.translated ? m["reader.palette.chapterPage"]({ page: chapter.page }) : m["reader.palette.untranslatedHint"]({ page: chapter.page }),
    lit: chapter.translated,
    command: { kind: PALETTE_COMMAND.GO_TO_PAGE, page: chapter.page },
  }));
}

function termItems(terms: readonly PaletteTerm[], query: string): PaletteItem[] {
  if (query === "") {
    return [];
  }
  return terms
    .filter((term) => normalized(term.source).includes(query) || (term.translation !== undefined && normalized(term.translation).includes(query)))
    .map((term) => ({
      id: [ITEM_ID.TERM, term.source].join(ID_SEPARATOR),
      group: PALETTE_GROUP.GLOSSARY,
      label: term.source,
      translation: term.translation ?? m["reader.palette.termKept"](),
      hint: term.paragraphs === ONE_PARAGRAPH ? m["reader.palette.termParagraphsOne"]() : m["reader.palette.termParagraphs"]({ count: term.paragraphs }),
      command: { kind: PALETTE_COMMAND.GLOSSARY },
    }));
}

function actionItems(context: PaletteContext): PaletteItem[] {
  const modes: PaletteItem[] = READING_MODE_ORDER.filter((mode) => mode !== context.mode).map((mode) => ({
    id: [ITEM_ID.MODE, mode].join(ID_SEPARATOR),
    group: PALETTE_GROUP.ACTIONS,
    label: MODE_ACTION_LABEL[mode](),
    keys: MODE_ACTION_KEYS[mode]?.(),
    command: { kind: PALETTE_COMMAND.MODE, mode },
  }));
  const settings: PaletteItem[] = context.canOpenSettings
    ? [{ id: ITEM_ID.SETTINGS, group: PALETTE_GROUP.ACTIONS, label: m["reader.palette.settings"](), command: { kind: PALETTE_COMMAND.SETTINGS } }]
    : [];
  const library: PaletteItem = {
    id: ITEM_ID.LIBRARY,
    group: PALETTE_GROUP.ACTIONS,
    label: m["reader.palette.library"](),
    command: { kind: PALETTE_COMMAND.LIBRARY },
  };
  const glossary: PaletteItem[] = context.canOpenGlossary
    ? [{ id: ITEM_ID.GLOSSARY, group: PALETTE_GROUP.ACTIONS, label: m["reader.palette.openGlossary"](), command: { kind: PALETTE_COMMAND.GLOSSARY } }]
    : [];
  const exporting: PaletteItem[] = context.canExport
    ? [
        {
          id: ITEM_ID.EXPORT,
          group: PALETTE_GROUP.ACTIONS,
          label: m["reader.palette.export"](),
          keys: READER_SHORTCUTS[READER_ACTION.EXPORT].label(),
          command: { kind: PALETTE_COMMAND.EXPORT },
        },
      ]
    : [];
  const chapter = context.chapter;
  const translateChapter: PaletteItem[] =
    chapter === undefined || chapter.translated
      ? []
      : [
          {
            id: ITEM_ID.TRANSLATE_CHAPTER,
            group: PALETTE_GROUP.ACTIONS,
            label: m["reader.palette.translateChapter"]({ chapter: chapter.number }),
            keys: READER_SHORTCUTS[READER_ACTION.TRANSLATE_CHAPTER].label(),
            command: { kind: PALETTE_COMMAND.TRANSLATE_CHAPTER },
          },
        ];
  const retranslate: PaletteItem[] = context.canRetranslateDocument
    ? [
        {
          id: ITEM_ID.RETRANSLATE_DOCUMENT,
          group: PALETTE_GROUP.ACTIONS,
          label: m["reader.palette.retranslateDocument"](),
          command: { kind: PALETTE_COMMAND.RETRANSLATE_DOCUMENT },
        },
      ]
    : [];
  return [...translateChapter, ...modes, ...glossary, ...exporting, ...retranslate, ...studyItems(context.study ?? {}), ...settings, library];
}

const BACKGROUND_ACTION: Record<PaletteBackground, { label: () => string; command: PaletteCommand } | undefined> = {
  [PALETTE_BACKGROUND.IDLE]: { label: () => m["reader.palette.translateAll"](), command: { kind: PALETTE_COMMAND.TRANSLATE_ALL } },
  [PALETTE_BACKGROUND.RUNNING]: { label: () => m["reader.palette.pauseBackground"](), command: { kind: PALETTE_COMMAND.PAUSE_BACKGROUND } },
  [PALETTE_BACKGROUND.PAUSED]: { label: () => m["reader.palette.resumeBackground"](), command: { kind: PALETTE_COMMAND.TRANSLATE_ALL } },
  [PALETTE_BACKGROUND.COMPLETED]: undefined,
};

function studyItems(study: PaletteStudy): PaletteItem[] {
  const notes: PaletteItem[] = study.canOpenNotes
    ? [{ id: ITEM_ID.NOTES, group: PALETTE_GROUP.ACTIONS, label: m["reader.palette.notes"](), command: { kind: PALETTE_COMMAND.NOTES } }]
    : [];
  const action = study.background === undefined ? undefined : BACKGROUND_ACTION[study.background];
  const background: PaletteItem[] = action ? [{ id: ITEM_ID.BACKGROUND, group: PALETTE_GROUP.ACTIONS, label: action.label(), command: action.command }] : [];
  return [...notes, ...background];
}

function searchItems(hits: readonly PaletteSearchHit[]): PaletteItem[] {
  return hits.map((hit) => ({
    id: [ITEM_ID.SEARCH, hit.id].join(ID_SEPARATOR),
    group: PALETTE_GROUP.SEARCH,
    label: hit.label,
    hint: hit.hint,
    snippet: hit.snippet,
    command: { kind: PALETTE_COMMAND.SEARCH_HIT, section: hit.section, paragraphId: hit.paragraphId },
  }));
}

export function paletteItems(context: PaletteContext): PaletteItem[] {
  const query = normalized(context.query);
  const matches = (item: PaletteItem) => normalized(item.label).includes(query);
  const page = typedPage(context.query, context.pageCount);
  const goToPage: PaletteItem[] =
    page === undefined
      ? []
      : [
          {
            id: ITEM_ID.GO_TO_PAGE,
            group: PALETTE_GROUP.ACTIONS,
            label: m["reader.palette.goToPage"]({ page }),
            keys: READER_SHORTCUTS[READER_ACTION.CONFIRM].label(),
            command: { kind: PALETTE_COMMAND.GO_TO_PAGE, page },
          },
        ];
  const hits = searchItems(context.study?.searchHits ?? []);
  if (context.study?.searchOnly) {
    return hits;
  }
  return [
    ...hits,
    ...chapterItems(context.chapters).filter(matches),
    ...termItems(context.terms ?? [], query),
    ...goToPage,
    ...actionItems(context).filter(matches),
  ];
}
