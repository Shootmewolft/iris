import { m } from "../../shared/i18n";
import { ENGINE_SETUP_ERROR, LOCAL_SERVER_KIND, type EngineSetupError, type LocalServerKind } from "./types";

export const SERVER_NAME: Record<LocalServerKind, () => string> = {
  [LOCAL_SERVER_KIND.LM_STUDIO]: () => m["engines.server.lmStudio"](),
  [LOCAL_SERVER_KIND.OLLAMA]: () => m["engines.server.ollama"](),
  [LOCAL_SERVER_KIND.CUSTOM]: () => m["engines.server.custom"](),
};

export const USE_MODEL_LABEL: Record<LocalServerKind, () => string> = {
  [LOCAL_SERVER_KIND.LM_STUDIO]: () => m["engines.servers.useModel"]({ server: SERVER_NAME[LOCAL_SERVER_KIND.LM_STUDIO]() }),
  [LOCAL_SERVER_KIND.OLLAMA]: () => m["engines.servers.useModel"]({ server: SERVER_NAME[LOCAL_SERVER_KIND.OLLAMA]() }),
  [LOCAL_SERVER_KIND.CUSTOM]: () => m["engines.servers.useCustomModel"](),
};

export const SETUP_ERROR_TEXT: Record<EngineSetupError, { readonly title: () => string; readonly body: () => string }> = {
  [ENGINE_SETUP_ERROR.SERVER_UNREACHABLE]: {
    title: () => m["engines.error.serverUnreachable.title"](),
    body: () => m["engines.error.serverUnreachable.body"](),
  },
  [ENGINE_SETUP_ERROR.MODEL_LOAD_FAILED]: {
    title: () => m["engines.error.modelLoadFailed.title"](),
    body: () => m["engines.error.modelLoadFailed.body"](),
  },
  [ENGINE_SETUP_ERROR.FILE_NOT_FOUND]: {
    title: () => m["engines.error.fileNotFound.title"](),
    body: () => m["engines.error.fileNotFound.body"](),
  },
};
