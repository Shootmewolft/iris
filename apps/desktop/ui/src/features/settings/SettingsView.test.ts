import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import type { AdvancedSettingsDto, SettingsInfoDto } from "../../shared/ipc";
import { TEXT_SIZE, THEME_PREFERENCE } from "../../shared/theme";
import SettingsPage from "./SettingsPage.svelte";
import { CONFIG_LINE_KIND } from "./config-file";
import { SETTING_ROW } from "./settings-rows";
import { UI_LANGUAGE_SYSTEM, type ReaderSettings } from "./types";

const SETTINGS: ReaderSettings = {
  uiLanguage: UI_LANGUAGE_SYSTEM,
  targetLang: "es",
  theme: THEME_PREFERENCE.SYSTEM,
  textSize: TEXT_SIZE.MEDIUM,
};

const VALUES: AdvancedSettingsDto = {
  sourceLang: null,
  acceleration: "auto",
  gpuLayers: null,
  contextSize: null,
  threads: null,
  temperature: null,
  unloadAfterMin: null,
  lookAhead: 5,
  contextParagraphs: 1,
  skip: ["code", "formula", "bibliography"],
  instructions: null,
  readerRequest: null,
  ocrDpi: 300,
  ocrEngine: "ocrs",
  ocrFlagBelow: "below70",
  imageCache: "fiveGb",
  developerMode: false,
  allowLan: false,
};

const INFO: SettingsInfoDto = {
  limits: {
    maxGpuLayers: 999,
    minContextSize: 512,
    maxContextSize: 131072,
    minThreads: 1,
    maxThreads: 256,
    minTemperature: 0,
    maxTemperature: 2,
    minUnloadAfterMin: 1,
    maxUnloadAfterMin: 1440,
    maxLookAhead: 20,
    maxContextParagraphs: 5,
    ocrDpiChoices: [200, 300, 400],
  },
  prompt: { profile: "generic", defaultInstructions: "Translate.\nGlossary: {glossary}\nContext: {context}\n", fixedTemplate: "Fixed {source_text}" },
  pendingDatabase: null,
  pendingModelsDir: null,
  gpuBackend: "vulkan",
  cudaAvailable: false,
  tesseractAvailable: true,
};

function renderPage(overrides: Record<string, unknown> = {}) {
  const props = {
    settings: SETTINGS,
    targetLanguages: ["es", "en", "fr"],
    query: "",
    values: VALUES,
    info: INFO,
    storage: { databasePath: "/data/library.db", modelsDir: "/data/models" },
    configPath: "/config/iris/config.toml",
    configLines: [
      { text: "[ocr]", kind: CONFIG_LINE_KIND.SECTION, changed: false },
      { text: "dpi = 400", kind: CONFIG_LINE_KIND.ENTRY, changed: true },
    ],
    origins: [{ value: "catalog|hy", label: "HY-MT2 7B" }],
    origin: "catalog|hy",
    builtIn: true,
    failedRow: null,
    onReader: vi.fn(),
    onAdvanced: vi.fn(),
    onOrigin: vi.fn(),
    onMoveDatabase: vi.fn(),
    onChangeModelsDir: vi.fn(),
    onRestart: vi.fn(),
    onOpenConfig: vi.fn(),
    ...overrides,
  };
  render(SettingsPage, props);
  return props;
}

describe("SettingsPage", () => {
  it("changes the theme, the text size and both languages", async () => {
    const user = userEvent.setup();
    const { onReader } = renderPage();

    await user.click(screen.getByRole("radio", { name: m["app.theme.sepia"]() }));
    await user.selectOptions(screen.getByRole("combobox", { name: m["settings.textSize.label"]() }), TEXT_SIZE.LARGE);
    await user.selectOptions(screen.getByRole("combobox", { name: m["settings.uiLanguage.title"]() }), "en");
    await user.selectOptions(screen.getByRole("combobox", { name: m["settings.target.title"]() }), "fr");

    expect(onReader).toHaveBeenNthCalledWith(1, { ...SETTINGS, theme: THEME_PREFERENCE.SEPIA });
    expect(onReader).toHaveBeenNthCalledWith(2, { ...SETTINGS, textSize: TEXT_SIZE.LARGE });
    expect(onReader).toHaveBeenNthCalledWith(3, { ...SETTINGS, uiLanguage: "en" });
    expect(onReader).toHaveBeenNthCalledWith(4, { ...SETTINGS, targetLang: "fr" });
  });

  it("fixes the document language or goes back to detecting it", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage({ values: { ...VALUES, sourceLang: "en" } });
    const source = screen.getByRole("combobox", { name: m["settings.source.title"]() });

    await user.selectOptions(source, "fr");
    await user.selectOptions(source, m["settings.source.auto"]());

    expect(onAdvanced).toHaveBeenNthCalledWith(1, SETTING_ROW.SOURCE, { sourceLang: "fr" });
    expect(onAdvanced).toHaveBeenNthCalledWith(2, SETTING_ROW.SOURCE, { sourceLang: null });
  });

  it("filters rows by their label and hint and hides empty sections", () => {
    renderPage({ query: "vram" });

    expect(screen.getByRole("heading", { name: m["settings.section.engine"]() })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: m["settings.gpuLayers.title"]() })).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: m["settings.section.language"]() })).not.toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: m["settings.origin.title"]() })).not.toBeInTheDocument();
  });

  it("says so when nothing matches the search", () => {
    renderPage({ query: "zzzz-nothing" });

    expect(screen.getByText(m["settings.noResults"]())).toBeInTheDocument();
  });

  it("saves the pace of translation", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();
    const lookAhead = screen.getByRole("spinbutton", { name: m["settings.lookAhead.label"]() });

    await user.clear(lookAhead);
    await user.type(lookAhead, "8");
    await user.tab();

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.PACE, { lookAhead: 8 });
  });

  it("offers CUDA only when this computer can run it", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage({ info: { ...INFO, cudaAvailable: true } });
    const group = screen.getByRole("radiogroup", { name: m["settings.acceleration.title"]() });

    await user.click(within(group).getByRole("radio", { name: m["settings.acceleration.cuda"]() }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.ACCELERATION, { acceleration: "cuda" });
  });

  it("forces the GPU with the backend Iris ships for this system", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage({ info: { ...INFO, gpuBackend: "metal" } });
    const group = screen.getByRole("radiogroup", { name: m["settings.acceleration.title"]() });

    expect(within(group).getAllByRole("radio").map((radio) => radio.textContent?.trim())).toEqual([
      m["settings.acceleration.auto"](),
      m["settings.acceleration.metal"](),
      m["settings.acceleration.cpu"](),
    ]);
    await user.click(within(group).getByRole("radio", { name: m["settings.acceleration.metal"]() }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.ACCELERATION, { acceleration: "gpu" });
  });

  it("edits generic instructions and refuses them without the placeholders", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();
    const area = screen.getByRole("textbox", { name: m["settings.instructions.title"]() });
    const save = screen.getByRole("button", { name: m["settings.instructions.save"]() });

    expect(save).toBeDisabled();
    await user.clear(area);
    await user.type(area, "Academic tone.");
    expect(save).toBeDisabled();
    expect(screen.getByText(m["settings.instructions.required"]({ glossary: "{glossary}", context: "{context}" }))).toBeInTheDocument();

    await user.type(area, " {{glossary} {{context}");
    await user.click(save);

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.INSTRUCTIONS, { instructions: "Academic tone. {glossary} {context}" });
  });

  it("shows the fixed template of the HY-MT profile as read only", () => {
    renderPage({ info: { ...INFO, prompt: { ...INFO.prompt, profile: "hyMt" } } });

    expect(screen.getByRole("textbox", { name: m["settings.instructions.title"]() })).toHaveAttribute("readonly");
    expect(screen.getByText(m["settings.instructions.fixed"]())).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: m["settings.instructions.save"]() })).not.toBeInTheDocument();
  });

  it("saves extra requests for the fixed HY-MT template", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage({ info: { ...INFO, prompt: { ...INFO.prompt, profile: "hyMt" } } });

    await user.type(screen.getByRole("textbox", { name: m["settings.readerRequest.label"]() }), "Formal register.");
    await user.click(screen.getByRole("button", { name: m["settings.readerRequest.save"]() }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.INSTRUCTIONS, { readerRequest: "Formal register." });
  });

  it("clears the extra requests of the fixed HY-MT template", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage({
      values: { ...VALUES, readerRequest: "Formal register." },
      info: { ...INFO, prompt: { ...INFO.prompt, profile: "hyMt" } },
    });

    await user.click(screen.getByRole("button", { name: m["settings.readerRequest.clear"]() }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.INSTRUCTIONS, { readerRequest: null });
  });

  it("toggles which blocks stay untranslated", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();

    await user.click(screen.getByRole("checkbox", { name: m["settings.skip.formula"]() }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.SKIP, { skip: ["code", "bibliography"] });
  });

  it("keeps links untranslated as one more kind of block", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();

    await user.click(screen.getByRole("checkbox", { name: m["settings.skip.urls"]() }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.SKIP, { skip: ["code", "formula", "bibliography", "urls"] });
  });

  it("limits the image cache to the size the reader picks", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();

    await user.selectOptions(screen.getByRole("combobox", { name: m["settings.imageCache.title"]() }), "unlimited");

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.IMAGE_CACHE, { imageCache: "unlimited" });
  });

  it("disables threads and memory for an external engine", () => {
    renderPage({ builtIn: false });

    expect(screen.getByRole("spinbutton", { name: m["settings.threads.label"]() })).toBeDisabled();
    expect(screen.getByRole("checkbox", { name: m["settings.memory.unload"]({ minutes: 10 }) })).toBeDisabled();
  });

  it("releases the model after idle minutes", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();

    await user.click(screen.getByRole("checkbox", { name: m["settings.memory.unload"]({ minutes: 10 }) }));

    expect(onAdvanced).toHaveBeenCalledWith(SETTING_ROW.MEMORY, { unloadAfterMin: 10 });
  });

  it("chooses the OCR resolution and allows local network engines", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();

    await user.selectOptions(screen.getByRole("combobox", { name: m["settings.ocr.dpi"]() }), "400");
    await user.click(screen.getByRole("checkbox", { name: m["settings.lan.toggle"]() }));

    expect(onAdvanced).toHaveBeenNthCalledWith(1, SETTING_ROW.OCR, { ocrDpi: 400 });
    expect(onAdvanced).toHaveBeenNthCalledWith(2, SETTING_ROW.LAN, { allowLan: true });
  });

  it("chooses the OCR engine and the confidence below which paragraphs are flagged", async () => {
    const user = userEvent.setup();
    const { onAdvanced } = renderPage();

    await user.selectOptions(screen.getByRole("combobox", { name: m["settings.ocr.engine"]() }), "tesseract");
    await user.click(screen.getByRole("radio", { name: m["settings.ocr.flagBelow85"]() }));

    expect(onAdvanced).toHaveBeenNthCalledWith(1, SETTING_ROW.OCR, { ocrEngine: "tesseract" });
    expect(onAdvanced).toHaveBeenNthCalledWith(2, SETTING_ROW.OCR, { ocrFlagBelow: "below85" });
    expect(screen.getByRole("radio", { name: m["settings.ocr.flagBelow70"]() })).toHaveAttribute("aria-checked", "true");
    expect(screen.queryByText(m["settings.ocr.tesseractMissing"]())).not.toBeInTheDocument();
  });

  it("disables Tesseract and explains why when it is not installed", () => {
    renderPage({ info: { ...INFO, tesseractAvailable: false } });

    expect(screen.getByRole("option", { name: m["settings.ocr.engineTesseract"]() })).toBeDisabled();
    expect(screen.getByRole("option", { name: m["settings.ocr.engineOcrs"]() })).toBeEnabled();
    expect(screen.getByText(m["settings.ocr.tesseractMissing"]())).toBeInTheDocument();
  });

  it("moves the database and offers a restart once a move is staged", async () => {
    const user = userEvent.setup();
    const { onMoveDatabase, onRestart } = renderPage({ info: { ...INFO, pendingDatabase: "/books/library.db" } });

    await user.click(screen.getByRole("button", { name: m["settings.database.move"]() }));
    expect(screen.getByText(m["settings.database.pending"]({ path: "/books/library.db" }))).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: m["settings.restart.action"]() }));

    expect(onMoveDatabase).toHaveBeenCalledOnce();
    expect(onRestart).toHaveBeenCalledOnce();
  });

  it("shows the config file with the latest change highlighted and opens it", async () => {
    const user = userEvent.setup();
    const { onOpenConfig } = renderPage();
    const aside = screen.getByRole("complementary", { name: m["settings.config.label"]() });

    expect(within(aside).getByText("dpi = 400")).toHaveAttribute("data-changed");
    expect(within(aside).getByText("[ocr]")).not.toHaveAttribute("data-changed");
    await user.click(within(aside).getByRole("button", { name: m["settings.config.open"]() }));

    expect(onOpenConfig).toHaveBeenCalledOnce();
  });

  it("flags a row whose change could not be saved", () => {
    renderPage({ failedRow: SETTING_ROW.PARAMETERS });

    expect(screen.getByRole("alert")).toHaveTextContent(m["settings.saveFailed"]());
  });
});
