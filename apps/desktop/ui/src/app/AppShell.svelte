<script lang="ts">
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { onDestroy, onMount } from "svelte";
  import { EngineSetupScreen } from "../features/engines";
  import { GlossaryScreen } from "../features/glossary";
  import { LibraryScreen } from "../features/library";
  import { ModelsScreen } from "../features/models";
  import { OnboardingScreen, STORAGE_KIND, type FirstDocument, type StorageKind } from "../features/onboarding";
  import { UpdateNotice } from "../features/updates";
  import { relaunch } from "@tauri-apps/plugin-process";
  import { SettingsView, toReaderSettings, toSettingsDto, type ReaderSettings } from "../features/settings";
  import { themeState } from "../shared/theme";
  import { applyAppearance } from "./appearance";
  import FallbackNotice from "./FallbackNotice.svelte";
  import { ReaderScreen } from "../features/reader";
  import { m } from "../shared/i18n";
  import { commands, events, pickFolder, type EngineStatusDto } from "../shared/ipc";
  import { AppHeader, type HeaderLink, type HeaderSearch } from "../shared/ui";
  import { TARGET_LANGUAGES, needsSetup, readerEngine } from "./engine-status";

  const SCREEN = {
    LOADING: "loading",
    ENGINES: "engines",
    LIBRARY: "library",
    READER: "reader",
    SETTINGS: "settings",
    MODELS: "models",
    ONBOARDING: "onboarding",
    GLOSSARY: "glossary",
  } as const;

  type Screen = (typeof SCREEN)[keyof typeof SCREEN];

  type SearchText = { readonly label: () => string; readonly placeholder: () => string };

  const LIBRARY_SEARCH: SearchText = {
    label: () => m["app.search.library.label"](),
    placeholder: () => m["app.search.library.placeholder"](),
  };

  const SEARCH_TEXT: Partial<Record<Screen, SearchText>> = {
    [SCREEN.LIBRARY]: LIBRARY_SEARCH,
    [SCREEN.MODELS]: LIBRARY_SEARCH,
    [SCREEN.SETTINGS]: {
      label: () => m["app.search.settings.label"](),
      placeholder: () => m["app.search.settings.placeholder"](),
    },
    [SCREEN.GLOSSARY]: {
      label: () => m["app.search.glossary.label"](),
      placeholder: () => m["app.search.glossary.placeholder"](),
    },
  };

  const HEADER_SCREENS = [SCREEN.GLOSSARY, SCREEN.MODELS, SCREEN.SETTINGS] as const;

  type HeaderScreen = (typeof HEADER_SCREENS)[number];

  const HEADER_LABEL: Record<HeaderScreen, () => string> = {
    [SCREEN.GLOSSARY]: () => m["app.header.glossary"](),
    [SCREEN.MODELS]: () => m["app.header.models"](),
    [SCREEN.SETTINGS]: () => m["app.header.settings"](),
  };

  function isHeaderScreen(id: string): id is HeaderScreen {
    return HEADER_SCREENS.some((candidate) => candidate === id);
  }

  let screen = $state<Screen>(SCREEN.LOADING);
  let status = $state<EngineStatusDto | null>(null);
  let reading = $state<{ documentId: number; section: number; focusParagraphId?: string }>({ documentId: 0, section: 0 });
  let glossaryTitle = $state("");
  let lastDocumentId = $state<number | null>(null);
  let query = $state("");
  let screenScroller = $state<HTMLDivElement | null>(null);
  let unlisten: UnlistenFn | undefined;
  let unlistenSettings: UnlistenFn | undefined;
  let unlistenFallback: UnlistenFn | undefined;
  let fallback = $state<{ from: string; to: string } | null>(null);
  let settings = $state<ReaderSettings | null>(null);

  const headerLinks = $derived<readonly HeaderLink[]>(HEADER_SCREENS.map((id) => ({ id, label: HEADER_LABEL[id]() })));
  const searchText = $derived(SEARCH_TEXT[screen]);
  const headerSearch = $derived<HeaderSearch | undefined>(
    searchText && {
      label: searchText.label(),
      placeholder: searchText.placeholder(),
      value: query,
      onInput: (value: string) => (query = value),
    },
  );

  $effect(() => themeState.watchSystemScheme());

  $effect(() => {
    themeState.applyTo(document.documentElement);
  });

  onMount(async () => {
    const loaded = toReaderSettings(await commands.settingsGet());
    settings = loaded;
    applyAppearance(loaded);
    unlisten = await events.engineStatusChanged.listen(({ payload }) => {
      status = payload.status;
    });
    unlistenFallback = await events.engineFallback.listen(({ payload }) => {
      fallback = payload;
    });
    unlistenSettings = await events.settingsChanged.listen(({ payload }) => {
      const reloaded = toReaderSettings(payload);
      settings = reloaded;
      applyAppearance(reloaded);
    });
    const current = await commands.engineStatus();
    status = current;
    const onboarding = await commands.onboardingStatus();
    if (!onboarding.done) {
      screen = SCREEN.ONBOARDING;
    } else {
      screen = needsSetup(current) && onboarding.preferredModel === null ? SCREEN.ENGINES : SCREEN.LIBRARY;
    }
  });

  onDestroy(() => {
    unlisten?.();
    unlistenSettings?.();
    unlistenFallback?.();
  });

  async function changeSettings(next: ReaderSettings) {
    settings = toReaderSettings(await commands.settingsSet(toSettingsDto(next)));
    applyAppearance(settings);
  }

  async function changeStorage(kind: StorageKind) {
    const folder = await pickFolder();
    if (folder === null) {
      return;
    }
    if (kind === STORAGE_KIND.DATABASE) {
      await commands.storageMoveDatabase(folder);
    } else {
      await commands.storageSetModelsDir(folder);
    }
    await relaunch();
  }

  function go(next: Screen) {
    query = "";
    screen = next;
    if (screenScroller) {
      screenScroller.scrollTop = 0;
    }
  }

  function navigate(id: string) {
    if (isHeaderScreen(id)) {
      go(id);
    }
  }

  function finishOnboarding(document: FirstDocument | null) {
    if (document) {
      read(document.documentId, document.section);
    } else {
      go(SCREEN.LIBRARY);
    }
  }

  function read(documentId: number, section: number, focusParagraphId?: string) {
    reading = { documentId, section, focusParagraphId };
    lastDocumentId = documentId;
    go(SCREEN.READER);
  }
</script>

<main class="min-h-dvh bg-surface text-ink">
  {#if headerSearch}
    <div class="flex h-dvh flex-col">
      <div class="flex flex-none px-7 pt-5 pb-5">
        <AppHeader
          links={headerLinks}
          current={screen}
          search={headerSearch}
          onHome={() => go(SCREEN.LIBRARY)}
          onNavigate={navigate}
        />
      </div>
      <div bind:this={screenScroller} class="flex min-h-0 flex-1 flex-col items-center overflow-y-auto px-7 pt-9 pb-16">
        {#if screen === SCREEN.LIBRARY}
          <LibraryScreen {query} onRead={read} />
        {:else if screen === SCREEN.GLOSSARY}
          <GlossaryScreen documentId={lastDocumentId === null ? null : String(lastDocumentId)} documentTitle={glossaryTitle} {query} />
        {:else if screen === SCREEN.SETTINGS && settings}
          <SettingsView {settings} targetLanguages={TARGET_LANGUAGES} {query} onChange={(next) => void changeSettings(next)} />
        {:else if screen === SCREEN.MODELS}
          <ModelsScreen {query} />
        {/if}
      </div>
    </div>
  {:else if screen === SCREEN.ENGINES}
    <EngineSetupScreen
      initialTargetLang={status?.targetLang ?? ""}
      targetLanguages={TARGET_LANGUAGES}
      onReady={() => go(SCREEN.LIBRARY)}
    />
  {:else if screen === SCREEN.READER}
    <ReaderScreen
      documentId={reading.documentId}
      section={reading.section}
      focusParagraphId={reading.focusParagraphId}
      engine={readerEngine(status)}
      developerMode={status?.developerMode ?? false}
      onBack={() => go(SCREEN.LIBRARY)}
      onNavigate={(section, focusParagraphId) => (reading = { ...reading, section, focusParagraphId })}
      onSettings={() => go(SCREEN.SETTINGS)}
      onGlossary={(title) => {
        glossaryTitle = title;
        go(SCREEN.GLOSSARY);
      }}
    />
  {:else if screen === SCREEN.ONBOARDING && settings}
    <OnboardingScreen
      {settings}
      targetLanguages={TARGET_LANGUAGES}
      onSettingsChange={changeSettings}
      onConnectExternal={() => go(SCREEN.ENGINES)}
      onChangeStorage={changeStorage}
      onFinish={finishOnboarding}
    />
  {:else}
    <p class="p-8 font-ui text-muted" aria-live="polite">{m["app.loading"]()}</p>
  {/if}
</main>

<UpdateNotice />

{#if fallback}
  <FallbackNotice
    from={fallback.from}
    to={fallback.to}
    onDismiss={() => (fallback = null)}
    onModels={() => {
      fallback = null;
      go(SCREEN.MODELS);
    }}
  />
{/if}
