<script lang="ts">
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { onDestroy, onMount } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { m } from "../../shared/i18n";
  import { ERROR_CODE, commands, errorCodeOf, pickDocument, type DocumentDto } from "../../shared/ipc";
  import { Callout, PasswordForm } from "../../shared/ui";
  import { ExportFlow } from "../export";
  import { LibrarySearch, type SearchItem } from "../search";
  import { BACKGROUND_STATUS, type BackgroundStatus } from "./background";
  import { BackgroundTracker } from "./background.svelte";
  import { importSteps } from "./import-progress";
  import { ImportTracker } from "./import.svelte";
  import ImportView from "./ImportView.svelte";
  import LibraryView from "./LibraryView.svelte";
  import { documentBadge, toLibraryDocument, toLibraryHealth, toLibraryProgress } from "./library-mapping";
  import type { LibraryHealth, LibraryProgress } from "./types";

  interface Props {
    query: string;
    onRead: (documentId: number, section: number, focusParagraphId?: string) => void;
  }

  let { query, onRead }: Props = $props();

  const IMPORT_VIEW = {
    HIDDEN: "hidden",
    SHOWN: "shown",
    DETACHED: "detached",
  } as const;

  type ImportViewState = (typeof IMPORT_VIEW)[keyof typeof IMPORT_VIEW];

  const DROP_EVENT = { DROP: "drop" } as const;
  const IMPORT_REVEAL_DELAY_MS = 700;
  const PATH_SEPARATOR = /[\\/]/;

  let documents = $state<DocumentDto[]>([]);
  let exporting = $state<DocumentDto | null>(null);
  let openFailed = $state(false);
  let lockedPath = $state<string | null>(null);
  let wrongPassword = $state(false);
  let unlocking = $state(false);
  let importing = $state<{ fileName: string; view: ImportViewState; ready: DocumentDto | null } | null>(null);
  let openAttempt = 0;
  const progress = new SvelteMap<number, LibraryProgress>();
  const health = new SvelteMap<number, LibraryHealth>();
  const settled = new Map<number, BackgroundStatus>();
  const background = new BackgroundTracker();
  const imports = new ImportTracker(() => void refresh());
  const items = $derived(
    documents.map((document) => {
      const known = progress.get(document.id);
      const view = background.progress.get(document.id);
      const condition = health.get(document.id);
      return {
        ...toLibraryDocument(document),
        ...(known ? { progress: known } : {}),
        ...(view ? { background: view } : {}),
        ...(condition ? { health: condition } : {}),
      };
    }),
  );
  const importingDocument = $derived(
    imports.progress.documentId === null ? undefined : documents.find((document) => document.id === imports.progress.documentId),
  );
  const importHasPages = $derived(importingDocument?.hasPages ?? (importing ? documentBadge(importing.fileName) === undefined : true));

  let stopListeningForDrops: UnlistenFn | undefined;

  onMount(async () => {
    await refresh();
    void loadProgress(documents.map((document) => document.id));
    void background.load();
    void background.listen();
    void imports.listen();
    stopListeningForDrops = await getCurrentWebview().onDragDropEvent(({ payload }) => {
      const [path] = payload.type === DROP_EVENT.DROP ? payload.paths : [];
      if (path !== undefined) {
        void openPath(path, null);
      }
    });
  });

  onDestroy(() => {
    stopListeningForDrops?.();
    background.stop();
    imports.stop();
  });

  $effect(() => {
    for (const [documentId, view] of background.progress) {
      if (view.status !== BACKGROUND_STATUS.RUNNING && settled.get(documentId) !== view.status) {
        settled.set(documentId, view.status);
        void loadProgress([documentId]);
      }
    }
  });

  async function refresh() {
    try {
      documents = await commands.libraryList();
    } catch {
      return;
    }
    void loadHealth();
  }

  async function loadHealth() {
    try {
      const reports = await commands.libraryHealth();
      health.clear();
      for (const report of reports) {
        const condition = toLibraryHealth(report);
        if (condition) {
          health.set(report.documentId, condition);
        }
      }
    } catch {
      return;
    }
  }

  async function retryDamaged(documentId: number) {
    try {
      const report = await commands.documentRetryDamaged(documentId);
      const condition = toLibraryHealth(report);
      if (condition) {
        health.set(documentId, condition);
      } else {
        health.delete(documentId);
      }
    } catch {
      return;
    }
  }

  async function removeDocument(documentId: number) {
    try {
      await commands.documentDelete(documentId);
    } catch {
      return;
    }
    progress.delete(documentId);
    await refresh();
    void background.load();
  }

  async function retranslateDocument(documentId: number) {
    try {
      await commands.documentRetranslate(documentId);
    } catch {
      return;
    }
    void background.load();
    await loadProgress([documentId]);
  }

  async function loadProgress(documentIds: readonly number[]) {
    for (const documentId of documentIds) {
      try {
        const overview = await commands.documentOverview(documentId);
        progress.set(documentId, toLibraryProgress(overview.sections.map((section) => section.progress)));
      } catch {
        continue;
      }
    }
  }

  function openHit(item: SearchItem) {
    onRead(item.documentId, item.section, item.paragraphId);
  }

  async function openFromDisk() {
    const path = await pickDocument();
    if (path !== null) {
      await openPath(path, null);
    }
  }

  async function openSample() {
    try {
      const document = await commands.sampleOpen();
      openFailed = false;
      onRead(document.id, document.lastSection);
    } catch {
      openFailed = true;
    }
  }

  function fileNameOf(path: string): string {
    return path.split(PATH_SEPARATOR).pop() ?? path;
  }

  async function openPath(path: string, password: string | null) {
    const attempt = ++openAttempt;
    imports.reset();
    importing = { fileName: fileNameOf(path), view: IMPORT_VIEW.HIDDEN, ready: null };
    const reveal = setTimeout(() => {
      if (attempt === openAttempt && importing?.view === IMPORT_VIEW.HIDDEN) {
        importing.view = IMPORT_VIEW.SHOWN;
        imports.reveal();
      }
    }, IMPORT_REVEAL_DELAY_MS);
    try {
      const document = await commands.documentOpen(path, password);
      clearTimeout(reveal);
      if (attempt !== openAttempt) {
        return;
      }
      openFailed = false;
      lockedPath = null;
      void loadProgress([document.id]);
      finishOpening(document);
    } catch (error) {
      clearTimeout(reveal);
      if (attempt !== openAttempt) {
        return;
      }
      importing = null;
      const code = errorCodeOf(error);
      if (code === ERROR_CODE.ENCRYPTED_DOCUMENT || code === ERROR_CODE.WRONG_PASSWORD) {
        lockedPath = path;
        wrongPassword = code === ERROR_CODE.WRONG_PASSWORD;
      } else {
        openFailed = true;
      }
    }
  }

  function finishOpening(document: DocumentDto) {
    const view = importing?.view ?? IMPORT_VIEW.HIDDEN;
    if (view === IMPORT_VIEW.SHOWN && importing) {
      imports.finish();
      importing.ready = document;
      void refresh();
      return;
    }
    importing = null;
    if (view === IMPORT_VIEW.DETACHED) {
      void refresh();
      return;
    }
    onRead(document.id, document.lastSection);
  }

  function startReading() {
    const document = importing?.ready;
    importing = null;
    if (document) {
      onRead(document.id, document.lastSection);
    }
  }

  function continueInBackground() {
    if (importing?.ready) {
      importing = null;
      return;
    }
    if (importing) {
      importing.view = IMPORT_VIEW.DETACHED;
    }
  }

  async function unlock(password: string) {
    if (lockedPath === null) {
      return;
    }
    unlocking = true;
    await openPath(lockedPath, password);
    unlocking = false;
  }

  function cancelUnlock() {
    lockedPath = null;
    wrongPassword = false;
  }

  function select(documentId: string) {
    const document = documents.find((candidate) => String(candidate.id) === documentId);
    if (document) {
      onRead(document.id, document.lastSection);
    }
  }
</script>

{#if importing?.view === IMPORT_VIEW.SHOWN}
  <ImportView
    title={importingDocument?.title ?? importingDocument?.fileName ?? importing.fileName}
    steps={importSteps(imports.progress, importHasPages)}
    ready={importing.ready !== null}
    previewUrl={imports.previewUrl}
    onStart={startReading}
    onBackground={continueInBackground}
  />
{:else}
  <LibraryView
    documents={items}
    {query}
    onOpenDocument={() => void openFromDisk()}
    onOpenSample={() => void openSample()}
    onSelectDocument={select}
    onStartBackground={(documentId) => void background.start(Number(documentId))}
    onPauseBackground={(documentId) => void background.pause(Number(documentId))}
    onExportDocument={(documentId) => (exporting = documents.find((document) => String(document.id) === documentId) ?? null)}
    onRetranslateDocument={(documentId) => void retranslateDocument(Number(documentId))}
    onRetryDamaged={(documentId) => void retryDamaged(Number(documentId))}
    onDeleteDocument={(documentId) => void removeDocument(Number(documentId))}
  >
    {#snippet notices()}
      {#if lockedPath !== null}
        <PasswordForm wrong={wrongPassword} busy={unlocking} onSubmit={(password) => void unlock(password)} onCancel={cancelUnlock} />
      {/if}
      {#if openFailed}
        <Callout title={m["library.error.title"]()} body={m["library.error.body"]()} />
      {/if}
    {/snippet}
    {#snippet results()}
      <LibrarySearch {query} onOpen={openHit} />
    {/snippet}
  </LibraryView>
{/if}
{#if exporting}
  <ExportFlow
    document={{ id: exporting.id, fileName: exporting.fileName, targetLang: exporting.targetLang }}
    onClose={() => (exporting = null)}
  />
{/if}
