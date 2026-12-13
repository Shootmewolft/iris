import { DOWNLOAD_ESTIMATE, estimateDownload } from "./download-eta";

const MINUTE_MS = 60_000;
const GB = 1_000_000_000;

describe("estimateDownload", () => {
  it("cannot estimate before any time has passed or any byte has arrived", () => {
    expect(estimateDownload({ at: 0, bytes: GB }, { at: 0, bytes: GB }, 5 * GB)).toEqual({ kind: DOWNLOAD_ESTIMATE.UNKNOWN });
    expect(estimateDownload({ at: 0, bytes: GB }, { at: MINUTE_MS, bytes: GB }, 5 * GB)).toEqual({
      kind: DOWNLOAD_ESTIMATE.UNKNOWN,
    });
  });

  it("projects the observed speed over the bytes still missing, in whole minutes", () => {
    const start = { at: 0, bytes: GB };
    const latest = { at: 2 * MINUTE_MS, bytes: 2 * GB };

    expect(estimateDownload(start, latest, 5 * GB)).toEqual({ kind: DOWNLOAD_ESTIMATE.MINUTES, minutes: 6 });
  });

  it("rounds a partial minute up", () => {
    const start = { at: 0, bytes: 0 };
    const latest = { at: MINUTE_MS, bytes: GB };

    expect(estimateDownload(start, latest, 3.5 * GB)).toEqual({ kind: DOWNLOAD_ESTIMATE.MINUTES, minutes: 3 });
  });

  it("says under a minute when less than one minute is left", () => {
    const start = { at: 0, bytes: 0 };
    const latest = { at: MINUTE_MS, bytes: 4 * GB };

    expect(estimateDownload(start, latest, 4.5 * GB)).toEqual({ kind: DOWNLOAD_ESTIMATE.UNDER_MINUTE });
  });
});
