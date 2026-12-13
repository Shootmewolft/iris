import type { AdvancedSettingsDto, DiscoveredServer, EngineChoiceDto, ModelDto, SettingsInfoDto } from "../../shared/ipc";
import { SETTING_ROW } from "./settings-rows";
import { SettingsState, type SettingsServices } from "./settings-state.svelte";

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
  prompt: { profile: "generic", defaultInstructions: "{glossary} {context}", fixedTemplate: "{source_text}" },
  pendingDatabase: null,
  pendingModelsDir: null,
  gpuBackend: "vulkan",
  cudaAvailable: false,
  tesseractAvailable: true,
};

const INSTALLED = { id: "hy-mt2-7b", state: { kind: "installed" }, supportsPair: true } as ModelDto;
const SERVER: DiscoveredServer = { origin: "ollama", baseUrl: "http://127.0.0.1:11434/v1", models: ["qwen"] };

function nth<T>(items: readonly T[], index: number): T {
  const item = items[index];
  if (item === undefined) throw new Error(`no item at ${index}`);
  return item;
}

function services(overrides: Partial<SettingsServices> = {}) {
  let file = "[translation]\nlook_ahead = 5\n";
  const base = {
    advanced: vi.fn(async () => VALUES),
    saveAdvanced: vi.fn(async (next: AdvancedSettingsDto) => {
      file = `[translation]\nlook_ahead = ${next.lookAhead}\n`;
      return next;
    }),
    info: vi.fn(async () => INFO),
    storage: vi.fn(async () => ({ databasePath: "/data/library.db", modelsDir: "/data/models" })),
    configFile: vi.fn(async () => ({ path: "/config/config.toml", text: file })),
    openConfigFile: vi.fn(async () => {}),
    chooseFolder: vi.fn(async () => "/books"),
    moveDatabase: vi.fn(async () => {}),
    setModelsDir: vi.fn(async () => {}),
    restart: vi.fn(async () => {}),
    engines: vi.fn(async () => ({ models: [INSTALLED], activeModel: INSTALLED.id, status: null })),
    servers: vi.fn(async () => [SERVER]),
    useCatalogModel: vi.fn(async () => {}),
    useServer: vi.fn(async (_choice: EngineChoiceDto) => {}),
  } satisfies SettingsServices;
  return { ...base, ...overrides } as typeof base;
}

async function loaded(fake = services()) {
  const state = new SettingsState(fake);
  await state.load();
  return state;
}

describe("SettingsState", () => {
  it("loads every value, the config file and the engine origins", async () => {
    const state = await loaded();

    expect(state.values).toEqual(VALUES);
    expect(state.storage?.databasePath).toBe("/data/library.db");
    expect(state.config?.text).toContain("look_ahead = 5");
    expect(state.origins).toHaveLength(2);
    expect(state.origin).toBe(nth(state.origins, 0).value);
    expect(state.restartNeeded).toBe(false);
  });

  it("saves a change, marks its row and highlights the changed config line", async () => {
    const fake = services();
    const state = await loaded(fake);

    await state.update(SETTING_ROW.PACE, { lookAhead: 7 });

    expect(fake.saveAdvanced).toHaveBeenCalledWith({ ...VALUES, lookAhead: 7 });
    expect(state.values?.lookAhead).toBe(7);
    expect(state.changedRow).toBe(SETTING_ROW.PACE);
    expect(state.changedLine).toBe(1);
    expect(state.failedRow).toBeNull();
  });

  it("keeps the previous values and flags the row when saving fails", async () => {
    const state = await loaded(services({ saveAdvanced: vi.fn(async () => Promise.reject(new Error("invalid"))) }));

    await state.update(SETTING_ROW.INSTRUCTIONS, { instructions: "no placeholders" });

    expect(state.values).toEqual(VALUES);
    expect(state.failedRow).toBe(SETTING_ROW.INSTRUCTIONS);
  });

  it("stages a database move in the chosen folder and reports that a restart is needed", async () => {
    const fake = services({ info: vi.fn(async () => INFO) });
    const state = await loaded(fake);
    fake.info.mockResolvedValue({ ...INFO, pendingDatabase: "/books/library.db" });

    await state.moveDatabase();

    expect(fake.moveDatabase).toHaveBeenCalledWith("/books");
    expect(state.restartNeeded).toBe(true);
    expect(state.changedRow).toBe(SETTING_ROW.DATABASE);
  });

  it("does nothing when no folder is chosen", async () => {
    const fake = services({ chooseFolder: vi.fn(async () => null) });
    const state = await loaded(fake);

    await state.changeModelsDir();

    expect(fake.setModelsDir).not.toHaveBeenCalled();
    expect(state.changedRow).toBeNull();
  });

  it("switches to a catalog model or to a local server model", async () => {
    const fake = services();
    const state = await loaded(fake);

    await state.chooseOrigin(nth(state.origins, 0).value, "es");
    await state.chooseOrigin(nth(state.origins, 1).value, "es");

    expect(fake.useCatalogModel).toHaveBeenCalledWith(INSTALLED.id);
    expect(fake.useServer).toHaveBeenCalledWith(expect.objectContaining({ origin: "ollama", model: "qwen", targetLang: "es" }));
  });

  it("still loads when no local server answers", async () => {
    const state = await loaded(services({ servers: vi.fn(async () => Promise.reject(new Error("offline"))) }));

    expect(state.origins).toHaveLength(1);
  });

  it("picks up a hand edit of the config file", async () => {
    const fake = services();
    const state = await loaded(fake);
    fake.advanced.mockResolvedValue({ ...VALUES, ocrDpi: 400 });
    fake.configFile.mockResolvedValue({ path: "/config/config.toml", text: "[translation]\nlook_ahead = 5\n\n[ocr]\ndpi = 400\n" });

    await state.syncFromFile();

    expect(state.values?.ocrDpi).toBe(400);
    expect(state.changedLine).toBe(4);
  });
});
