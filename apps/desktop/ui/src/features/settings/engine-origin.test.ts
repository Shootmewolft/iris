import type { DiscoveredServer, EngineStatusDto, ModelDto } from "../../shared/ipc";
import { m } from "../../shared/i18n";
import { ORIGIN_KIND, currentOrigin, originLabel, originOptions, runsBuiltIn, serverChoice } from "./engine-origin";

function nth<T>(items: readonly T[], index: number): T {
  const item = items[index];
  if (item === undefined) throw new Error(`no item at ${index}`);
  return item;
}

const INSTALLED: ModelDto = {
  id: "hy-mt2-7b-q4-k-m",
  displayName: "HY-MT2 7B",
  tier: "high",
  role: "primary",
  format: "gguf",
  license: "apache2",
  attributionRequired: false,
  sizeBytes: 4_000_000_000,
  pairs: null,
  supportsPair: true,
  state: { kind: "installed" },
  fits: true,
  recommended: true,
  preferred: true,
  active: true,
} as ModelDto;

const AVAILABLE: ModelDto = { ...INSTALLED, id: "other", state: { kind: "available" } } as ModelDto;

const LM_STUDIO: DiscoveredServer = { origin: "lmStudio", baseUrl: "http://127.0.0.1:1234/v1", models: ["qwen", "hy-mt"] };

function status(overrides: Partial<EngineStatusDto>): EngineStatusDto {
  return { phase: "ready", origin: null, engineId: null, model: null, targetLang: "es", developerMode: false, ...overrides } as EngineStatusDto;
}

describe("originOptions", () => {
  it("lists installed catalog models then every model of every local server", () => {
    const options = originOptions([INSTALLED, AVAILABLE], [LM_STUDIO]);

    expect(options.map((option) => option.choice.kind)).toEqual([ORIGIN_KIND.CATALOG, ORIGIN_KIND.SERVER, ORIGIN_KIND.SERVER]);
    expect(new Set(options.map((option) => option.value)).size).toBe(3);
  });
});

describe("currentOrigin", () => {
  const options = originOptions([INSTALLED], [LM_STUDIO]);

  it("selects the active catalog model", () => {
    expect(currentOrigin(options, INSTALLED.id, status({ origin: "sidecar" }))).toBe(nth(options, 0).value);
  });

  it("selects the server model in use when no catalog model is active", () => {
    expect(currentOrigin(options, null, status({ origin: "lmStudio", model: "hy-mt" }))).toBe(nth(options, 2).value);
  });

  it("selects nothing when the engine is unknown", () => {
    expect(currentOrigin(options, null, status({}))).toBeNull();
  });
});

describe("serverChoice", () => {
  it("builds an engine choice for a server model and nothing for a catalog model", () => {
    const options = originOptions([INSTALLED], [LM_STUDIO]);

    expect(serverChoice(nth(options, 1), "es")).toMatchObject({ origin: "lmStudio", baseUrl: LM_STUDIO.baseUrl, model: "qwen", targetLang: "es" });
    expect(serverChoice(nth(options, 0), "es")).toBeNull();
  });
});

describe("originLabel", () => {
  it("names a catalog model by its display name and a server model with its server", () => {
    const options = originOptions([INSTALLED], [LM_STUDIO]);

    expect(originLabel(nth(options, 0))).toBe(INSTALLED.displayName);
    expect(originLabel(nth(options, 1))).toBe(m["settings.origin.server"]({ model: "qwen", server: m["engines.server.lmStudio"]() }));
  });
});

describe("runsBuiltIn", () => {
  it("is true for the Iris engine and false for an external server", () => {
    expect(runsBuiltIn(INSTALLED.id, status({ origin: "sidecar" }))).toBe(true);
    expect(runsBuiltIn(null, status({ origin: "sidecar" }))).toBe(true);
    expect(runsBuiltIn(null, null)).toBe(true);
    expect(runsBuiltIn(null, status({ origin: "ollama", model: "qwen" }))).toBe(false);
  });
});
