import type { EngineStatusDto, ModelDto, ModelsOverviewDto } from "../../shared/ipc";
import {
  ENGINE_HERO,
  ENGINE_PLACE,
  catalogModels,
  diskFullDetails,
  downloadPlan,
  downloadedFraction,
  downloadedModels,
  engineHero,
  flameTiers,
  modelActions,
  splitQuant,
  primaryModelFor,
  withDownloadStarted,
  withFailure,
  withProgress,
  withState,
} from "./models-mapping";
import { MODEL_ACTION, MODEL_STATE, TIER } from "./types";

const GB = 1_000_000_000;

function model(overrides: Partial<ModelDto>): ModelDto {
  return {
    id: "hy-mt2-1.8b-q4-k-m",
    displayName: "Hy-MT2 1.8B",
    tier: TIER.MEDIUM,
    role: "primary",
    format: "gguf",
    license: "apache2",
    attributionRequired: false,
    sizeBytes: GB,
    pairs: null,
    supportsPair: true,
    state: { kind: MODEL_STATE.AVAILABLE },
    fits: true,
    recommended: false,
    preferred: false,
    active: false,
    ...overrides,
  };
}

const BASIC = model({ id: "opus-mt-en-es", tier: TIER.BASIC, format: "opusMt", sizeBytes: 300_000_000 });
const MEDIUM = model({ recommended: true });
const MEDIUM_ALT = model({ id: "qwen3.5-4b-q4-k-m", role: "alternative" });
const MAX = model({ id: "hy-mt2-7b-q8-0", tier: TIER.MAX, fits: false, sizeBytes: 8 * GB });

function overview(models: ModelDto[]): ModelsOverviewDto {
  return {
    hardware: {
      totalRamBytes: 16 * GB,
      availableRamBytes: 10 * GB,
      cpuLogicalCores: 8,
      gpuName: null,
      gpuKind: null,
      vramBytes: null,
      freeDiskBytes: 200 * GB,
    },
    recommendedTier: TIER.MEDIUM,
    fittingTiers: [TIER.BASIC, TIER.MEDIUM, TIER.HIGH],
    models,
    preferredModel: null,
    activeModel: null,
    sourceLang: "en",
    targetLang: "es",
  };
}

describe("flameTiers", () => {
  it("marks every tier with its fit and the recommendation", () => {
    expect(flameTiers(overview([]))).toEqual([
      { tier: TIER.BASIC, fits: true, recommended: false },
      { tier: TIER.MEDIUM, fits: true, recommended: true },
      { tier: TIER.HIGH, fits: true, recommended: false },
      { tier: TIER.MAX, fits: false, recommended: false },
    ]);
  });
});

describe("download state updates", () => {
  it("turns a progress event into a downloading state", () => {
    const next = withProgress(overview([MEDIUM]), { modelId: MEDIUM.id, downloadedBytes: 250, totalBytes: 1000 });

    expect(next.models[0]?.state).toEqual({ kind: MODEL_STATE.DOWNLOADING, downloadedBytes: 250, totalBytes: 1000 });
    expect(downloadedFraction(next.models[0]!.state, MEDIUM.sizeBytes)).toBe(0.25);
  });

  it("keeps partial bytes after a failure so the download can resume", () => {
    const downloading = withProgress(overview([MEDIUM]), { modelId: MEDIUM.id, downloadedBytes: 250, totalBytes: 1000 });

    expect(withFailure(downloading, MEDIUM.id).models[0]?.state).toEqual({ kind: MODEL_STATE.PARTIAL, downloadedBytes: 250 });
    expect(withFailure(overview([MEDIUM]), MEDIUM.id).models[0]?.state).toEqual({ kind: MODEL_STATE.AVAILABLE });
  });

  it("starts a download from the bytes already on disk", () => {
    const partial = model({ state: { kind: MODEL_STATE.PARTIAL, downloadedBytes: 400 } });

    expect(withDownloadStarted(overview([partial]), partial.id).models[0]?.state).toEqual({
      kind: MODEL_STATE.DOWNLOADING,
      downloadedBytes: 400,
      totalBytes: partial.sizeBytes,
    });
  });

  it("marks an installed model", () => {
    const next = withState(overview([MEDIUM, BASIC]), BASIC.id, { kind: MODEL_STATE.INSTALLED });

    expect(next.models.map((item) => item.state.kind)).toEqual([MODEL_STATE.AVAILABLE, MODEL_STATE.INSTALLED]);
  });

  it("reports no fraction for models that are not downloading", () => {
    expect(downloadedFraction({ kind: MODEL_STATE.AVAILABLE }, GB)).toBeNull();
    expect(downloadedFraction({ kind: MODEL_STATE.PARTIAL, downloadedBytes: GB / 2 }, GB)).toBe(0.5);
  });
});

describe("modelActions", () => {
  it("offers the actions that fit each state", () => {
    expect(modelActions(MEDIUM)).toEqual([MODEL_ACTION.DOWNLOAD]);
    expect(modelActions(model({ state: { kind: MODEL_STATE.PARTIAL, downloadedBytes: 1 } }))).toEqual([
      MODEL_ACTION.RESUME,
      MODEL_ACTION.REMOVE,
    ]);
    expect(modelActions(model({ state: { kind: MODEL_STATE.DOWNLOADING, downloadedBytes: 1, totalBytes: 2 } }))).toEqual([
      MODEL_ACTION.CANCEL,
    ]);
    expect(modelActions(model({ state: { kind: MODEL_STATE.INSTALLED } }))).toEqual([MODEL_ACTION.PREFER, MODEL_ACTION.REMOVE]);
    expect(modelActions(model({ state: { kind: MODEL_STATE.INSTALLED }, preferred: true }))).toEqual([MODEL_ACTION.REMOVE]);
  });

  it("does not offer to prefer a model that cannot translate the pair", () => {
    expect(modelActions(model({ state: { kind: MODEL_STATE.INSTALLED }, supportsPair: false }))).toEqual([MODEL_ACTION.REMOVE]);
  });
});

describe("primaryModelFor", () => {
  it("picks the primary model of a tier that supports the pair", () => {
    expect(primaryModelFor([MEDIUM_ALT, MEDIUM, BASIC], TIER.MEDIUM)?.id).toBe(MEDIUM.id);
    expect(primaryModelFor([model({ ...BASIC, supportsPair: false })], TIER.BASIC)).toBeUndefined();
  });
});

describe("downloadPlan", () => {
  it("downloads basic first so reading can start while the chosen model arrives", () => {
    expect(downloadPlan([BASIC, MEDIUM], MEDIUM.id)).toEqual([BASIC.id, MEDIUM.id]);
  });

  it("skips models already installed", () => {
    const installedBasic = model({ ...BASIC, state: { kind: MODEL_STATE.INSTALLED } });

    expect(downloadPlan([installedBasic, MEDIUM], MEDIUM.id)).toEqual([MEDIUM.id]);
  });

  it("skips basic when it cannot translate the pair", () => {
    expect(downloadPlan([model({ ...BASIC, supportsPair: false }), MEDIUM], MEDIUM.id)).toEqual([MEDIUM.id]);
  });

  it("downloads only basic when basic is the choice", () => {
    expect(downloadPlan([BASIC, MEDIUM], BASIC.id)).toEqual([BASIC.id]);
  });
});

function status(overrides: Partial<EngineStatusDto>): EngineStatusDto {
  return {
    phase: "ready",
    origin: null,
    engineId: null,
    model: null,
    tier: null,
    device: null,
    targetLang: "es",
    developerMode: false,
    basicFallback: false,
    ...overrides,
  };
}

const INSTALLED_HIGH = model({
  id: "hy-mt2-7b-q4-k-m",
  displayName: "Hy-MT2 7B Q4_K_M",
  tier: TIER.HIGH,
  state: { kind: MODEL_STATE.INSTALLED },
  active: true,
});

describe("splitQuant", () => {
  it("separates the quantization tag from the model name", () => {
    expect(splitQuant("Hy-MT2 1.8B Q4_K_M")).toEqual({ name: "Hy-MT2 1.8B", quant: "q4_k_m" });
  });

  it("keeps names without a quantization tag whole", () => {
    expect(splitQuant("Opus-MT en-es")).toEqual({ name: "Opus-MT en-es", quant: null });
  });
});

describe("model tables", () => {
  const opus = model({ ...BASIC, displayName: "Opus-MT en-es" });
  const medium = model({ ...MEDIUM, displayName: "Hy-MT2 1.8B Q4_K_M" });
  const max = model({ ...MAX, displayName: "Hy-MT2 7B Q8_0" });
  const models = [opus, medium, INSTALLED_HIGH, max];

  it("lists installed models as downloaded and the rest as the catalog", () => {
    expect(downloadedModels(models, "").map((item) => item.id)).toEqual([INSTALLED_HIGH.id]);
    expect(catalogModels(models, "").map((item) => item.id)).toEqual([opus.id, medium.id, max.id]);
  });

  it("filters both tables by model name ignoring case and spaces around the query", () => {
    expect(catalogModels(models, "  hy-mt2 1.8 ").map((item) => item.id)).toEqual([medium.id]);
    expect(downloadedModels(models, "OPUS")).toEqual([]);
    expect(catalogModels(models, "OPUS").map((item) => item.id)).toEqual([opus.id]);
  });
});

describe("engineHero", () => {
  it("names the tier of the catalog model in use and where it runs", () => {
    const withGpu = { ...overview([INSTALLED_HIGH]), hardware: { ...overview([]).hardware, gpuName: "RTX", vramBytes: 8 * GB } };

    expect(engineHero(withGpu, status({}))).toEqual({
      kind: ENGINE_HERO.TIER,
      tier: TIER.HIGH,
      name: "Hy-MT2 7B Q4_K_M",
      place: { kind: ENGINE_PLACE.GPU, vramBytes: 8 * GB },
    });
  });

  it("runs on the processor without video memory or for the basic translator", () => {
    const basicInUse = model({ ...BASIC, state: { kind: MODEL_STATE.INSTALLED }, active: true, displayName: "Opus-MT en-es" });
    const withGpu = { ...overview([basicInUse]), hardware: { ...overview([]).hardware, vramBytes: 8 * GB } };

    expect(engineHero(overview([INSTALLED_HIGH]), status({}))).toMatchObject({ place: { kind: ENGINE_PLACE.CPU } });
    expect(engineHero(withGpu, status({}))).toMatchObject({ place: { kind: ENGINE_PLACE.CPU } });
  });

  it("trusts the device the engine reports over the model format", () => {
    const withGpu = { ...overview([INSTALLED_HIGH]), hardware: { ...overview([]).hardware, vramBytes: 8 * GB } };

    expect(engineHero(withGpu, status({ device: "cpu" }))).toMatchObject({ place: { kind: ENGINE_PLACE.CPU } });
  });

  it("names the external server and model when no catalog model is in use", () => {
    expect(engineHero(overview([MEDIUM]), status({ origin: "lmStudio", model: "qwen-7b" }))).toEqual({
      kind: ENGINE_HERO.EXTERNAL,
      origin: "lmStudio",
      model: "qwen-7b",
    });
  });

  it("says nothing translates yet without a configured engine", () => {
    expect(engineHero(overview([MEDIUM]), status({ phase: "notConfigured", origin: "lmStudio", model: "qwen-7b" }))).toEqual({
      kind: ENGINE_HERO.NONE,
    });
    expect(engineHero(overview([MEDIUM]), null)).toEqual({ kind: ENGINE_HERO.NONE });
  });
});

describe("diskFullDetails", () => {
  const paused = model({ sizeBytes: 5_000_000_000, state: { kind: MODEL_STATE.PARTIAL, downloadedBytes: 3_200_000_000 } });

  it("reports where the download stopped and how much space to free", () => {
    expect(diskFullDetails(paused, 300_000_000)).toEqual({
      downloadedBytes: 3_200_000_000,
      totalBytes: 5_000_000_000,
      fraction: 0.64,
      bytesToFree: 1_500_000_000,
    });
  });

  it("leaves the space to free unknown when free space is unknown", () => {
    expect(diskFullDetails(paused, null).bytesToFree).toBeNull();
  });
});
