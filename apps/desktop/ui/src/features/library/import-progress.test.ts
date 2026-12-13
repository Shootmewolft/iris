import { m } from "../../shared/i18n";
import {
  IMPORT_STEP,
  IMPORT_STEP_STATE,
  INITIAL_IMPORT,
  applyImportStage,
  finishImport,
  importSteps,
  type ImportStep,
  type ImportStepView,
} from "./import-progress";

const OPENED = { kind: "opened", sections: 320 } as const;

function reading(section: number) {
  return { kind: "reading", section, sample: 3 } as const;
}

function scanned(count: number) {
  return { kind: "scanned", scanned: count, sample: 3 } as const;
}

function stepOf(steps: readonly ImportStepView[], id: ImportStep): ImportStepView | undefined {
  return steps.find((step) => step.id === id);
}

describe("import progress", () => {
  it("starts with opening the file in progress and nothing else", () => {
    const steps = importSteps(INITIAL_IMPORT, true);

    expect(steps.map((step) => step.state)).toEqual([
      IMPORT_STEP_STATE.ACTIVE,
      IMPORT_STEP_STATE.PENDING,
      IMPORT_STEP_STATE.PENDING,
      IMPORT_STEP_STATE.PENDING,
    ]);
    expect(steps.map((step) => step.id)).toEqual([IMPORT_STEP.OPEN, IMPORT_STEP.DETECT, IMPORT_STEP.RECOGNIZE, IMPORT_STEP.TRANSLATE]);
  });

  it("does not look for scanned pages in a book made of chapters", () => {
    expect(importSteps(INITIAL_IMPORT, false).map((step) => step.id)).toEqual([IMPORT_STEP.OPEN, IMPORT_STEP.RECOGNIZE, IMPORT_STEP.TRANSLATE]);
  });

  it("marks the file open with its page count and starts recognizing", () => {
    const progress = applyImportStage(INITIAL_IMPORT, 9, OPENED);
    const steps = importSteps(progress, true);

    expect(progress.documentId).toBe(9);
    expect(stepOf(steps, IMPORT_STEP.OPEN)).toMatchObject({ state: IMPORT_STEP_STATE.DONE, detail: m["library.import.openedPages"]({ count: 320 }) });
    expect(stepOf(steps, IMPORT_STEP.DETECT)?.state).toBe(IMPORT_STEP_STATE.ACTIVE);
    expect(stepOf(steps, IMPORT_STEP.RECOGNIZE)?.state).toBe(IMPORT_STEP_STATE.ACTIVE);
  });

  it("reports the page being read out of the whole book and how much of the sample is done", () => {
    const progress = applyImportStage(applyImportStage(INITIAL_IMPORT, 9, OPENED), 9, reading(1));

    expect(stepOf(importSteps(progress, true), IMPORT_STEP.RECOGNIZE)).toMatchObject({
      state: IMPORT_STEP_STATE.ACTIVE,
      detail: m["library.import.readingPage"]({ page: 2, total: 320 }),
      fraction: 1 / 3,
    });
    expect(stepOf(importSteps(progress, false), IMPORT_STEP.RECOGNIZE)?.detail).toBe(m["library.import.readingChapter"]({ page: 2, total: 320 }));
  });

  it("says whether all, some or none of the sampled pages are scanned", () => {
    const opened = applyImportStage(INITIAL_IMPORT, 9, OPENED);
    const detail = (count: number) => stepOf(importSteps(applyImportStage(opened, 9, scanned(count)), true), IMPORT_STEP.DETECT);

    expect(detail(3)).toMatchObject({ state: IMPORT_STEP_STATE.DONE, detail: m["library.import.scannedAll"]() });
    expect(detail(1)).toMatchObject({ state: IMPORT_STEP_STATE.DONE, detail: m["library.import.scannedSome"]({ scanned: 1, sample: 3 }) });
    expect(detail(0)).toMatchObject({ state: IMPORT_STEP_STATE.DONE, detail: m["library.import.scannedNone"]() });
  });

  it("finishes recognizing when the document is ready while translation stays pending", () => {
    const progress = finishImport(applyImportStage(INITIAL_IMPORT, 9, OPENED));
    const steps = importSteps(progress, true);
    const recognize = stepOf(steps, IMPORT_STEP.RECOGNIZE);

    expect(progress.ready).toBe(true);
    expect(stepOf(steps, IMPORT_STEP.DETECT)?.state).toBe(IMPORT_STEP_STATE.DONE);
    expect(recognize).toMatchObject({ state: IMPORT_STEP_STATE.DONE, detail: m["library.import.recognized"]() });
    expect(recognize?.fraction).toBeUndefined();
    expect(stepOf(steps, IMPORT_STEP.TRANSLATE)).toMatchObject({ state: IMPORT_STEP_STATE.PENDING, detail: m["library.import.translateHint"]() });
  });
});
