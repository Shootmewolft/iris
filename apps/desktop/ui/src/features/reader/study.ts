import type { BackgroundView } from "../library/background";
import type { ParagraphNotes, SelectionAnchor } from "../notes/notes-model";
import { PALETTE_COMMAND, type PaletteCommand, type PaletteStudy } from "./command-palette";

export interface FocusRequest {
  readonly paragraphId: string;
  readonly openOriginal: boolean;
}

export interface ReaderStudy {
  readonly palette: PaletteStudy;
  readonly notes: ReadonlyMap<string, ParagraphNotes>;
  readonly background?: BackgroundView;
  readonly onNote: (paragraphId: string, selection: SelectionAnchor | undefined) => void;
  readonly onOpenNote: (noteId: number) => void;
  readonly onCommand: (command: PaletteCommand) => void;
}

const STUDY_COMMANDS: ReadonlySet<PaletteCommand["kind"]> = new Set([
  PALETTE_COMMAND.NOTES,
  PALETTE_COMMAND.TRANSLATE_ALL,
  PALETTE_COMMAND.PAUSE_BACKGROUND,
  PALETTE_COMMAND.SEARCH_HIT,
]);

export function isStudyCommand(command: PaletteCommand): boolean {
  return STUDY_COMMANDS.has(command.kind);
}
