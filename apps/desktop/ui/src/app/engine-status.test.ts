import { describe, expect, it } from "vitest";
import { ENGINE_DEVICE, ENGINE_ORIGIN, ENGINE_STATUS, ENGINE_TIER } from "../features/reader";
import { ENGINE_PHASE, readerEngine } from "./engine-status";

describe("readerEngine", () => {
  it("carries origin, tier and device to the reader", () => {
    const engine = readerEngine({
      phase: ENGINE_PHASE.READY,
      origin: ENGINE_ORIGIN.SIDECAR,
      engineId: "iris:hy-mt",
      model: "Hy-MT2-7B",
      tier: ENGINE_TIER.HIGH,
      device: ENGINE_DEVICE.GPU,
      targetLang: "es",
      developerMode: false,
      basicFallback: true,
    });
    expect(engine).toEqual({
      status: ENGINE_STATUS.READY,
      name: "Hy-MT2-7B",
      origin: ENGINE_ORIGIN.SIDECAR,
      tier: ENGINE_TIER.HIGH,
      device: ENGINE_DEVICE.GPU,
      basicFallback: true,
    });
  });

  it("reports an offline engine without details when there is no status", () => {
    expect(readerEngine(null)).toEqual({ status: ENGINE_STATUS.OFFLINE, name: "" });
  });
});
