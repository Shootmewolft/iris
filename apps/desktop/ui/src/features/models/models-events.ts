import type { UnlistenFn } from "@tauri-apps/api/event";
import { events, type ModelDownloadFailed, type ModelDownloadProgressed } from "../../shared/ipc";

export interface ModelEventHandlers {
  readonly onProgress: (progress: ModelDownloadProgressed) => void;
  readonly onInstalled: (modelId: string) => void;
  readonly onFailed: (failure: ModelDownloadFailed) => void;
  readonly onCancelled: (modelId: string) => void;
}

export async function listenToModelEvents(handlers: ModelEventHandlers): Promise<UnlistenFn> {
  const unlisteners = await Promise.all([
    events.modelDownloadProgressed.listen(({ payload }) => handlers.onProgress(payload)),
    events.modelInstalled.listen(({ payload }) => handlers.onInstalled(payload.modelId)),
    events.modelDownloadFailed.listen(({ payload }) => handlers.onFailed(payload)),
    events.modelDownloadCancelled.listen(({ payload }) => handlers.onCancelled(payload.modelId)),
  ]);
  return () => unlisteners.forEach((unlisten) => unlisten());
}
