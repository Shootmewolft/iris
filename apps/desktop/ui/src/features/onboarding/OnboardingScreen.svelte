<script lang="ts">
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { onDestroy, onMount } from "svelte";
  import { baseLocale, extractLocaleFromNavigator, getLocale, languageName, locales, m } from "../../shared/i18n";
  import { PROJECT_LINK } from "../settings";
  import { commands, pickDocument, type DocumentDto, type ModelDto, type ModelsOverviewDto, type TierDto } from "../../shared/ipc";
  import { THEME_PREFERENCE, themeState, type TextSize, type Theme } from "../../shared/theme";
  import { UI_LANGUAGE_SYSTEM, type ReaderSettings } from "../settings";
  import {
    MODEL_STATE,
    TIER,
    TIER_TITLE,
    downloadPlan,
    isInstalled,
    listenToModelEvents,
    withDownloadStarted,
    withFailure,
    withProgress,
  } from "../models";
  import DocumentStep from "./DocumentStep.svelte";
  import StorageStep from "./StorageStep.svelte";
  import TierStep from "./TierStep.svelte";
  import WelcomeStep from "./WelcomeStep.svelte";
  import { estimateDownload, type DownloadSample } from "./download-eta";
  import { bytesToDownload, defaultTier, nextStep, previousStep, readsOnBasicMeanwhile, stepNumber, tierChoices } from "./onboarding-flow";
  import { autonym, capitalize } from "./onboarding-text";
  import {
    ONBOARDING_STEP,
    type FirstDocument,
    type FirstStepDownload,
    type OnboardingStep,
    type StorageKind,
    type StorageLocations,
  } from "./types";

  interface Props {
    settings: ReaderSettings;
    targetLanguages: readonly string[];
    onSettingsChange: (settings: ReaderSettings) => Promise<void>;
    onConnectExternal: () => void;
    onFinish: (document: FirstDocument | null) => void;
    onChangeStorage?: (kind: StorageKind) => Promise<void>;
  }

  let { settings, targetLanguages, onSettingsChange, onConnectExternal, onFinish, onChangeStorage }: Props = $props();

  const DROP_EVENT = { DROP: "drop" } as const;

  let step = $state<OnboardingStep>(ONBOARDING_STEP.WELCOME);
  let overview = $state<ModelsOverviewDto | null>(null);
  let storage = $state<StorageLocations | null>(null);
  let selectedTier = $state<TierDto>(TIER.BASIC);
  let chosenId = $state<string | null>(null);
  let plan = $state<string[]>([]);
  let started = $state<string[]>([]);
  let failed = $state(false);
  let openFailed = $state(false);
  let opening = $state(false);
  let firstSample = $state<DownloadSample | null>(null);
  let latestSample = $state<DownloadSample | null>(null);
  let unlistenModels: UnlistenFn | undefined;
  let unlistenDrops: UnlistenFn | undefined;

  const systemLocale = extractLocaleFromNavigator() ?? baseLocale;
  const uiLanguageOptions = $derived([
    { value: UI_LANGUAGE_SYSTEM, label: m["onboarding.welcome.systemLanguage"]({ language: autonym(systemLocale) }) },
    ...locales.map((code) => ({ value: code, label: autonym(code) })),
  ]);
  const targetOptions = $derived(targetLanguages.map((code) => ({ value: code, label: capitalize(languageName(code), getLocale()) })));
  const models = $derived(overview?.models ?? []);
  const choices = $derived(overview ? tierChoices(overview) : []);
  const chosen = $derived(models.find((model) => model.id === chosenId));
  const selectedModelId = $derived(chosenId ?? choices.find((choice) => choice.tier === selectedTier)?.model?.id ?? "");
  const basicMeanwhile = $derived(readsOnBasicMeanwhile(models, selectedModelId));
  const neededBytes = $derived(bytesToDownload(models, plan));
  const freeBytes = $derived(storage?.freeBytes ?? overview?.hardware.freeDiskBytes ?? null);
  const enoughSpace = $derived(freeBytes === null || freeBytes >= neededBytes);
  const appliedTheme = $derived<Theme>(settings.theme === THEME_PREFERENCE.SYSTEM ? themeState.current : settings.theme);
  const firstDownload = $derived(chosen ? downloadOf(chosen) : null);

  function downloadedBytesOf(model: ModelDto): number {
    switch (model.state.kind) {
      case MODEL_STATE.DOWNLOADING:
      case MODEL_STATE.PARTIAL:
        return model.state.downloadedBytes;
      case MODEL_STATE.INSTALLED:
        return model.sizeBytes;
      case MODEL_STATE.AVAILABLE:
        return 0;
    }
  }

  function downloadOf(model: ModelDto): FirstStepDownload | null {
    if (isInstalled(model) || !started.includes(model.id)) {
      return null;
    }
    const downloadedBytes = downloadedBytesOf(model);
    const latest = latestSample ?? { at: 0, bytes: downloadedBytes };
    return {
      tierTitle: TIER_TITLE[model.tier](),
      downloadedBytes,
      totalBytes: model.sizeBytes,
      estimate: estimateDownload(firstSample ?? latest, latest, model.sizeBytes),
    };
  }

  async function reload() {
    overview = await commands.modelsOverview();
  }

  async function reloadStorage() {
    storage = await commands.storageInfo();
  }

  function trackProgress(modelId: string, downloadedBytes: number) {
    if (modelId !== chosenId) {
      return;
    }
    const sample = { at: Date.now(), bytes: downloadedBytes };
    firstSample = firstSample ?? sample;
    latestSample = sample;
  }

  onMount(async () => {
    unlistenModels = await listenToModelEvents({
      onProgress: (progress) => {
        trackProgress(progress.modelId, progress.downloadedBytes);
        if (overview) {
          overview = withProgress(overview, progress);
        }
      },
      onInstalled: () => void reload(),
      onFailed: ({ modelId }) => {
        failed = true;
        if (overview) {
          overview = withFailure(overview, modelId);
        }
      },
      onCancelled: (modelId) => {
        if (overview) {
          overview = withFailure(overview, modelId);
        }
      },
    });
    unlistenDrops = await getCurrentWebview().onDragDropEvent(({ payload }) => {
      const [path] = payload.type === DROP_EVENT.DROP ? payload.paths : [];
      if (path !== undefined && step === ONBOARDING_STEP.DOCUMENT) {
        void openWith(() => commands.documentOpen(path, null));
      }
    });
    await reload();
  });

  onDestroy(() => {
    unlistenModels?.();
    unlistenDrops?.();
  });

  async function start() {
    await reload();
    if (overview) {
      selectedTier = defaultTier(overview);
    }
    step = nextStep(step);
  }

  async function confirm(modelId: string) {
    if (!overview) {
      return;
    }
    chosenId = modelId;
    plan = downloadPlan(overview.models, modelId);
    await commands.modelSetPreferred(modelId);
    await reloadStorage().catch(() => undefined);
    step = nextStep(step);
  }

  async function startDownloads() {
    await Promise.all(started.filter((id) => !plan.includes(id)).map((id) => commands.modelCancel(id)));
    failed = false;
    firstSample = null;
    latestSample = null;
    started = [...plan];
    for (const id of plan) {
      if (overview) {
        overview = withDownloadStarted(overview, id);
      }
      await commands.modelDownload(id).catch(() => undefined);
    }
  }

  async function continueToDocument() {
    await startDownloads();
    step = nextStep(step);
  }

  async function changeStorage(kind: StorageKind) {
    if (!onChangeStorage) {
      return;
    }
    await onChangeStorage(kind);
    await reloadStorage();
  }

  function changeTheme(theme: Theme) {
    void onSettingsChange({ ...settings, theme });
  }

  function changeTextSize(textSize: TextSize) {
    void onSettingsChange({ ...settings, textSize });
  }

  async function finish(document: FirstDocument | null) {
    await commands.onboardingComplete();
    onFinish(document);
  }

  async function connectExternal() {
    await commands.onboardingComplete();
    onConnectExternal();
  }

  async function openWith(open: () => Promise<DocumentDto>) {
    opening = true;
    try {
      const opened = await open();
      openFailed = false;
      await finish({ documentId: opened.id, section: opened.lastSection });
    } catch {
      openFailed = true;
    } finally {
      opening = false;
    }
  }

  async function chooseFile() {
    const path = await pickDocument();
    if (path !== null) {
      await openWith(() => commands.documentOpen(path, null));
    }
  }
</script>

{#if step === ONBOARDING_STEP.WELCOME}
  <WelcomeStep
    step={stepNumber(step)}
    uiLanguage={settings.uiLanguage}
    {uiLanguageOptions}
    targetLang={settings.targetLang}
    {targetOptions}
    onUiLanguageChange={(uiLanguage) => void onSettingsChange({ ...settings, uiLanguage })}
    onTargetChange={(targetLang) => void onSettingsChange({ ...settings, targetLang })}
    onStart={() => void start()}
    onSkip={() => void finish(null)}
    onStar={() => void commands.projectLinkOpen(PROJECT_LINK.REPOSITORY)}
  />
{:else if step === ONBOARDING_STEP.TIER && overview}
  <TierStep
    step={stepNumber(step)}
    hardware={overview.hardware}
    {choices}
    selected={selectedTier}
    {basicMeanwhile}
    onSelect={(tier) => (selectedTier = tier)}
    onConfirm={(modelId) => void confirm(modelId)}
    onConnectExternal={() => void connectExternal()}
  />
{:else if step === ONBOARDING_STEP.STORAGE}
  <StorageStep
    step={stepNumber(step)}
    {storage}
    {neededBytes}
    tierTitle={chosen ? TIER_TITLE[chosen.tier]() : TIER_TITLE[selectedTier]()}
    {enoughSpace}
    theme={appliedTheme}
    textSize={settings.textSize}
    onThemeChange={changeTheme}
    onTextSizeChange={changeTextSize}
    onChangeStorage={onChangeStorage ? (kind) => void changeStorage(kind) : undefined}
    onBack={() => (step = previousStep(step))}
    onContinue={() => void continueToDocument()}
  />
{:else if step === ONBOARDING_STEP.DOCUMENT}
  <DocumentStep
    step={stepNumber(step)}
    download={firstDownload}
    downloadFailed={failed}
    {basicMeanwhile}
    {openFailed}
    {opening}
    onChooseFile={() => void chooseFile()}
    onTrySample={() => void openWith(() => commands.sampleOpen())}
    onLibrary={() => void finish(null)}
  />
{:else}
  <p class="p-8 font-ui text-muted" aria-live="polite">{m["models.loading"]()}</p>
{/if}
