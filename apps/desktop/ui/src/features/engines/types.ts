export const LOCAL_SERVER_KIND = {
  LM_STUDIO: "lm-studio",
  OLLAMA: "ollama",
  CUSTOM: "custom",
} as const;

export type LocalServerKind = (typeof LOCAL_SERVER_KIND)[keyof typeof LOCAL_SERVER_KIND];

export interface DetectedServer {
  readonly id: string;
  readonly kind: LocalServerKind;
  readonly host: string;
  readonly reachable: boolean;
  readonly models: readonly string[];
}

export const ENGINE_SOURCE = {
  SERVER: "server",
  GGUF: "gguf",
} as const;

export type EngineSource = (typeof ENGINE_SOURCE)[keyof typeof ENGINE_SOURCE];

export type EngineSelection =
  | {
      readonly source: typeof ENGINE_SOURCE.SERVER;
      readonly serverId: string;
      readonly model: string;
      readonly targetLang: string;
    }
  | {
      readonly source: typeof ENGINE_SOURCE.GGUF;
      readonly ggufPath: string;
      readonly targetLang: string;
    };

export const ENGINE_SETUP_ERROR = {
  SERVER_UNREACHABLE: "server-unreachable",
  MODEL_LOAD_FAILED: "model-load-failed",
  FILE_NOT_FOUND: "file-not-found",
} as const;

export type EngineSetupError = (typeof ENGINE_SETUP_ERROR)[keyof typeof ENGINE_SETUP_ERROR];

export const SERVER_AVAILABILITY = {
  REACHABLE: "reachable",
  UNREACHABLE: "unreachable",
} as const;

export type ServerAvailability = (typeof SERVER_AVAILABILITY)[keyof typeof SERVER_AVAILABILITY];

export interface ServerModelInUse {
  readonly kind: LocalServerKind;
  readonly model: string;
}
