<script lang="ts">
  import type { Snippet } from "svelte";
  import { m } from "../../shared/i18n";
  import type { AdvancedSettingsDto, SettingsInfoDto } from "../../shared/ipc";
  import type { SelectOption } from "../../shared/ui";
  import AdvancedSection from "./AdvancedSection.svelte";
  import ConfigAside from "./ConfigAside.svelte";
  import EngineSection from "./EngineSection.svelte";
  import LanguageSection from "./LanguageSection.svelte";
  import ReadingSection from "./ReadingSection.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import StorageSection from "./StorageSection.svelte";
  import TranslationSection from "./TranslationSection.svelte";
  import type { ConfigLine } from "./config-file";
  import { rowTexts } from "./settings-row-text";
  import { SETTING_ROW, type SettingRow } from "./settings-rows";
  import { SETTINGS_SECTION, shownRows, shownSections } from "./settings-sections";
  import type { StoragePaths } from "./settings-state.svelte";
  import type { ReaderSettings } from "./types";

  interface Props {
    settings: ReaderSettings;
    targetLanguages: readonly string[];
    query: string;
    values: AdvancedSettingsDto;
    info: SettingsInfoDto;
    storage: StoragePaths;
    configPath: string;
    configLines: readonly ConfigLine[];
    origins: readonly SelectOption[];
    origin: string | null;
    builtIn: boolean;
    failedRow: SettingRow | null;
    onReader: (settings: ReaderSettings) => void;
    onAdvanced: (row: SettingRow, patch: Partial<AdvancedSettingsDto>) => void;
    onOrigin: (value: string) => void;
    onMoveDatabase: () => void;
    onChangeModelsDir: () => void;
    onRestart: () => void;
    onOpenConfig: () => void;
    backup?: Snippet;
    ocr?: Snippet;
    about?: Snippet;
  }

  let {
    settings,
    targetLanguages,
    query,
    values,
    info,
    storage,
    configPath,
    configLines,
    origins,
    origin,
    builtIn,
    failedRow,
    onReader,
    onAdvanced,
    onOrigin,
    onMoveDatabase,
    onChangeModelsDir,
    onRestart,
    onOpenConfig,
    backup,
    ocr,
    about,
  }: Props = $props();

  const shown = $derived(shownRows(query, rowTexts));
  const sections = $derived(shownSections(shown));
</script>

<div class="mx-auto flex max-w-settings flex-wrap items-start gap-settings-gap px-7 py-10 font-ui text-ink">
  <div class="flex min-w-0 shrink grow-999 basis-settings-form flex-col gap-12">
    <header class="flex flex-col gap-4">
      <h1 class="font-book text-library-title font-medium tracking-library-title">{m["settings.title"]()}</h1>
      <p class="max-w-settings-form text-ui-lead text-muted">{m["settings.intro"]()}</p>
    </header>
    {#if sections.size === 0}
      <p role="status" class="text-muted">{m["settings.noResults"]()}</p>
    {/if}
    {#if sections.has(SETTINGS_SECTION.LANGUAGE)}
      <LanguageSection
        {shown}
        {settings}
        {targetLanguages}
        sourceLang={values.sourceLang}
        sourceFailed={failedRow === SETTING_ROW.SOURCE}
        {onReader}
        onSource={(sourceLang) => onAdvanced(SETTING_ROW.SOURCE, { sourceLang })}
      />
    {/if}
    {#if sections.has(SETTINGS_SECTION.READING)}
      <ReadingSection {shown} {settings} {onReader} />
    {/if}
    {#if sections.has(SETTINGS_SECTION.STORAGE)}
      <StorageSection
        {shown}
        databasePath={storage.databasePath}
        modelsDir={storage.modelsDir}
        pendingDatabase={info.pendingDatabase}
        pendingModelsDir={info.pendingModelsDir}
        {failedRow}
        imageCache={values.imageCache}
        onImageCache={(imageCache) => onAdvanced(SETTING_ROW.IMAGE_CACHE, { imageCache })}
        {onMoveDatabase}
        {onChangeModelsDir}
        {onRestart}
        {backup}
      />
    {/if}
    {#if sections.has(SETTINGS_SECTION.ENGINE)}
      <EngineSection {shown} {values} limits={info.limits} gpuBackend={info.gpuBackend} cudaAvailable={info.cudaAvailable} {origins} {origin} {builtIn} {failedRow} {onOrigin} onChange={onAdvanced} />
    {/if}
    {#if sections.has(SETTINGS_SECTION.TRANSLATION)}
      <TranslationSection {shown} {values} limits={info.limits} prompt={info.prompt} {failedRow} onChange={onAdvanced} />
    {/if}
    {#if sections.has(SETTINGS_SECTION.ADVANCED)}
      <AdvancedSection
        {shown}
        {values}
        limits={info.limits}
        tesseractAvailable={info.tesseractAvailable}
        {failedRow}
        onChange={onAdvanced}
        {ocr}
      />
    {/if}
    {#if sections.has(SETTINGS_SECTION.ABOUT)}
      <SettingsSection title={m["about.title"]()}>
        {@render about?.()}
      </SettingsSection>
    {/if}
  </div>
  <ConfigAside path={configPath} lines={configLines} onOpen={onOpenConfig} />
</div>
