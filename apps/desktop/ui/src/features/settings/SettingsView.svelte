<script lang="ts">
  import { onMount } from "svelte";
  import { events } from "../../shared/ipc";
  import AboutPanel from "./AboutPanel.svelte";
  import BackupPanel from "./BackupPanel.svelte";
  import OcrPanel from "./OcrPanel.svelte";
  import SettingsPage from "./SettingsPage.svelte";
  import { configLines } from "./config-file";
  import { originLabel } from "./engine-origin";
  import { tauriSettingsServices } from "./settings-services";
  import { SettingsState } from "./settings-state.svelte";
  import type { ReaderSettings } from "./types";

  interface Props {
    settings: ReaderSettings;
    targetLanguages: readonly string[];
    query?: string;
    onChange: (settings: ReaderSettings) => void;
  }

  let { settings, targetLanguages, query = "", onChange }: Props = $props();

  const state = new SettingsState(tauriSettingsServices);

  const origins = $derived(state.origins.map((option) => ({ value: option.value, label: originLabel(option) })));
  const lines = $derived(state.config ? configLines(state.config.text, state.changedLine) : []);

  onMount(() => {
    void state.load();
    const unlisten = events.configFileChanged.listen(() => void state.syncFromFile());
    return () => void unlisten.then((stop) => stop());
  });
</script>

{#if state.values && state.info && state.storage}
  <SettingsPage
    {settings}
    {targetLanguages}
    {query}
    values={state.values}
    info={state.info}
    storage={state.storage}
    configPath={state.config?.path ?? ""}
    configLines={lines}
    {origins}
    origin={state.origin}
    builtIn={state.builtIn}
    failedRow={state.failedRow}
    onReader={onChange}
    onAdvanced={(row, patch) => void state.update(row, patch)}
    onOrigin={(value) => void state.chooseOrigin(value, settings.targetLang)}
    onMoveDatabase={() => void state.moveDatabase()}
    onChangeModelsDir={() => void state.changeModelsDir()}
    onRestart={() => void state.restart()}
    onOpenConfig={() => void state.openConfigFile()}
  >
    {#snippet backup()}
      <BackupPanel />
    {/snippet}
    {#snippet ocr()}
      <OcrPanel />
    {/snippet}
    {#snippet about()}
      <AboutPanel />
    {/snippet}
  </SettingsPage>
{/if}
