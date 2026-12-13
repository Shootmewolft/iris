import { m } from "../../shared/i18n";
import {
  ENGINE_DEVICE,
  ENGINE_ORIGIN,
  ENGINE_STATUS,
  ENGINE_TIER,
  type EngineDevice,
  type EngineOrigin,
  type EngineStatus,
  type EngineTier,
  type PageRange,
  type ReaderEngine,
} from "./types";

const TIER_LABEL: Record<EngineTier, () => string> = {
  [ENGINE_TIER.BASIC]: () => m["reader.engine.tier.basic"](),
  [ENGINE_TIER.MEDIUM]: () => m["reader.engine.tier.medium"](),
  [ENGINE_TIER.HIGH]: () => m["reader.engine.tier.high"](),
  [ENGINE_TIER.MAX]: () => m["reader.engine.tier.max"](),
};

const DEVICE_LABEL: Record<EngineDevice, () => string> = {
  [ENGINE_DEVICE.GPU]: () => m["reader.engine.device.gpu"](),
  [ENGINE_DEVICE.CPU]: () => m["reader.engine.device.cpu"](),
};

const ORIGIN_LABEL: Record<Exclude<EngineOrigin, typeof ENGINE_ORIGIN.SIDECAR>, () => string> = {
  [ENGINE_ORIGIN.LM_STUDIO]: () => m["reader.engine.origin.lmStudio"](),
  [ENGINE_ORIGIN.OLLAMA]: () => m["reader.engine.origin.ollama"](),
  [ENGINE_ORIGIN.CUSTOM]: () => m["reader.engine.origin.custom"](),
};

const UNAVAILABLE_TEXT: Partial<Record<EngineStatus, (name: string) => string>> = {
  [ENGINE_STATUS.CONNECTING]: (name) => m["reader.engine.connecting"]({ name }),
  [ENGINE_STATUS.OFFLINE]: (name) => m["reader.engine.offline"]({ name }),
};

const ONE_PAGE = 1;

function runningSummary(engine: ReaderEngine): string {
  if (engine.tier !== undefined) {
    const tier = TIER_LABEL[engine.tier]();
    return engine.device === undefined
      ? m["reader.engine.tierOnly"]({ tier })
      : m["reader.engine.tierOnDevice"]({ tier, device: DEVICE_LABEL[engine.device]() });
  }
  if (engine.origin !== undefined && engine.origin !== ENGINE_ORIGIN.SIDECAR) {
    return m["reader.engine.originModel"]({ origin: ORIGIN_LABEL[engine.origin](), model: engine.name });
  }
  if (engine.device !== undefined) {
    return m["reader.engine.modelOnDevice"]({ model: engine.name, device: DEVICE_LABEL[engine.device]() });
  }
  return m["reader.engine.ready"]({ name: engine.name });
}

export function engineSummary(engine: ReaderEngine): string {
  return UNAVAILABLE_TEXT[engine.status]?.(engine.name) ?? runningSummary(engine);
}

export function aheadSummary(ready: PageRange | undefined, currentPage: number): string | undefined {
  if (ready === undefined) {
    return undefined;
  }
  const count = ready.last - currentPage;
  return count === ONE_PAGE ? m["reader.engine.aheadOne"]() : m["reader.engine.aheadMany"]({ count });
}
