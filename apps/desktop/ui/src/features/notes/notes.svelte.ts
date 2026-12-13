import { m } from "../../shared/i18n";
import { ERROR_CODE, commands, errorCodeOf, type NoteDraftDto, type NoteDto } from "../../shared/ipc";
import { notesByParagraph, toNoteEntry, type HighlightColor, type NoteEntry, type ParagraphNotes } from "./notes-model";

export interface NoteOutcome {
  readonly failure?: string;
}

function failureFor(error: unknown): string {
  const code = errorCodeOf(error);
  if (code === ERROR_CODE.EMPTY_NOTE) {
    return m["notes.error.empty"]();
  }
  if (code === ERROR_CODE.INVALID_SELECTION) {
    return m["notes.error.selection"]();
  }
  return m["notes.error.failed"]();
}

export class NotesState {
  sectionNotes = $state<readonly NoteDto[]>([]);
  entries = $state<readonly NoteEntry[]>([]);
  byParagraph: ReadonlyMap<string, ParagraphNotes> = $derived(notesByParagraph(this.sectionNotes));
  #location: { documentId: number; section: number } | undefined;

  async loadSection(documentId: number, section: number): Promise<void> {
    this.#location = { documentId, section };
    try {
      const notes = await commands.notesSection(documentId, section);
      if (this.#location?.documentId === documentId && this.#location.section === section) {
        this.sectionNotes = notes;
      }
    } catch {
      return;
    }
  }

  async loadDocument(documentId: number): Promise<void> {
    try {
      this.entries = (await commands.notesList(documentId)).map(toNoteEntry);
    } catch {
      this.entries = [];
    }
  }

  find(noteId: number): NoteDto | undefined {
    return this.sectionNotes.find((note) => note.id === noteId);
  }

  async add(documentId: number, draft: NoteDraftDto): Promise<NoteOutcome> {
    try {
      await commands.noteAdd(documentId, draft);
    } catch (error) {
      return { failure: failureFor(error) };
    }
    await this.#reload();
    return {};
  }

  async update(documentId: number, noteId: number, text: string, color: HighlightColor | undefined): Promise<NoteOutcome> {
    try {
      await commands.noteUpdate(documentId, noteId, text, color ?? null);
    } catch (error) {
      return { failure: failureFor(error) };
    }
    await this.#reload();
    return {};
  }

  async remove(documentId: number, noteId: number): Promise<NoteOutcome> {
    try {
      await commands.noteDelete(documentId, noteId);
    } catch (error) {
      return { failure: failureFor(error) };
    }
    await this.#reload();
    return {};
  }

  async refresh(): Promise<void> {
    await this.#reload();
  }

  async #reload(): Promise<void> {
    const location = this.#location;
    if (location) {
      await this.loadSection(location.documentId, location.section);
    }
  }
}
