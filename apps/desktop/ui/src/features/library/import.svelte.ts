import type { UnlistenFn } from "@tauri-apps/api/event";
import { commands, events } from "../../shared/ipc";
import { IMPORT_STAGE_KIND, INITIAL_IMPORT, applyImportStage, finishImport, type ImportProgress } from "./import-progress";

const PREVIEW_WIDTH_PX = 760;
const FIRST_SECTION = 0;

export class ImportTracker {
  progress = $state<ImportProgress>(INITIAL_IMPORT);
  previewUrl = $state<string | undefined>(undefined);
  #unlisten: UnlistenFn | undefined;
  #revealed = false;
  #onOpened: (documentId: number) => void;

  constructor(onOpened: (documentId: number) => void) {
    this.#onOpened = onOpened;
  }

  async listen(): Promise<void> {
    this.#unlisten = await events.documentImportProgressed.listen(({ payload }) => {
      this.progress = applyImportStage(this.progress, payload.documentId, payload.stage);
      if (payload.stage.kind === IMPORT_STAGE_KIND.OPENED) {
        this.#onOpened(payload.documentId);
        if (this.#revealed) {
          void this.#loadPreview(payload.documentId);
        }
      }
    });
  }

  reset(): void {
    this.progress = INITIAL_IMPORT;
    this.previewUrl = undefined;
    this.#revealed = false;
  }

  reveal(): void {
    this.#revealed = true;
    if (this.progress.documentId !== null) {
      void this.#loadPreview(this.progress.documentId);
    }
  }

  finish(): void {
    this.progress = finishImport(this.progress);
  }

  stop(): void {
    this.#unlisten?.();
    this.#unlisten = undefined;
  }

  async #loadPreview(documentId: number): Promise<void> {
    try {
      const page = await commands.sectionRender(documentId, FIRST_SECTION, PREVIEW_WIDTH_PX);
      if (this.progress.documentId === documentId) {
        this.previewUrl = page.dataUrl;
      }
    } catch {
      return;
    }
  }
}
