import { check, type DownloadEvent as PluginDownloadEvent } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { DOWNLOAD_EVENT, type AvailableUpdate, type DownloadEvent, type UpdateServices } from "./updates.svelte";

const PLUGIN_EVENT = {
  STARTED: "Started",
  PROGRESS: "Progress",
  FINISHED: "Finished",
} as const;

function toDownloadEvent(event: PluginDownloadEvent): DownloadEvent {
  switch (event.event) {
    case PLUGIN_EVENT.STARTED:
      return { kind: DOWNLOAD_EVENT.STARTED, total: event.data.contentLength };
    case PLUGIN_EVENT.PROGRESS:
      return { kind: DOWNLOAD_EVENT.PROGRESS, bytes: event.data.chunkLength };
    default:
      return { kind: DOWNLOAD_EVENT.FINISHED };
  }
}

async function checkForUpdate(): Promise<AvailableUpdate | null> {
  const update = await check();
  if (!update) return null;
  return {
    version: update.version,
    downloadAndInstall: (onProgress) => update.downloadAndInstall((event) => onProgress(toDownloadEvent(event))),
  };
}

export const tauriUpdateServices: UpdateServices = {
  check: checkForUpdate,
  relaunch,
};
