import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { BACKGROUND_STATUS } from "./background";
import BackgroundProgress from "./BackgroundProgress.svelte";

function renderProgress(progress?: { status: (typeof BACKGROUND_STATUS)[keyof typeof BACKGROUND_STATUS]; translated: number; total: number }) {
  const onStart = vi.fn();
  const onPause = vi.fn();
  render(BackgroundProgress, { progress, onStart, onPause });
  return { onStart, onPause };
}

describe("BackgroundProgress", () => {
  it("offers translating the whole document when it was never requested", async () => {
    const { onStart } = renderProgress();

    await userEvent.click(screen.getByRole("button", { name: m["background.action.start"]() }));

    expect(onStart).toHaveBeenCalled();
    expect(screen.queryByRole("progressbar")).not.toBeInTheDocument();
  });

  it("shows translated of total as a wick and lets the user pause", async () => {
    const { onPause } = renderProgress({ status: BACKGROUND_STATUS.RUNNING, translated: 4, total: 10 });

    const bar = screen.getByRole("progressbar", { name: m["background.progressLabel"]() });
    expect(bar).toHaveAttribute("aria-valuenow", "4");
    expect(bar).toHaveAttribute("aria-valuemax", "10");
    expect(screen.getByText(m["background.status.running"]())).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: m["background.action.pause"]() }));
    expect(onPause).toHaveBeenCalled();
  });

  it("resumes a paused translation", async () => {
    const { onStart } = renderProgress({ status: BACKGROUND_STATUS.PAUSED, translated: 4, total: 10 });

    await userEvent.click(screen.getByRole("button", { name: m["background.action.resume"]() }));

    expect(onStart).toHaveBeenCalled();
  });
});
