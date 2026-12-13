import {
  errorCodeOf,
  type DiscoveredServer,
  type EngineChoiceDto,
  type EngineOriginDto,
  type EngineStatusDto,
  type ErrorCode,
  type PromptStyleDto,
} from "../../shared/ipc";
import {
  ENGINE_SETUP_ERROR,
  ENGINE_SOURCE,
  LOCAL_SERVER_KIND,
  type DetectedServer,
  type EngineSelection,
  type EngineSetupError,
  type LocalServerKind,
  type ServerModelInUse,
} from "./types";

export const ENGINE_ORIGIN = {
  SIDECAR: "sidecar",
  LM_STUDIO: "lmStudio",
  OLLAMA: "ollama",
  CUSTOM: "custom",
} as const satisfies Record<string, EngineOriginDto>;

const PROMPT_STYLE = {
  HY_MT: "hyMt",
  GENERIC: "generic",
} as const satisfies Record<string, PromptStyleDto>;

const HY_MT_MODEL_PATTERN = /hy[-_]?mt/i;

const KIND_FOR_ORIGIN: Partial<Record<EngineOriginDto, LocalServerKind>> = {
  [ENGINE_ORIGIN.LM_STUDIO]: LOCAL_SERVER_KIND.LM_STUDIO,
  [ENGINE_ORIGIN.OLLAMA]: LOCAL_SERVER_KIND.OLLAMA,
  [ENGINE_ORIGIN.CUSTOM]: LOCAL_SERVER_KIND.CUSTOM,
};

const SETUP_ERROR_FOR: Partial<Record<ErrorCode, EngineSetupError>> = {
  engineUnreachable: ENGINE_SETUP_ERROR.SERVER_UNREACHABLE,
  engineNotAllowed: ENGINE_SETUP_ERROR.SERVER_UNREACHABLE,
  fileNotFound: ENGINE_SETUP_ERROR.FILE_NOT_FOUND,
};

export function toDetectedServer(server: DiscoveredServer): DetectedServer {
  return {
    id: server.baseUrl,
    kind: KIND_FOR_ORIGIN[server.origin] ?? LOCAL_SERVER_KIND.LM_STUDIO,
    host: server.baseUrl,
    reachable: true,
    models: server.models,
  };
}

function promptStyleFor(model: string): PromptStyleDto {
  return HY_MT_MODEL_PATTERN.test(model) ? PROMPT_STYLE.HY_MT : PROMPT_STYLE.GENERIC;
}

export function choiceFor(selection: EngineSelection, servers: readonly DiscoveredServer[]): EngineChoiceDto | null {
  if (selection.source === ENGINE_SOURCE.GGUF) {
    return {
      origin: ENGINE_ORIGIN.SIDECAR,
      baseUrl: null,
      model: null,
      ggufPath: selection.ggufPath,
      promptStyle: promptStyleFor(selection.ggufPath),
      targetLang: selection.targetLang,
    };
  }
  const server = servers.find((candidate) => candidate.baseUrl === selection.serverId);
  if (!server) {
    return null;
  }
  return {
    origin: server.origin,
    baseUrl: server.baseUrl,
    model: selection.model,
    ggufPath: null,
    promptStyle: promptStyleFor(selection.model),
    targetLang: selection.targetLang,
  };
}

export function setupErrorFor(error: unknown): EngineSetupError {
  const code = errorCodeOf(error);
  return (code && SETUP_ERROR_FOR[code]) ?? ENGINE_SETUP_ERROR.MODEL_LOAD_FAILED;
}

export function serverModelInUse(status: EngineStatusDto | null): ServerModelInUse | null {
  const kind = status?.origin ? KIND_FOR_ORIGIN[status.origin] : undefined;
  return kind && status?.model ? { kind, model: status.model } : null;
}
