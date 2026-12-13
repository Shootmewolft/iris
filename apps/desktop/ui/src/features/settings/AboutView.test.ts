import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import AboutView from "./AboutView.svelte";
import { UPDATE_PHASE } from "./updates.svelte";

function renderAbout(overrides: Record<string, unknown> = {}) {
  const props = {
    version: "0.1.0",
    phase: { kind: UPDATE_PHASE.IDLE },
    onCheck: vi.fn(),
    onInstall: vi.fn(),
    onStar: vi.fn(),
    onReport: vi.fn(),
    ...overrides,
  };
  render(AboutView, props);
  return props;
}

describe("AboutView", () => {
  it("shows the version on the stable channel and checks for updates", async () => {
    const user = userEvent.setup();
    const { onCheck } = renderAbout();

    expect(screen.getByText(m["settings.about.version"]({ version: "0.1.0" }))).toBeInTheDocument();
    expect(screen.getByText(m["settings.about.madeBy"]())).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: m["about.update.check"]() }));

    expect(onCheck).toHaveBeenCalledOnce();
  });

  it("offers to install an available update", async () => {
    const user = userEvent.setup();
    const { onInstall } = renderAbout({ phase: { kind: UPDATE_PHASE.AVAILABLE, version: "0.2.0" } });

    expect(screen.getByRole("status")).toHaveTextContent(m["about.update.available"]({ version: "0.2.0" }));
    await user.click(screen.getByRole("button", { name: m["about.update.install"]() }));

    expect(onInstall).toHaveBeenCalledOnce();
  });

  it("opens the project page and the issue tracker", async () => {
    const user = userEvent.setup();
    const { onStar, onReport } = renderAbout();

    await user.click(screen.getByRole("button", { name: m["settings.about.star"]() }));
    await user.click(screen.getByRole("button", { name: m["settings.about.report"]() }));

    expect(onStar).toHaveBeenCalledOnce();
    expect(onReport).toHaveBeenCalledOnce();
  });
});
