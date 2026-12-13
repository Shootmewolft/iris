import { check } from "@tauri-apps/plugin-updater";
import { tauriUpdateServices } from "../settings/updater-adapter";
import { installsWhenPostponed, releaseNotes, type OfferedUpdate, type UpdateNoticeServices } from "./update-notice.svelte";

const POSTPONED_VERSION_KEY = "iris.update.postponed";

async function checkForUpdate(): Promise<OfferedUpdate | null> {
  const update = await check();
  if (!update) return null;
  const installsInBackground = installsWhenPostponed(navigator.userAgent);
  return {
    version: update.version,
    notes: releaseNotes(update.body),
    postponedBefore: !installsInBackground && localStorage.getItem(POSTPONED_VERSION_KEY) === update.version,
    install: async () => {
      localStorage.removeItem(POSTPONED_VERSION_KEY);
      await update.downloadAndInstall();
    },
    installLater: async () => {
      if (installsInBackground) {
        await update.downloadAndInstall();
      } else {
        localStorage.setItem(POSTPONED_VERSION_KEY, update.version);
      }
    },
  };
}

export const tauriUpdateNoticeServices: UpdateNoticeServices = {
  check: checkForUpdate,
  relaunch: tauriUpdateServices.relaunch,
};
