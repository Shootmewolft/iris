import type { AdvancedSettingsDto, ConfigFileDto, EngineStatusDto, ModelDto, SettingsInfoDto, DiscoveredServer, EngineChoiceDto } from "../../shared/ipc";
import { changedLineIndex } from "./config-file";
import { type OriginOption, ORIGIN_KIND, currentOrigin, originOptions, runsBuiltIn, serverChoice } from "./engine-origin";
import { SETTING_ROW, type SettingRow } from "./settings-rows";

export interface StoragePaths {
  readonly databasePath: string;
  readonly modelsDir: string;
}

export interface EngineSnapshot {
  readonly models: readonly ModelDto[];
  readonly activeModel: string | null;
  readonly status: EngineStatusDto | null;
}

export interface SettingsServices {
  advanced(): Promise<AdvancedSettingsDto>;
  saveAdvanced(next: AdvancedSettingsDto): Promise<AdvancedSettingsDto>;
  info(): Promise<SettingsInfoDto>;
  storage(): Promise<StoragePaths>;
  configFile(): Promise<ConfigFileDto>;
  openConfigFile(): Promise<void>;
  chooseFolder(): Promise<string | null>;
  moveDatabase(folder: string): Promise<void>;
  setModelsDir(folder: string): Promise<void>;
  restart(): Promise<void>;
  engines(): Promise<EngineSnapshot>;
  servers(): Promise<readonly DiscoveredServer[]>;
  useCatalogModel(modelId: string): Promise<void>;
  useServer(choice: EngineChoiceDto): Promise<void>;
}

export class SettingsState {
  values = $state<AdvancedSettingsDto | null>(null);
  info = $state<SettingsInfoDto | null>(null);
  storage = $state<StoragePaths | null>(null);
  config = $state<ConfigFileDto | null>(null);
  changedLine = $state<number | null>(null);
  changedRow = $state<SettingRow | null>(null);
  failedRow = $state<SettingRow | null>(null);
  origins = $state<readonly OriginOption[]>([]);
  origin = $state<string | null>(null);
  builtIn = $state(true);
  #models: readonly ModelDto[] = [];
  #servers: readonly DiscoveredServer[] = [];
  readonly #services: SettingsServices;

  constructor(services: SettingsServices) {
    this.#services = services;
  }

  get restartNeeded(): boolean {
    return Boolean(this.info?.pendingDatabase || this.info?.pendingModelsDir);
  }

  async load(): Promise<void> {
    const [values, info, storage, config] = await Promise.all([
      this.#services.advanced(),
      this.#services.info(),
      this.#services.storage(),
      this.#services.configFile(),
    ]);
    this.values = values;
    this.info = info;
    this.storage = storage;
    this.config = config;
    await this.refreshEngines();
    this.#servers = await this.#services.servers().catch(() => []);
    await this.refreshEngines();
  }

  async syncFromFile(): Promise<void> {
    const [values, info] = await Promise.all([this.#services.advanced(), this.#services.info()]);
    this.values = values;
    this.info = info;
    await this.refreshConfig();
  }

  async refreshEngines(): Promise<void> {
    const snapshot = await this.#services.engines();
    this.#models = snapshot.models;
    this.origins = originOptions(this.#models, this.#servers);
    this.origin = currentOrigin(this.origins, snapshot.activeModel, snapshot.status);
    this.builtIn = runsBuiltIn(snapshot.activeModel, snapshot.status);
  }

  async update(row: SettingRow, patch: Partial<AdvancedSettingsDto>): Promise<void> {
    if (!this.values) return;
    try {
      this.values = await this.#services.saveAdvanced({ ...this.values, ...patch });
      this.changedRow = row;
      this.failedRow = null;
      this.info = await this.#services.info();
    } catch {
      this.failedRow = row;
    }
    await this.refreshConfig();
  }

  markChanged(row: SettingRow): void {
    this.changedRow = row;
    this.failedRow = null;
  }

  async refreshConfig(): Promise<void> {
    const previous = this.config?.text ?? null;
    const next = await this.#services.configFile();
    this.changedLine = changedLineIndex(previous, next.text) ?? this.changedLine;
    this.config = next;
  }

  async chooseOrigin(value: string, targetLang: string): Promise<void> {
    const option = this.origins.find((candidate) => candidate.value === value);
    if (!option) return;
    try {
      if (option.choice.kind === ORIGIN_KIND.CATALOG) {
        await this.#services.useCatalogModel(option.choice.model.id);
      } else {
        const choice = serverChoice(option, targetLang);
        if (!choice) return;
        await this.#services.useServer(choice);
      }
      this.changedRow = null;
      this.failedRow = null;
    } catch {
      this.failedRow = SETTING_ROW.ORIGIN;
    }
    await this.refreshEngines();
    await this.refreshConfig();
  }

  async moveDatabase(): Promise<void> {
    await this.#relocate(SETTING_ROW.DATABASE, (folder) => this.#services.moveDatabase(folder));
  }

  async changeModelsDir(): Promise<void> {
    await this.#relocate(SETTING_ROW.MODELS_DIR, (folder) => this.#services.setModelsDir(folder));
  }

  async restart(): Promise<void> {
    await this.#services.restart();
  }

  async openConfigFile(): Promise<void> {
    await this.#services.openConfigFile();
  }

  async #relocate(row: SettingRow, apply: (folder: string) => Promise<void>): Promise<void> {
    const folder = await this.#services.chooseFolder();
    if (!folder) return;
    try {
      await apply(folder);
      this.failedRow = null;
      this.changedRow = row;
      this.info = await this.#services.info();
    } catch {
      this.failedRow = row;
    }
    await this.refreshConfig();
  }
}
