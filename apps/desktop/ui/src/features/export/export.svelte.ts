import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  chooseExportDestination,
  commands,
  errorCodeOf,
  events,
  type BackgroundProgressDto,
  type ErrorCode,
  type ExportSummaryDto,
  type SectionOverviewDto,
} from "../../shared/ipc";
import {
  BOOK_FORMAT_FOR,
  EXPORT_TARGET,
  MISSING_POLICY,
  MISSING_TRANSLATION_FOR,
  exportFileName,
  extensionFor,
  missingPages,
  type BookTarget,
  type ExportLayout,
  type ExportRangeDto,
  type ExportTarget,
  type MissingPolicy,
} from "./export-options";

export const EXPORT_PHASE = {
  CHOOSING: "choosing",
  EXPORTING: "exporting",
  QUEUED: "queued",
  DONE: "done",
  FAILED: "failed",
} as const;

export type ExportPhase = (typeof EXPORT_PHASE)[keyof typeof EXPORT_PHASE];

export interface ExportDocument {
  readonly id: number;
  readonly fileName: string;
  readonly targetLang: string;
  readonly title?: string;
}

export interface ExportChoices {
  readonly target: ExportTarget;
  readonly layout: ExportLayout;
  readonly range: ExportRangeDto;
  readonly includeNotes: boolean;
  readonly missing: MissingPolicy;
}

export interface ExportProgress {
  readonly translated: number;
  readonly total: number;
}

const NONE_MISSING = 0;
const BACKGROUND_COMPLETED: BackgroundProgressDto["status"] = "completed";

export class ExportState {
  phase = $state<ExportPhase>(EXPORT_PHASE.CHOOSING);
  summary = $state<ExportSummaryDto | undefined>(undefined);
  path = $state<string | undefined>(undefined);
  failure = $state<ErrorCode | undefined>(undefined);
  sections = $state<readonly SectionOverviewDto[]>([]);
  progress = $state<ExportProgress | undefined>(undefined);
  #unlisten: UnlistenFn | undefined;

  async load(documentId: number): Promise<void> {
    try {
      this.sections = (await commands.documentOverview(documentId)).sections;
    } catch {
      this.sections = [];
    }
  }

  missingPages(range: ExportRangeDto): number {
    return missingPages(this.sections, range);
  }

  async run(document: ExportDocument, choices: ExportChoices): Promise<void> {
    const extension = extensionFor(choices.target, document.fileName);
    if (extension === undefined) {
      return;
    }
    const destination = await chooseExportDestination(exportFileName(document.fileName, document.targetLang, extension), extension);
    if (destination === null) {
      return;
    }
    if (
      choices.target !== EXPORT_TARGET.SAME_FORMAT &&
      choices.missing === MISSING_POLICY.TRANSLATE_FIRST &&
      this.missingPages(choices.range) > NONE_MISSING
    ) {
      await this.#translateFirst(document, choices, destination);
      return;
    }
    await this.#write(document, choices, destination);
  }

  get waiting(): boolean {
    return this.phase === EXPORT_PHASE.QUEUED || this.phase === EXPORT_PHASE.EXPORTING;
  }

  async #write(document: ExportDocument, choices: ExportChoices, destination: string): Promise<void> {
    this.phase = EXPORT_PHASE.EXPORTING;
    this.failure = undefined;
    try {
      this.summary =
        choices.target === EXPORT_TARGET.SAME_FORMAT
          ? await commands.documentSaveTranslated(document.id, destination)
          : await this.#export(document, choices.target, choices, destination);
      this.path = destination;
      this.phase = EXPORT_PHASE.DONE;
    } catch (error) {
      this.#fail(error);
    }
  }

  reset(): void {
    this.phase = EXPORT_PHASE.CHOOSING;
    this.summary = undefined;
    this.path = undefined;
    this.failure = undefined;
  }

  #export(document: ExportDocument, target: BookTarget, choices: ExportChoices, destination: string): Promise<ExportSummaryDto> {
    return commands.documentExport(
      document.id,
      {
        format: BOOK_FORMAT_FOR[target],
        layout: choices.layout,
        range: choices.range,
        includeNotes: choices.includeNotes,
        missing: MISSING_TRANSLATION_FOR[choices.missing],
      },
      destination,
    );
  }

  async #translateFirst(document: ExportDocument, choices: ExportChoices, destination: string): Promise<void> {
    this.failure = undefined;
    let started: BackgroundProgressDto;
    try {
      started = await commands.backgroundStart(document.id);
    } catch (error) {
      this.#fail(error);
      return;
    }
    if (started.status === BACKGROUND_COMPLETED) {
      await this.#write(document, choices, destination);
      return;
    }
    this.progress = { translated: started.translated, total: started.total };
    this.phase = EXPORT_PHASE.QUEUED;
    this.#unlisten = await events.backgroundTranslationProgressed.listen(({ payload }) => {
      if (payload.documentId !== document.id) {
        return;
      }
      this.progress = { translated: payload.translated, total: payload.total };
      if (payload.status === BACKGROUND_COMPLETED) {
        this.#stopListening();
        void this.#write(document, choices, destination);
      }
    });
  }

  #stopListening(): void {
    this.#unlisten?.();
    this.#unlisten = undefined;
  }

  #fail(error: unknown): void {
    this.failure = errorCodeOf(error);
    this.phase = EXPORT_PHASE.FAILED;
  }
}

const statesByDocument = new Map<number, ExportState>();

export function exportStateFor(documentId: number): ExportState {
  const known = statesByDocument.get(documentId);
  if (known) {
    return known;
  }
  const created = new ExportState();
  statesByDocument.set(documentId, created);
  return created;
}
