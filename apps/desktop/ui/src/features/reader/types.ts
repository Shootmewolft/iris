import type { EngineOriginDto, FailureDto, TierDto } from "../../shared/ipc";
import type { EngineDeviceDto } from "../../shared/ipc/bindings";
import { WICK_STATE, type WickState } from "../../shared/ui";
import type { TableGrid } from "./table-grid";

export const PARAGRAPH_STATE = WICK_STATE;
export type ParagraphState = WickState;

export const BLOCK_KIND = {
  TEXT: "text",
  HEADING: "heading",
  CODE: "code",
  TABLE: "table",
  FIGURE: "figure",
} as const;

export type BlockKind = (typeof BLOCK_KIND)[keyof typeof BLOCK_KIND];

export interface ReaderParagraph {
  readonly id: string;
  readonly kind: BlockKind;
  readonly state: ParagraphState;
  readonly sourceText: string;
  readonly translatedText?: string;
  readonly provenance?: ParagraphProvenance;
  readonly table?: ReaderTable;
  readonly figureAlt?: string;
  readonly failure?: ParagraphFailure;
  readonly editedAt?: number;
  readonly lowOcrConfidence?: number;
}

export const PARAGRAPH_FAILURE = {
  ENGINE_UNAVAILABLE: "engineUnavailable",
  TIMEOUT: "timeout",
  INVALID_OUTPUT: "invalidOutput",
  REJECTED: "rejected",
  STORAGE: "storage",
} as const satisfies Record<string, FailureDto>;

export type ParagraphFailure = (typeof PARAGRAPH_FAILURE)[keyof typeof PARAGRAPH_FAILURE];

export interface ReaderTable {
  readonly source: TableGrid;
  readonly translation?: TableGrid;
}

export interface ParagraphProvenance {
  readonly engine: string;
  readonly promptVersion: number;
  readonly durationMs: number;
}

export interface ReaderSection {
  readonly chapterLabel?: string;
  readonly title?: string;
  readonly currentPage: number;
  readonly pageCount: number;
}

export const ENGINE_STATUS = {
  READY: "ready",
  CONNECTING: "connecting",
  OFFLINE: "offline",
} as const;

export type EngineStatus = (typeof ENGINE_STATUS)[keyof typeof ENGINE_STATUS];

export const ENGINE_TIER = {
  BASIC: "basic",
  MEDIUM: "medium",
  HIGH: "high",
  MAX: "max",
} as const satisfies Record<string, TierDto>;

export type EngineTier = (typeof ENGINE_TIER)[keyof typeof ENGINE_TIER];

export const ENGINE_DEVICE = {
  GPU: "gpu",
  CPU: "cpu",
} as const satisfies Record<string, EngineDeviceDto>;

export type EngineDevice = (typeof ENGINE_DEVICE)[keyof typeof ENGINE_DEVICE];

export const ENGINE_ORIGIN = {
  SIDECAR: "sidecar",
  LM_STUDIO: "lmStudio",
  OLLAMA: "ollama",
  CUSTOM: "custom",
} as const satisfies Record<string, EngineOriginDto>;

export type EngineOrigin = (typeof ENGINE_ORIGIN)[keyof typeof ENGINE_ORIGIN];

export interface ReaderEngine {
  readonly status: EngineStatus;
  readonly name: string;
  readonly origin?: EngineOrigin;
  readonly tier?: EngineTier;
  readonly device?: EngineDevice;
  readonly basicFallback?: boolean;
}

export interface PageRange {
  readonly first: number;
  readonly last: number;
}

export interface ReaderChapter {
  readonly number: number;
  readonly title: string;
  readonly firstSection: number;
  readonly lastSection: number;
  readonly translated: boolean;
}
