import type {
  DownloadFailureDto,
  EngineOriginDto,
  EngineStatusDto,
  ModelDownloadProgressed,
  ModelDto,
  ModelFormatDto,
  ModelsOverviewDto,
  ModelStateDto,
  TierDto,
} from "../../shared/ipc";
import { MODEL_ACTION, MODEL_ROLE, MODEL_STATE, TIER, TIER_ORDER, type FlameTier, type ModelAction } from "./types";

export const ENGINE_HERO = {
  TIER: "tier",
  EXTERNAL: "external",
  NONE: "none",
} as const;

export const ENGINE_PLACE = {
  GPU: "gpu",
  CPU: "cpu",
} as const satisfies Record<string, NonNullable<EngineStatusDto["device"]>>;

export type EnginePlace =
  | { readonly kind: typeof ENGINE_PLACE.GPU; readonly vramBytes: number }
  | { readonly kind: typeof ENGINE_PLACE.CPU };

export type EngineHero =
  | { readonly kind: typeof ENGINE_HERO.TIER; readonly tier: TierDto; readonly name: string; readonly place: EnginePlace }
  | { readonly kind: typeof ENGINE_HERO.EXTERNAL; readonly origin: EngineOriginDto; readonly model: string }
  | { readonly kind: typeof ENGINE_HERO.NONE };

export interface DownloadFailureNotice {
  readonly modelId: string;
  readonly reason: DownloadFailureDto | null;
}

export interface DiskFullDetails {
  readonly downloadedBytes: number;
  readonly totalBytes: number;
  readonly fraction: number;
  readonly bytesToFree: number | null;
}

const GPU_FORMAT = "gguf" as const satisfies ModelFormatDto;
const NOT_CONFIGURED_PHASE = "notConfigured" as const satisfies EngineStatusDto["phase"];
const QUANT_TAG_PATTERN = /^(.*\S)\s+(q\d\w*)$/i;

export function splitQuant(displayName: string): { readonly name: string; readonly quant: string | null } {
  const match = QUANT_TAG_PATTERN.exec(displayName.trim());
  return match ? { name: match[1]!, quant: match[2]!.toLowerCase() } : { name: displayName, quant: null };
}

export function matchesQuery(model: ModelDto, query: string): boolean {
  const needle = query.trim().toLocaleLowerCase();
  return needle === "" || model.displayName.toLocaleLowerCase().includes(needle);
}

export function downloadedModels(models: readonly ModelDto[], query: string): ModelDto[] {
  return models.filter((model) => isInstalled(model) && matchesQuery(model, query));
}

export function catalogModels(models: readonly ModelDto[], query: string): ModelDto[] {
  return models.filter((model) => !isInstalled(model) && matchesQuery(model, query));
}

function placeOf(model: ModelDto, overview: ModelsOverviewDto, status: EngineStatusDto | null): EnginePlace {
  const vramBytes = overview.hardware.vramBytes;
  const onGpu = status?.device ? status.device === ENGINE_PLACE.GPU : model.format === GPU_FORMAT;
  return onGpu && vramBytes !== null ? { kind: ENGINE_PLACE.GPU, vramBytes } : { kind: ENGINE_PLACE.CPU };
}

export function engineHero(overview: ModelsOverviewDto, status: EngineStatusDto | null): EngineHero {
  const active = overview.models.find((model) => model.active);
  if (active) {
    return { kind: ENGINE_HERO.TIER, tier: active.tier, name: active.displayName, place: placeOf(active, overview, status) };
  }
  if (status && status.phase !== NOT_CONFIGURED_PHASE && status.origin !== null && status.model !== null) {
    return { kind: ENGINE_HERO.EXTERNAL, origin: status.origin, model: status.model };
  }
  return { kind: ENGINE_HERO.NONE };
}

export function diskFullDetails(model: ModelDto, freeDiskBytes: number | null): DiskFullDetails {
  const downloadedBytes = bytesOf(model.state);
  const remaining = model.sizeBytes - downloadedBytes;
  return {
    downloadedBytes,
    totalBytes: model.sizeBytes,
    fraction: model.sizeBytes > 0 ? downloadedBytes / model.sizeBytes : 0,
    bytesToFree: freeDiskBytes === null ? null : Math.max(remaining - freeDiskBytes, 0),
  };
}

export function flameTiers(overview: ModelsOverviewDto): FlameTier[] {
  return TIER_ORDER.map((tier) => ({
    tier,
    fits: overview.fittingTiers.includes(tier),
    recommended: overview.recommendedTier === tier,
  }));
}

export function withState(overview: ModelsOverviewDto, modelId: string, state: ModelStateDto): ModelsOverviewDto {
  return {
    ...overview,
    models: overview.models.map((model) => (model.id === modelId ? { ...model, state } : model)),
  };
}

export function withProgress(overview: ModelsOverviewDto, progress: ModelDownloadProgressed): ModelsOverviewDto {
  return withState(overview, progress.modelId, {
    kind: MODEL_STATE.DOWNLOADING,
    downloadedBytes: progress.downloadedBytes,
    totalBytes: progress.totalBytes,
  });
}

export function withDownloadStarted(overview: ModelsOverviewDto, modelId: string): ModelsOverviewDto {
  const model = overview.models.find((candidate) => candidate.id === modelId);
  if (!model) {
    return overview;
  }
  return withState(overview, modelId, {
    kind: MODEL_STATE.DOWNLOADING,
    downloadedBytes: bytesOf(model.state),
    totalBytes: model.sizeBytes,
  });
}

export function withFailure(overview: ModelsOverviewDto, modelId: string): ModelsOverviewDto {
  const model = overview.models.find((candidate) => candidate.id === modelId);
  const downloadedBytes = model ? bytesOf(model.state) : 0;
  const state: ModelStateDto =
    downloadedBytes > 0 ? { kind: MODEL_STATE.PARTIAL, downloadedBytes } : { kind: MODEL_STATE.AVAILABLE };
  return withState(overview, modelId, state);
}

function bytesOf(state: ModelStateDto): number {
  switch (state.kind) {
    case MODEL_STATE.PARTIAL:
    case MODEL_STATE.DOWNLOADING:
      return state.downloadedBytes;
    default:
      return 0;
  }
}

export function downloadedFraction(state: ModelStateDto, sizeBytes: number): number | null {
  switch (state.kind) {
    case MODEL_STATE.DOWNLOADING:
      return state.totalBytes > 0 ? state.downloadedBytes / state.totalBytes : 0;
    case MODEL_STATE.PARTIAL:
      return sizeBytes > 0 ? state.downloadedBytes / sizeBytes : 0;
    default:
      return null;
  }
}

export function modelActions(model: ModelDto): ModelAction[] {
  switch (model.state.kind) {
    case MODEL_STATE.AVAILABLE:
      return [MODEL_ACTION.DOWNLOAD];
    case MODEL_STATE.PARTIAL:
      return [MODEL_ACTION.RESUME, MODEL_ACTION.REMOVE];
    case MODEL_STATE.DOWNLOADING:
      return [MODEL_ACTION.CANCEL];
    case MODEL_STATE.INSTALLED:
      return model.preferred || !model.supportsPair ? [MODEL_ACTION.REMOVE] : [MODEL_ACTION.PREFER, MODEL_ACTION.REMOVE];
  }
}

export function primaryModelFor(models: readonly ModelDto[], tier: TierDto): ModelDto | undefined {
  const usable = models.filter((model) => model.tier === tier && model.supportsPair);
  return usable.find((model) => model.role === MODEL_ROLE.PRIMARY) ?? usable[0];
}

export function isInstalled(model: ModelDto): boolean {
  return model.state.kind === MODEL_STATE.INSTALLED;
}

export function downloadPlan(models: readonly ModelDto[], chosenId: string): string[] {
  const basic = primaryModelFor(models, TIER.BASIC);
  const chosen = models.find((model) => model.id === chosenId);
  const plan = [basic, chosen].filter((model): model is ModelDto => model !== undefined && !isInstalled(model));
  return [...new Set(plan.map((model) => model.id))];
}
