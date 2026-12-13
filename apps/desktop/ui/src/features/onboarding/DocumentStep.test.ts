import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { formatBytes } from "../../shared/i18n/format";
import DocumentStep from "./DocumentStep.svelte";
import { DOWNLOAD_ESTIMATE } from "./download-eta";
import type { FirstStepDownload } from "./types";

const GB = 1_000_000_000;
const DOWNLOAD: FirstStepDownload = {
  tierTitle: "Alto",
  downloadedBytes: 2.1 * GB,
  totalBytes: 5 * GB,
  estimate: { kind: DOWNLOAD_ESTIMATE.MINUTES, minutes: 6 },
};

function renderStep(download: FirstStepDownload | null = DOWNLOAD) {
  const handlers = { onChooseFile: vi.fn(), onTrySample: vi.fn(), onLibrary: vi.fn() };
  render(DocumentStep, {
    step: 4,
    download,
    downloadFailed: false,
    basicMeanwhile: true,
    openFailed: false,
    opening: false,
    ...handlers,
  });
  return handlers;
}

describe("DocumentStep", () => {
  it("opens a file, the bundled sample or the library", async () => {
    const user = userEvent.setup();
    const { onChooseFile, onTrySample, onLibrary } = renderStep();

    await user.click(screen.getByRole("button", { name: m["onboarding.document.choose"]() }));
    await user.click(screen.getByRole("button", { name: m["onboarding.document.sample"]() }));
    await user.click(screen.getByRole("button", { name: m["onboarding.document.library"]() }));

    expect(onChooseFile).toHaveBeenCalledOnce();
    expect(onTrySample).toHaveBeenCalledOnce();
    expect(onLibrary).toHaveBeenCalledOnce();
  });

  it("shows the download with its amounts and time left", () => {
    renderStep();

    expect(
      screen.getByText(
        m["onboarding.document.remaining.minutes"]({ downloaded: formatBytes(2.1 * GB), total: formatBytes(5 * GB), minutes: 6 }),
      ),
    ).toBeInTheDocument();
    expect(screen.getByRole("progressbar", { name: m["onboarding.document.downloading"]({ tier: "Alto" }) })).toHaveAttribute(
      "aria-valuenow",
      "42",
    );
    expect(screen.getByText(m["onboarding.document.meanwhile"]())).toBeInTheDocument();
  });

  it("hides the download when nothing is downloading", () => {
    renderStep(null);

    expect(screen.queryByRole("progressbar")).not.toBeInTheDocument();
  });
});
