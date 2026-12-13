import { m } from "../../shared/i18n";
import type { BackgroundView } from "../library/background";
import { BACKGROUND_STATUS } from "../library/background";
import { BackgroundTracker } from "../library/background.svelte";
import { NOTE_TARGET, toNoteEntry, type HighlightColor, type NoteEntry, type SelectionAnchor } from "../notes/notes-model";
import { NotesState } from "../notes/notes.svelte";
import { MATCH_SIDE, documentScope, hitHint, type SearchItem } from "../search";
import { SearchState } from "../search/search.svelte";
import { PALETTE_BACKGROUND, PALETTE_COMMAND, type PaletteBackground, type PaletteCommand, type PaletteSearchHit } from "./command-palette";
import type { FocusRequest, ReaderStudy } from "./study";

export const NOTE_DIALOG = {
  CREATE: "create",
  EDIT: "edit",
} as const;

export type NoteDialogState =
  | { readonly kind: typeof NOTE_DIALOG.CREATE; readonly paragraphId: string; readonly selection?: SelectionAnchor }
  | { readonly kind: typeof NOTE_DIALOG.EDIT; readonly entry: NoteEntry };

const BACKGROUND_PALETTE: Record<BackgroundView["status"], PaletteBackground> = {
  [BACKGROUND_STATUS.RUNNING]: PALETTE_BACKGROUND.RUNNING,
  [BACKGROUND_STATUS.PAUSED]: PALETTE_BACKGROUND.PAUSED,
  [BACKGROUND_STATUS.COMPLETED]: PALETTE_BACKGROUND.COMPLETED,
};

const PALETTE_HIT_SEPARATOR = "";

export function toPaletteHit(item: SearchItem): PaletteSearchHit {
  return {
    id: item.id,
    label: [item.snippet.before, item.snippet.matched, item.snippet.after].join(PALETTE_HIT_SEPARATOR),
    hint: hitHint(item),
    snippet: item.snippet,
    section: item.section,
    paragraphId: item.paragraphId,
  };
}

export interface StudyLocation {
  readonly documentId: number;
  readonly section: number;
}

export class ReaderStudyState {
  readonly notes = new NotesState();
  readonly search = new SearchState();
  readonly background = new BackgroundTracker();
  dialog = $state<NoteDialogState | undefined>(undefined);
  dialogError = $state<string | undefined>(undefined);
  panelOpen = $state(false);
  focusRequest = $state<FocusRequest | undefined>(undefined);
  #location: StudyLocation = { documentId: 0, section: 0 };
  #navigate: (section: number) => void;

  constructor(navigate: (section: number) => void) {
    this.#navigate = navigate;
  }

  async start(): Promise<void> {
    await this.background.listen();
  }

  stop(): void {
    this.background.stop();
    this.search.clear();
  }

  locate(location: StudyLocation): void {
    const documentChanged = location.documentId !== this.#location.documentId;
    this.#location = location;
    void this.notes.loadSection(location.documentId, location.section);
    if (documentChanged) {
      this.search.clear();
      void this.background.loadDocument(location.documentId);
    }
  }

  focus(paragraphId: string, openOriginal: boolean): void {
    this.focusRequest = { paragraphId, openOriginal };
  }

  view(): ReaderStudy {
    const background = this.background.progress.get(this.#location.documentId);
    return {
      palette: {
        canOpenNotes: true,
        background: background ? BACKGROUND_PALETTE[background.status] : PALETTE_BACKGROUND.IDLE,
        searchHits: this.search.items.map(toPaletteHit),
        searchNotice: this.search.notice,
        onQueryChange: (query) => this.search.schedule(documentScope(this.#location.documentId), query),
      },
      notes: this.notes.byParagraph,
      background,
      onNote: (paragraphId, selection) => this.openCreate(paragraphId, selection),
      onOpenNote: (noteId) => this.openEditById(noteId),
      onCommand: (command) => this.run(command),
    };
  }

  run(command: PaletteCommand): void {
    const documentId = this.#location.documentId;
    if (command.kind === PALETTE_COMMAND.NOTES) {
      void this.openPanel();
    } else if (command.kind === PALETTE_COMMAND.TRANSLATE_ALL) {
      void this.background.start(documentId);
    } else if (command.kind === PALETTE_COMMAND.PAUSE_BACKGROUND) {
      void this.background.pause(documentId);
    } else if (command.kind === PALETTE_COMMAND.SEARCH_HIT) {
      const item = this.search.items.find((hit) => hit.paragraphId === command.paragraphId);
      this.goTo(command.section, command.paragraphId, item?.side === MATCH_SIDE.ORIGINAL);
    }
  }

  goTo(section: number, paragraphId: string | undefined, openOriginal: boolean): void {
    if (paragraphId !== undefined) {
      this.focus(paragraphId, openOriginal);
    }
    if (section !== this.#location.section) {
      this.#navigate(section);
    }
  }

  async openPanel(): Promise<void> {
    await this.notes.loadDocument(this.#location.documentId);
    this.panelOpen = true;
  }

  openCreate(paragraphId: string, selection: SelectionAnchor | undefined): void {
    this.dialogError = undefined;
    this.dialog = { kind: NOTE_DIALOG.CREATE, paragraphId, selection };
  }

  openEdit(entry: NoteEntry): void {
    this.dialogError = undefined;
    this.panelOpen = false;
    this.dialog = { kind: NOTE_DIALOG.EDIT, entry };
  }

  openEditById(noteId: number): void {
    const note = this.notes.find(noteId);
    if (note) {
      this.openEdit(toNoteEntry(note));
    }
  }

  closeDialog(): void {
    this.dialog = undefined;
    this.dialogError = undefined;
  }

  async save(text: string, color: HighlightColor | undefined): Promise<void> {
    const dialog = this.dialog;
    const { documentId, section } = this.#location;
    if (dialog === undefined) {
      return;
    }
    const outcome =
      dialog.kind === NOTE_DIALOG.EDIT
        ? await this.notes.update(documentId, dialog.entry.id, text, color)
        : await this.notes.add(documentId, {
            section,
            blockId: Number(dialog.paragraphId),
            text,
            target:
              dialog.selection && color
                ? { kind: NOTE_TARGET.PASSAGE, ...dialog.selection, color }
                : { kind: NOTE_TARGET.PARAGRAPH },
          });
    this.#settle(outcome.failure);
  }

  async remove(): Promise<void> {
    const dialog = this.dialog;
    if (dialog?.kind !== NOTE_DIALOG.EDIT) {
      return;
    }
    const outcome = await this.notes.remove(this.#location.documentId, dialog.entry.id);
    this.#settle(outcome.failure);
  }

  dialogTitle(dialog: NoteDialogState): string {
    if (dialog.kind === NOTE_DIALOG.EDIT) {
      return m["notes.dialog.editTitle"]();
    }
    return dialog.selection ? m["notes.dialog.passageTitle"]() : m["notes.dialog.paragraphTitle"]();
  }

  #settle(failure: string | undefined): void {
    if (failure === undefined) {
      this.closeDialog();
    } else {
      this.dialogError = failure;
    }
  }
}
