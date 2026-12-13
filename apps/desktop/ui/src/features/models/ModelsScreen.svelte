<script lang="ts">
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { onDestroy, onMount } from "svelte";
  import { m } from "../../shared/i18n";
  import { relaunch } from "@tauri-apps/plugin-process";
  import { ERROR_CODE, commands, errorCodeOf, events, pickFolder, type EngineStatusDto, type ModelsOverviewDto } from "../../shared/ipc";
  import { LocalServersPanel, serverModelInUse } from "../engines";
  import ModelsView from "./ModelsView.svelte";
  import { listenToModelEvents } from "./models-events";
  import { withDownloadStarted, withFailure, withProgress, type DownloadFailureNotice } from "./models-mapping";
  import { MODEL_ACTION, type ModelAction } from "./types";

  interface Props {
    query: string;
  }

  let { query }: Props = $props();

  let overview = $state<ModelsOverviewDto | null>(null);
  let status = $state<EngineStatusDto | null>(null);
  let failure = $state<DownloadFailureNotice | null>(null);
  let modelsFolder = $state<string | null>(null);
  let rescanning = $state(false);
  let unlistenModels: UnlistenFn | undefined;
  let unlistenStatus: UnlistenFn | undefined;

  async function reload() {
    overview = await commands.modelsOverview();
  }

  async function refreshAll() {
    const [nextOverview, nextStatus] = await Promise.all([commands.modelsOverview(), commands.engineStatus()]);
    overview = nextOverview;
    status = nextStatus;
  }

  async function chooseModelsFolder() {
    const folder = await pickFolder();
    if (folder === null) {
      return;
    }
    await commands.storageSetModelsDir(folder);
    await relaunch();
  }

  async function rescanHardware() {
    rescanning = true;
    try {
      await refreshAll();
    } finally {
      rescanning = false;
    }
  }

  onMount(async () => {
    unlistenModels = await listenToModelEvents({
      onProgress: (progress) => {
        if (overview) {
          overview = withProgress(overview, progress);
        }
      },
      onInstalled: () => void reload(),
      onFailed: ({ modelId, reason }) => {
        failure = { modelId, reason };
        if (overview) {
          overview = withFailure(overview, modelId);
        }
        void reload();
      },
      onCancelled: (modelId) => {
        if (overview) {
          overview = withFailure(overview, modelId);
        }
      },
    });
    unlistenStatus = await events.engineStatusChanged.listen(({ payload }) => {
      status = payload.status;
    });
    await refreshAll();
    modelsFolder = await commands.storageInfo().then(
      (info) => info.modelsDir,
      () => null,
    );
  });

  onDestroy(() => {
    unlistenModels?.();
    unlistenStatus?.();
  });

  async function run(modelId: string, action: ModelAction) {
    failure = null;
    try {
      switch (action) {
        case MODEL_ACTION.DOWNLOAD:
        case MODEL_ACTION.RESUME:
          if (overview) {
            overview = withDownloadStarted(overview, modelId);
          }
          await commands.modelDownload(modelId);
          return;
        case MODEL_ACTION.CANCEL:
          await commands.modelCancel(modelId);
          return;
        case MODEL_ACTION.REMOVE:
          await commands.modelRemove(modelId);
          break;
        case MODEL_ACTION.PREFER:
          status = await commands.modelSetPreferred(modelId);
          break;
      }
      await reload();
    } catch (error) {
      if (errorCodeOf(error) !== ERROR_CODE.MODEL_BUSY) {
        failure = { modelId, reason: null };
      }
      await reload();
    }
  }
</script>

{#if overview}
  <ModelsView
    {overview}
    {status}
    {query}
    {failure}
    {modelsFolder}
    {rescanning}
    onAction={(modelId, action) => void run(modelId, action)}
    onRescanHardware={() => void rescanHardware()}
    onChooseModelsFolder={() => void chooseModelsFolder()}
  >
    <section class="flex flex-col gap-4">
      <h2 class="m-0 font-book text-entry-title font-medium">{m["engines.servers.title"]()}</h2>
      <LocalServersPanel targetLang={overview.targetLang} inUse={serverModelInUse(status)} onConfigured={() => void refreshAll()} />
    </section>
  </ModelsView>
{:else}
  <p class="p-8 font-ui text-muted" aria-live="polite">{m["models.loading"]()}</p>
{/if}
