import type { EnginePhaseDto, EngineStatusDto } from "../shared/ipc";
import { ENGINE_STATUS, type EngineStatus, type ReaderEngine } from "../features/reader";

export const ENGINE_PHASE = {
  NOT_CONFIGURED: "notConfigured",
  STARTING: "starting",
  READY: "ready",
  FAILED: "failed",
} as const satisfies Record<string, EnginePhaseDto>;

const READER_STATUS_FOR: Record<EnginePhaseDto, EngineStatus> = {
  [ENGINE_PHASE.NOT_CONFIGURED]: ENGINE_STATUS.OFFLINE,
  [ENGINE_PHASE.STARTING]: ENGINE_STATUS.CONNECTING,
  [ENGINE_PHASE.READY]: ENGINE_STATUS.READY,
  [ENGINE_PHASE.FAILED]: ENGINE_STATUS.OFFLINE,
};

export const TARGET_LANGUAGES: readonly string[] = ["es", "en", "fr", "de", "pt", "it"];

export function readerEngine(status: EngineStatusDto | null): ReaderEngine {
  if (!status) {
    return { status: ENGINE_STATUS.OFFLINE, name: "" };
  }
  return {
    status: READER_STATUS_FOR[status.phase],
    name: status.model ?? "",
    ...(status.origin ? { origin: status.origin } : {}),
    ...(status.tier ? { tier: status.tier } : {}),
    ...(status.device ? { device: status.device } : {}),
    ...(status.basicFallback ? { basicFallback: true } : {}),
  };
}

export function needsSetup(status: EngineStatusDto): boolean {
  return status.phase === ENGINE_PHASE.NOT_CONFIGURED;
}
