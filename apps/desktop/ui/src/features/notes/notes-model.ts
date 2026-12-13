import { m } from "../../shared/i18n";
import type { HighlightColorDto, NoteDto, TextSideDto } from "../../shared/ipc";

export const HIGHLIGHT_COLOR = {
  VIOLET: "violet",
  AMBER: "amber",
  GRAY: "gray",
} as const satisfies Record<string, HighlightColorDto>;

export type HighlightColor = (typeof HIGHLIGHT_COLOR)[keyof typeof HIGHLIGHT_COLOR];

export const HIGHLIGHT_COLOR_ORDER = [HIGHLIGHT_COLOR.VIOLET, HIGHLIGHT_COLOR.AMBER, HIGHLIGHT_COLOR.GRAY] as const satisfies readonly HighlightColor[];

export const DEFAULT_HIGHLIGHT_COLOR: HighlightColor = HIGHLIGHT_COLOR.AMBER;

export const HIGHLIGHT_CLASS = {
  [HIGHLIGHT_COLOR.VIOLET]: "bg-soft decoration-accent",
  [HIGHLIGHT_COLOR.AMBER]: "bg-warn-surface decoration-ember",
  [HIGHLIGHT_COLOR.GRAY]: "bg-chip decoration-muted",
} as const satisfies Record<HighlightColor, string>;

export const HIGHLIGHT_SWATCH_CLASS = {
  [HIGHLIGHT_COLOR.VIOLET]: "bg-soft border-accent",
  [HIGHLIGHT_COLOR.AMBER]: "bg-warn-surface border-ember",
  [HIGHLIGHT_COLOR.GRAY]: "bg-chip border-muted",
} as const satisfies Record<HighlightColor, string>;

export const MARK_STYLE_CLASS = {
  PLAIN: "rounded-mark text-inherit underline decoration-2 underline-offset-4",
  NOTED: "rounded-mark text-inherit underline decoration-dashed decoration-2 underline-offset-4",
} as const;

export const HIGHLIGHT_LABEL: Record<HighlightColor, () => string> = {
  [HIGHLIGHT_COLOR.VIOLET]: () => m["notes.color.violet"](),
  [HIGHLIGHT_COLOR.AMBER]: () => m["notes.color.amber"](),
  [HIGHLIGHT_COLOR.GRAY]: () => m["notes.color.gray"](),
};

export const TEXT_SIDE = {
  TRANSLATION: "translation",
  ORIGINAL: "original",
} as const satisfies Record<string, TextSideDto>;

export type TextSide = (typeof TEXT_SIDE)[keyof typeof TEXT_SIDE];

export const TEXT_SIDE_ATTRIBUTE = "data-text-side";
export const PARAGRAPH_ID_ATTRIBUTE = "data-paragraph-id";

export const NOTE_TARGET = {
  PARAGRAPH: "paragraph",
  PASSAGE: "passage",
} as const;

export const PLACEMENT = {
  PARAGRAPH: "paragraph",
  ANCHORED: "anchored",
  ORPHANED: "orphaned",
} as const;

export interface TextMark {
  readonly id: number;
  readonly start: number;
  readonly end: number;
  readonly color: HighlightColor;
  readonly note?: string;
}

export interface TextSegment {
  readonly text: string;
  readonly mark?: TextMark;
}

export interface ParagraphNote {
  readonly id: number;
  readonly text: string;
}

export interface ParagraphNotes {
  readonly translation: readonly TextMark[];
  readonly original: readonly TextMark[];
  readonly notes: readonly ParagraphNote[];
}

export interface SelectionAnchor {
  readonly side: TextSide;
  readonly start: number;
  readonly end: number;
  readonly quote: string;
}

export interface NoteEntry {
  readonly id: number;
  readonly section: number;
  readonly page: number;
  readonly paragraphId?: string;
  readonly quote?: string;
  readonly excerpt?: string;
  readonly side?: TextSide;
  readonly color?: HighlightColor;
  readonly text: string;
  readonly orphaned: boolean;
}

const PAGE_OFFSET = 1;
const START = 0;

export function segmentsFor(text: string, marks: readonly TextMark[]): TextSegment[] {
  const characters = Array.from(text);
  const ordered = [...marks].sort((left, right) => left.start - right.start);
  const segments: TextSegment[] = [];
  let cursor = START;
  for (const mark of ordered) {
    const start = Math.max(mark.start, cursor);
    const end = Math.min(mark.end, characters.length);
    if (end <= start) {
      continue;
    }
    if (start > cursor) {
      segments.push({ text: characters.slice(cursor, start).join("") });
    }
    segments.push({ text: characters.slice(start, end).join(""), mark });
    cursor = end;
  }
  if (cursor < characters.length || segments.length === START) {
    segments.push({ text: characters.slice(cursor).join("") });
  }
  return segments;
}

function emptyNotes(): { translation: TextMark[]; original: TextMark[]; notes: ParagraphNote[] } {
  return { translation: [], original: [], notes: [] };
}

export function notesByParagraph(notes: readonly NoteDto[]): ReadonlyMap<string, ParagraphNotes> {
  const grouped = new Map<string, ReturnType<typeof emptyNotes>>();
  for (const note of notes) {
    if (note.blockId === null) {
      continue;
    }
    const key = String(note.blockId);
    const entry = grouped.get(key) ?? emptyNotes();
    grouped.set(key, entry);
    const placement = note.placement;
    if (note.target.kind === NOTE_TARGET.PARAGRAPH) {
      entry.notes.push({ id: note.id, text: note.text });
    } else if (placement.kind === PLACEMENT.ANCHORED) {
      const mark: TextMark = {
        id: note.id,
        start: placement.start,
        end: placement.end,
        color: note.target.color,
        note: note.text === "" ? undefined : note.text,
      };
      (placement.side === TEXT_SIDE.TRANSLATION ? entry.translation : entry.original).push(mark);
    }
  }
  return grouped;
}

export function toNoteEntry(note: NoteDto): NoteEntry {
  const passage = note.target.kind === NOTE_TARGET.PASSAGE ? note.target : undefined;
  return {
    id: note.id,
    section: note.section,
    page: note.section + PAGE_OFFSET,
    paragraphId: note.blockId === null ? undefined : String(note.blockId),
    quote: passage?.quote,
    excerpt: note.excerpt ?? undefined,
    side: passage?.side,
    color: passage?.color,
    text: note.text,
    orphaned: note.placement.kind === PLACEMENT.ORPHANED,
  };
}

function codePointLength(text: string): number {
  return Array.from(text).length;
}

export function selectionWithin(root: HTMLElement, selection: Selection | null): SelectionAnchor | undefined {
  if (selection === null || selection.rangeCount === START || selection.isCollapsed) {
    return undefined;
  }
  const range = selection.getRangeAt(START);
  const start = range.startContainer instanceof Element ? range.startContainer : range.startContainer.parentElement;
  const sideElement = start?.closest<HTMLElement>(`[${TEXT_SIDE_ATTRIBUTE}]`);
  if (!sideElement || !root.contains(sideElement) || !sideElement.contains(range.endContainer)) {
    return undefined;
  }
  const side = sideElement.getAttribute(TEXT_SIDE_ATTRIBUTE);
  if (side !== TEXT_SIDE.TRANSLATION && side !== TEXT_SIDE.ORIGINAL) {
    return undefined;
  }
  const quote = range.toString();
  if (quote.trim() === "") {
    return undefined;
  }
  const before = document.createRange();
  before.selectNodeContents(sideElement);
  before.setEnd(range.startContainer, range.startOffset);
  const offset = codePointLength(before.toString());
  return { side, start: offset, end: offset + codePointLength(quote), quote };
}
