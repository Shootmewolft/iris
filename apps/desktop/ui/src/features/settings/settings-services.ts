import { relaunch } from "@tauri-apps/plugin-process";
import { commands, pickFolder } from "../../shared/ipc";
import type { SettingsServices } from "./settings-state.svelte";

export const tauriSettingsServices: SettingsServices = {
  advanced: () => commands.settingsAdvancedGet(),
  saveAdvanced: (next) => commands.settingsAdvancedSet(next),
  info: () => commands.settingsInfo(),
  storage: async () => {
    const info = await commands.storageInfo();
    return { databasePath: info.databasePath, modelsDir: info.modelsDir };
  },
  configFile: () => commands.configFile(),
  openConfigFile: async () => {
    await commands.configFileOpen();
  },
  chooseFolder: pickFolder,
  moveDatabase: async (folder) => {
    await commands.storageMoveDatabase(folder);
  },
  setModelsDir: async (folder) => {
    await commands.storageSetModelsDir(folder);
  },
  restart: relaunch,
  engines: async () => {
    const [overview, status] = await Promise.all([commands.modelsOverview(), commands.engineStatus()]);
    return { models: overview.models, activeModel: overview.activeModel, status };
  },
  servers: () => commands.engineDiscover(),
  useCatalogModel: async (modelId) => {
    await commands.modelSetPreferred(modelId);
  },
  useServer: async (choice) => {
    await commands.engineConfigure(choice);
  },
};
