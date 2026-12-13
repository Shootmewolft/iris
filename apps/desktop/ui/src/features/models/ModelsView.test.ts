import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { formatBytes } from "../../shared/i18n/format";
import type { EngineStatusDto, ModelDto, ModelsOverviewDto } from "../../shared/ipc";
import ModelsView from "./ModelsView.svelte";
import { TIER_TITLE } from "./tier-labels";
import { DOWNLOAD_FAILURE, MODEL_ACTION, MODEL_STATE, TIER } from "./types";

const GB = 1_000_000_000;

function model(overrides: Partial<ModelDto>): ModelDto {
  return {
    id: "hy-mt2-1.8b-q4-k-m",
    displayName: "Hy-MT2 1.8B Q4_K_M",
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
    recommended: true,
    preferred: false,
    active: false,
    ...overrides,
  };
}

const OVERVIEW: ModelsOverviewDto = {
  hardware: {
    totalRamBytes: 16 * GB,
    availableRamBytes: 10 * GB,
    cpuLogicalCores: 8,
    gpuName: "RTX 4060",
    gpuKind: "discrete",
    vramBytes: 8 * GB,
    freeDiskBytes: 200_000_000,
  },
  recommendedTier: TIER.HIGH,
  fittingTiers: [TIER.BASIC, TIER.MEDIUM, TIER.HIGH],
  models: [
    model({
      id: "hy-mt2-7b-q4-k-m",
      displayName: "Hy-MT2 7B Q4_K_M",
      tier: TIER.HIGH,
      sizeBytes: 4.4 * GB,
      active: true,
      state: { kind: MODEL_STATE.INSTALLED },
    }),
    model({
      id: "opus-mt-en-es",
      displayName: "Opus-MT en-es",
      format: "opusMt",
      tier: TIER.BASIC,
      recommended: false,
      state: { kind: MODEL_STATE.INSTALLED },
      pairs: [{ source: "en", target: "es" }],
    }),
    model({ state: { kind: MODEL_STATE.DOWNLOADING, downloadedBytes: GB / 4, totalBytes: GB } }),
    model({ id: "hy-mt2-7b-q8-0", displayName: "Hy-MT2 7B Q8_0", tier: TIER.MAX, fits: false, recommended: false }),
    model({
      id: "qwen3.5-9b-q4-k-m",
      displayName: "Qwen3.5 9B Q4_K_M",
      tier: TIER.HIGH,
      sizeBytes: 5 * GB,
      state: { kind: MODEL_STATE.PARTIAL, downloadedBytes: 3_200_000_000 },
    }),
  ],
  preferredModel: "hy-mt2-7b-q4-k-m",
  activeModel: "hy-mt2-7b-q4-k-m",
  sourceLang: "en",
  targetLang: "es",
};

const STATUS: EngineStatusDto = {
  phase: "ready",
  origin: "sidecar",
  engineId: "sidecar",
  model: "Hy-MT2 7B Q4_K_M",
  tier: TIER.HIGH,
  device: "gpu",
  targetLang: "es",
  developerMode: false,
  basicFallback: false,
};

function renderView(overrides: Record<string, unknown> = {}) {
  const callbacks = { onAction: vi.fn(), onRescanHardware: vi.fn(), onChooseModelsFolder: vi.fn() };
  render(ModelsView, {
    overview: OVERVIEW,
    status: STATUS,
    query: "",
    failure: null,
    modelsFolder: "/home/reader/.local/share/iris/models",
    rescanning: false,
    ...callbacks,
    ...overrides,
  });
  return callbacks;
}

function table(title: string) {
  return screen.getByRole("table", { name: title });
}

describe("ModelsView", () => {
  it("names the tier in use and where it runs, and analyzes the computer again", async () => {
    const user = userEvent.setup();
    const { onRescanHardware } = renderView();

    const tier = TIER_TITLE[TIER.HIGH]();
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent(m["models.hero.title.tier"]({ tier }));
    expect(screen.getByRole("img", { name: m["models.hero.flame.tier"]({ tier }) })).toBeInTheDocument();
    expect(screen.getByText(m["models.hero.engine.gpu"]({ name: "Hy-MT2 7B Q4_K_M", vram: formatBytes(8 * GB) }))).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: m["models.rescanHardware"]() }));

    expect(onRescanHardware).toHaveBeenCalledOnce();
  });

  it("renders no title bar or back button of its own", () => {
    renderView();

    expect(screen.queryByRole("heading", { name: m["models.title"]() })).toBeNull();
  });

  it("lists downloaded models with the one in use and lets another one be used", async () => {
    const user = userEvent.setup();
    const { onAction } = renderView();

    const downloaded = table(m["models.downloaded.title"]());
    const inUse = within(downloaded).getByRole("row", { name: /Hy-MT2 7B/ });
    expect(within(inUse).getByText(m["models.state.inUse"]())).toBeInTheDocument();
    expect(within(inUse).getByText("q4_k_m")).toBeInTheDocument();
    const opus = within(downloaded).getByRole("row", { name: /Opus-MT/ });
    await user.click(within(opus).getByRole("button", { name: m["models.action.use"]() }));

    expect(onAction).toHaveBeenCalledExactlyOnceWith("opus-mt-en-es", MODEL_ACTION.PREFER);
  });

  it("offers models above the hardware in the catalog with a warning", async () => {
    const user = userEvent.setup();
    const { onAction } = renderView();

    const max = within(table(m["models.catalog.title"]())).getByRole("row", { name: /q8_0/ });
    expect(within(max).getByText(m["models.catalog.slow"]())).toBeInTheDocument();
    await user.click(within(max).getByRole("button", { name: m["models.action.downloadAnyway"]() }));

    expect(onAction).toHaveBeenCalledExactlyOnceWith("hy-mt2-7b-q8-0", MODEL_ACTION.DOWNLOAD);
  });

  it("shows a running download in the catalog and lets it be cancelled", async () => {
    const user = userEvent.setup();
    const { onAction } = renderView();

    const row = within(table(m["models.catalog.title"]())).getByRole("row", { name: /1\.8B/ });
    expect(within(row).getByRole("progressbar")).toHaveAttribute("aria-valuenow", "25");
    await user.click(within(row).getByRole("button", { name: m["models.action.cancel"]() }));

    expect(onAction).toHaveBeenCalledExactlyOnceWith("hy-mt2-1.8b-q4-k-m", MODEL_ACTION.CANCEL);
  });

  it("filters both tables by the search text", () => {
    renderView({ query: "opus" });

    expect(within(table(m["models.downloaded.title"]())).getAllByRole("row")).toHaveLength(2);
    expect(within(table(m["models.catalog.title"]())).getByText(m["models.search.empty"]({ query: "opus" }))).toBeInTheDocument();
  });

  it("explains a full disk with where the download stopped, the folder, and resumes it", async () => {
    const user = userEvent.setup();
    const { onAction } = renderView({ failure: { modelId: "qwen3.5-9b-q4-k-m", reason: DOWNLOAD_FAILURE.DISK_FULL } });

    const alert = screen.getByRole("alert");
    expect(within(alert).getByText(m["models.diskFull.title"]())).toBeInTheDocument();
    expect(
      within(alert).getByText(
        m["models.diskFull.body"]({ name: "Qwen3.5 9B Q4_K_M", downloaded: formatBytes(3_200_000_000), total: formatBytes(5 * GB), needed: formatBytes(1_600_000_000) }),
      ),
    ).toBeInTheDocument();
    expect(within(alert).getByText("/home/reader/.local/share/iris/models")).toBeInTheDocument();
    expect(within(alert).getByRole("progressbar")).toHaveAttribute("aria-valuenow", "64");
    await user.click(within(alert).getByRole("button", { name: m["models.diskFull.resume"]() }));

    expect(onAction).toHaveBeenCalledExactlyOnceWith("qwen3.5-9b-q4-k-m", MODEL_ACTION.RESUME);
  });

  it("offers another folder when the disk is full", async () => {
    const user = userEvent.setup();
    const { onChooseModelsFolder } = renderView({ failure: { modelId: "qwen3.5-9b-q4-k-m", reason: DOWNLOAD_FAILURE.DISK_FULL } });

    await user.click(within(screen.getByRole("alert")).getByRole("button", { name: m["models.diskFull.chooseFolder"]() }));

    expect(onChooseModelsFolder).toHaveBeenCalledOnce();
  });

  it("explains any other failed download with its typed reason", () => {
    renderView({ failure: { modelId: "hy-mt2-1.8b-q4-k-m", reason: DOWNLOAD_FAILURE.NETWORK } });

    expect(within(screen.getByRole("alert")).getByText(m["models.error.network"]())).toBeInTheDocument();
  });
});
