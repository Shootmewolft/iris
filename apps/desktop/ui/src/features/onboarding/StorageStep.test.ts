import { fireEvent, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { formatBytes } from "../../shared/i18n/format";
import { TEXT_SIZE, THEME } from "../../shared/theme";
import StorageStep from "./StorageStep.svelte";
import { STORAGE_KIND, type StorageKind } from "./types";

const GB = 1_000_000_000;
const STORAGE = {
  databasePath: "/home/reader/.local/share/iris/library.db",
  modelsDir: "/home/reader/.local/share/iris/models",
  homeDir: "/home/reader",
  freeBytes: 210 * GB,
};

function renderStep(overrides: { onChangeStorage?: (kind: StorageKind) => void; neededBytes?: number; enoughSpace?: boolean } = {}) {
  const handlers = { onThemeChange: vi.fn(), onTextSizeChange: vi.fn(), onBack: vi.fn(), onContinue: vi.fn() };
  render(StorageStep, {
    step: 3,
    storage: STORAGE,
    neededBytes: 5 * GB,
    tierTitle: "Alto",
    enoughSpace: true,
    theme: THEME.LIGHT,
    textSize: TEXT_SIZE.MEDIUM,
    ...handlers,
    ...overrides,
  });
  return handlers;
}

describe("StorageStep", () => {
  it("shows where the library and the models live, shortened to the home folder", () => {
    renderStep();

    expect(screen.getByLabelText(m["onboarding.storage.database"]())).toHaveValue("~/.local/share/iris/library.db");
    expect(screen.getByLabelText(m["onboarding.storage.models"]())).toHaveValue("~/.local/share/iris/models");
    expect(
      screen.getByText(m["onboarding.storage.space"]({ needed: formatBytes(5 * GB), tier: "Alto", free: formatBytes(210 * GB) })),
    ).toBeInTheDocument();
  });

  it("warns when the planned download does not fit", () => {
    renderStep({ neededBytes: 300 * GB, enoughSpace: false });

    expect(screen.getByRole("alert")).toHaveTextContent(
      m["onboarding.storage.lowSpace.body"]({ needed: formatBytes(300 * GB), free: formatBytes(210 * GB) }),
    );
  });

  it("asks the parent to change each location", async () => {
    const user = userEvent.setup();
    const onChangeStorage = vi.fn();
    renderStep({ onChangeStorage });

    await user.click(screen.getByRole("button", { name: m["onboarding.storage.changeDatabase"]() }));
    await user.click(screen.getByRole("button", { name: m["onboarding.storage.changeModels"]() }));

    expect(onChangeStorage.mock.calls).toEqual([[STORAGE_KIND.DATABASE], [STORAGE_KIND.MODELS]]);
  });

  it("disables changing locations until the parent provides a way", () => {
    renderStep();

    expect(screen.getByRole("button", { name: m["onboarding.storage.changeDatabase"]() })).toBeDisabled();
  });

  it("picks a theme and a text size for the live preview", async () => {
    const user = userEvent.setup();
    const { onThemeChange, onTextSizeChange } = renderStep();

    await user.click(screen.getByRole("radio", { name: m["app.theme.sepia"]() }));
    await fireEvent.input(screen.getByRole("slider", { name: m["onboarding.reading.textSize"]() }), { target: { value: "2" } });

    expect(onThemeChange).toHaveBeenCalledExactlyOnceWith(THEME.SEPIA);
    expect(onTextSizeChange).toHaveBeenCalledExactlyOnceWith(TEXT_SIZE.LARGE);
    expect(screen.getByText(m["onboarding.reading.sample"]())).toBeInTheDocument();
  });

  it("goes back or continues", async () => {
    const user = userEvent.setup();
    const { onBack, onContinue } = renderStep();

    await user.click(screen.getByRole("button", { name: m["onboarding.back"]() }));
    await user.click(screen.getByRole("button", { name: m["onboarding.continue"]() }));

    expect(onBack).toHaveBeenCalledOnce();
    expect(onContinue).toHaveBeenCalledOnce();
  });
});
