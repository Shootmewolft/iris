import { m } from "../../shared/i18n";
import { aheadSummary, engineSummary } from "./engine-panel";
import { ENGINE_DEVICE, ENGINE_ORIGIN, ENGINE_STATUS, ENGINE_TIER } from "./types";

describe("engineSummary", () => {
  it("names the tier and where it runs for catalog models", () => {
    expect(engineSummary({ status: ENGINE_STATUS.READY, name: "Qwen", tier: ENGINE_TIER.HIGH, device: ENGINE_DEVICE.GPU })).toBe(
      m["reader.engine.tierOnDevice"]({ tier: m["reader.engine.tier.high"](), device: m["reader.engine.device.gpu"]() }),
    );
  });

  it("names only the tier when the device is unknown", () => {
    expect(engineSummary({ status: ENGINE_STATUS.READY, name: "Opus", tier: ENGINE_TIER.BASIC })).toBe(
      m["reader.engine.tierOnly"]({ tier: m["reader.engine.tier.basic"]() }),
    );
  });

  it("names the origin and model for external engines, which have no tier", () => {
    expect(engineSummary({ status: ENGINE_STATUS.READY, name: "qwen-7b", origin: ENGINE_ORIGIN.LM_STUDIO })).toBe(
      m["reader.engine.originModel"]({ origin: m["reader.engine.origin.lmStudio"](), model: "qwen-7b" }),
    );
  });

  it("names the model and device for a user-picked GGUF", () => {
    expect(engineSummary({ status: ENGINE_STATUS.READY, name: "my.gguf", origin: ENGINE_ORIGIN.SIDECAR, device: ENGINE_DEVICE.CPU })).toBe(
      m["reader.engine.modelOnDevice"]({ model: "my.gguf", device: m["reader.engine.device.cpu"]() }),
    );
  });

  it("says when the engine does not answer", () => {
    expect(engineSummary({ status: ENGINE_STATUS.OFFLINE, name: "qwen-7b", origin: ENGINE_ORIGIN.OLLAMA })).toBe(
      m["reader.engine.offline"]({ name: "qwen-7b" }),
    );
  });

  it("says when the engine is starting", () => {
    expect(engineSummary({ status: ENGINE_STATUS.CONNECTING, name: "qwen-7b", tier: ENGINE_TIER.HIGH })).toBe(
      m["reader.engine.connecting"]({ name: "qwen-7b" }),
    );
  });
});

describe("aheadSummary", () => {
  it("counts the pages already translated past the current one", () => {
    expect(aheadSummary({ first: 43, last: 47 }, 42)).toBe(m["reader.engine.aheadMany"]({ count: 5 }));
  });

  it("uses the singular for one page", () => {
    expect(aheadSummary({ first: 43, last: 43 }, 42)).toBe(m["reader.engine.aheadOne"]());
  });

  it("says nothing when no page is ready ahead", () => {
    expect(aheadSummary(undefined, 42)).toBeUndefined();
  });
});
