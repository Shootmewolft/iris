import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import WelcomeStep from "./WelcomeStep.svelte";
import { PROJECT } from "./types";

function renderStep() {
  const handlers = { onUiLanguageChange: vi.fn(), onTargetChange: vi.fn(), onStart: vi.fn(), onSkip: vi.fn(), onStar: vi.fn() };
  render(WelcomeStep, {
    step: 1,
    uiLanguage: "system",
    uiLanguageOptions: [
      { value: "system", label: m["onboarding.welcome.systemLanguage"]({ language: "Español" }) },
      { value: "en", label: "English" },
    ],
    targetLang: "es",
    targetOptions: [
      { value: "es", label: "Español" },
      { value: "en", label: "Inglés" },
    ],
    ...handlers,
  });
  return handlers;
}

describe("WelcomeStep", () => {
  it("shows the setup header with the step count and the welcome title", () => {
    renderStep();

    expect(screen.getByText(m["onboarding.setup"]())).toBeInTheDocument();
    expect(screen.getByText(m["onboarding.step"]({ current: 1, total: 4 }))).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 1, name: m["onboarding.welcome.title"]() })).toBeInTheDocument();
  });

  it("offers the system language and the translation target side by side", () => {
    renderStep();

    expect(screen.getByRole("combobox", { name: m["onboarding.welcome.uiLanguage"]() })).toHaveDisplayValue(
      m["onboarding.welcome.systemLanguage"]({ language: "Español" }),
    );
    expect(screen.getByRole("combobox", { name: m["onboarding.welcome.target"]() })).toHaveDisplayValue("Español");
  });

  it("starts the setup and still lets the reader skip it", async () => {
    const user = userEvent.setup();
    const { onStart, onSkip } = renderStep();

    await user.click(screen.getByRole("button", { name: m["onboarding.welcome.start"]() }));
    await user.click(screen.getByRole("button", { name: m["onboarding.skip"]() }));

    expect(onStart).toHaveBeenCalledOnce();
    expect(onSkip).toHaveBeenCalledOnce();
  });

  it("credits the author and asks to open the repository outside the app", async () => {
    const { onStar } = renderStep();

    expect(screen.getByText(PROJECT.AUTHOR)).toBeInTheDocument();
    expect(screen.queryByRole("link", { name: m["onboarding.welcome.star"]() })).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: m["onboarding.welcome.star"]() }));

    expect(onStar).toHaveBeenCalledOnce();
  });
});
