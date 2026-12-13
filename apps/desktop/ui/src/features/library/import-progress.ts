import { m } from "../../shared/i18n";
import type { ImportStageDto } from "../../shared/ipc/bindings";

export const IMPORT_STEP = {
  OPEN: "open",
  DETECT: "detect",
  RECOGNIZE: "recognize",
  TRANSLATE: "translate",
} as const;

export type ImportStep = (typeof IMPORT_STEP)[keyof typeof IMPORT_STEP];

export const IMPORT_STEP_STATE = {
  DONE: "done",
  ACTIVE: "active",
  PENDING: "pending",
} as const;

export type ImportStepState = (typeof IMPORT_STEP_STATE)[keyof typeof IMPORT_STEP_STATE];

export const IMPORT_STAGE_KIND = {
  OPENED: "opened",
  READING: "reading",
  SCANNED: "scanned",
} as const satisfies Record<string, ImportStageDto["kind"]>;

export interface ImportProgress {
  readonly documentId: number | null;
  readonly sections: number | null;
  readonly reading: { readonly section: number; readonly sample: number } | null;
  readonly scanned: { readonly count: number; readonly sample: number } | null;
  readonly ready: boolean;
}

export interface ImportStepView {
  readonly id: ImportStep;
  readonly title: string;
  readonly detail?: string;
  readonly state: ImportStepState;
  readonly fraction?: number;
}

export const INITIAL_IMPORT: ImportProgress = { documentId: null, sections: null, reading: null, scanned: null, ready: false };

const PAGE_OFFSET = 1;

export function applyImportStage(progress: ImportProgress, documentId: number, stage: ImportStageDto): ImportProgress {
  if (stage.kind === IMPORT_STAGE_KIND.OPENED) {
    return { ...progress, documentId, sections: stage.sections };
  }
  if (stage.kind === IMPORT_STAGE_KIND.SCANNED) {
    return { ...progress, documentId, scanned: { count: stage.scanned, sample: stage.sample } };
  }
  return { ...progress, documentId, reading: { section: stage.section, sample: stage.sample } };
}

export function finishImport(progress: ImportProgress): ImportProgress {
  return { ...progress, ready: true };
}

function openStep(progress: ImportProgress, hasPages: boolean): ImportStepView {
  const title = m["library.import.open"]();
  if (progress.sections === null) {
    return { id: IMPORT_STEP.OPEN, title, state: IMPORT_STEP_STATE.ACTIVE };
  }
  const count = progress.sections;
  const detail = hasPages ? m["library.import.openedPages"]({ count }) : m["library.import.openedChapters"]({ count });
  return { id: IMPORT_STEP.OPEN, title, detail, state: IMPORT_STEP_STATE.DONE };
}

const NO_SCANNED_PAGES = 0;

function scannedDetail(scanned: { readonly count: number; readonly sample: number }): string {
  if (scanned.count === NO_SCANNED_PAGES) {
    return m["library.import.scannedNone"]();
  }
  if (scanned.count >= scanned.sample) {
    return m["library.import.scannedAll"]();
  }
  return m["library.import.scannedSome"]({ scanned: scanned.count, sample: scanned.sample });
}

function detectStep(progress: ImportProgress): ImportStepView {
  const title = m["library.import.detect"]();
  if (progress.scanned !== null) {
    return { id: IMPORT_STEP.DETECT, title, detail: scannedDetail(progress.scanned), state: IMPORT_STEP_STATE.DONE };
  }
  if (progress.ready) {
    return { id: IMPORT_STEP.DETECT, title, state: IMPORT_STEP_STATE.DONE };
  }
  if (progress.sections === null) {
    return { id: IMPORT_STEP.DETECT, title, state: IMPORT_STEP_STATE.PENDING };
  }
  return { id: IMPORT_STEP.DETECT, title, state: IMPORT_STEP_STATE.ACTIVE };
}

function recognizeStep(progress: ImportProgress, hasPages: boolean): ImportStepView {
  const title = m["library.import.recognize"]();
  if (progress.ready) {
    return { id: IMPORT_STEP.RECOGNIZE, title, detail: m["library.import.recognized"](), state: IMPORT_STEP_STATE.DONE };
  }
  if (progress.sections === null) {
    return { id: IMPORT_STEP.RECOGNIZE, title, state: IMPORT_STEP_STATE.PENDING };
  }
  if (progress.reading === null) {
    return { id: IMPORT_STEP.RECOGNIZE, title, state: IMPORT_STEP_STATE.ACTIVE };
  }
  const values = { page: progress.reading.section + PAGE_OFFSET, total: progress.sections };
  return {
    id: IMPORT_STEP.RECOGNIZE,
    title,
    detail: hasPages ? m["library.import.readingPage"](values) : m["library.import.readingChapter"](values),
    state: IMPORT_STEP_STATE.ACTIVE,
    fraction: progress.reading.section / progress.reading.sample,
  };
}

function translateStep(): ImportStepView {
  return {
    id: IMPORT_STEP.TRANSLATE,
    title: m["library.import.translate"](),
    detail: m["library.import.translateHint"](),
    state: IMPORT_STEP_STATE.PENDING,
  };
}

export function importSteps(progress: ImportProgress, hasPages: boolean): readonly ImportStepView[] {
  const open = openStep(progress, hasPages);
  const later = [recognizeStep(progress, hasPages), translateStep()];
  return hasPages ? [open, detectStep(progress), ...later] : [open, ...later];
}
