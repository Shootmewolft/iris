<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { m } from "../../shared/i18n";
  import { Callout, PasswordForm } from "../../shared/ui";
  import { ExportFlow } from "../export";
  import { minimapSummary, toMinimap, toOutline } from "./overview-mapping";
  import { currentChapter, readyAhead } from "./reader-progress";
  import { renderWidthFor } from "./page-image";
  import ReaderView from "./ReaderView.svelte";
  import { ReaderState } from "./reader.svelte";
  import { READING_MODE, showsPage } from "./reading-mode";
  import StudyDialogs from "./StudyDialogs.svelte";
  import { ReaderStudyState } from "./study.svelte";
  import type { ReaderEngine } from "./types";

  interface Props {
    documentId: number;
    section: number;
    engine: ReaderEngine;
    developerMode: boolean;
    onBack: () => void;
    onNavigate: (section: number, focusParagraphId?: string) => void;
    focusParagraphId?: string;
    onSettings?: () => void;
    onGlossary?: (documentTitle: string) => void;
  }

  let { documentId, section, engine, developerMode, onBack, onNavigate, focusParagraphId, onSettings, onGlossary }: Props = $props();

  const PAGE_STEP = 1;
  const reader = new ReaderState();
  const study = new ReaderStudyState((target) => onNavigate(target));

  onMount(() => {
    void reader.listen();
    void study.start();
  });

  onDestroy(() => {
    reader.stop();
    study.stop();
  });

  $effect(() => {
    study.locate({ documentId, section });
  });

  $effect(() => {
    if (focusParagraphId !== undefined) {
      untrack(() => study.focus(focusParagraphId, false));
    }
  });

  const translatedSignature = $derived(reader.paragraphs.map((paragraph) => paragraph.state).join());

  $effect(() => {
    void translatedSignature;
    untrack(() => void study.notes.refresh());
  });

  $effect(() => {
    void reader.open(documentId, section);
  });

  $effect(() => {
    void reader.loadGlossary(documentId, section);
  });

  const NO_WIDTH = 0;

  let pageWidthPx = $state(NO_WIDTH);
  let exporting = $state(false);

  const current = $derived(reader.section);
  const currentPage = $derived(current ? current.section + PAGE_STEP : PAGE_STEP);
  const sections = $derived(reader.overview?.sections ?? []);
  const ticks = $derived(toMinimap(sections, currentPage));
  const chapters = $derived(toOutline(sections));
  const summary = $derived(sections.length > 0 ? minimapSummary(sections, currentPage) : undefined);
  const chapter = $derived(currentChapter(sections, currentPage));
  const ready = $derived(readyAhead(sections, currentPage));
  const pageImage = $derived(
    current && pageWidthPx > NO_WIDTH ? reader.pageImage(current.document.id, current.section, pageWidthPx) : undefined,
  );

  function loadPage() {
    if (current && pageWidthPx > NO_WIDTH && current.document.hasPages && showsPage(reader.mode)) {
      void reader.loadPageImage(current.document.id, current.section, pageWidthPx);
    }
  }

  $effect(() => {
    void [current, pageWidthPx, reader.mode];
    untrack(loadPage);
  });
</script>

{#if reader.locked}
  <div class="mx-auto max-w-reading p-8">
    <PasswordForm
      wrong={reader.wrongPassword}
      busy={reader.unlocking}
      onSubmit={(password) => void reader.unlock(documentId, section, password)}
      onCancel={onBack}
    />
  </div>
{:else if reader.failed}
  <div class="mx-auto max-w-reading p-8">
    <Callout
      title={m["reader.error.title"]()}
      body={m["reader.error.body"]()}
      actionLabel={m["reader.error.back"]()}
      onAction={onBack}
    />
  </div>
{:else if current}
  {@const documentTitle = current.document.title ?? current.document.fileName}
  <ReaderView
    {documentTitle}
    section={{
      currentPage: current.section + PAGE_STEP,
      pageCount: current.document.sectionCount,
      chapterLabel: chapter ? m["reader.chapter.label"]({ number: chapter.number }) : undefined,
      title: chapter?.title,
    }}
    {chapter}
    {ready}
    onTranslateChapter={chapter ? () => void reader.translateChapter(chapter) : undefined}
    paragraphs={reader.paragraphs}
    sourceLang={current.document.sourceLang ?? current.document.targetLang}
    targetLang={current.document.targetLang}
    {engine}
    {developerMode}
    mode={current.document.hasPages ? reader.mode : READING_MODE.READING}
    canSwitchMode={current.document.hasPages}
    {ticks}
    minimapSummary={summary}
    {chapters}
    {pageImage}
    {onBack}
    {onSettings}
    onPreviousPage={() => onNavigate(current.section - PAGE_STEP)}
    onNextPage={() => onNavigate(current.section + PAGE_STEP)}
    onGoToPage={(page) => onNavigate(page - PAGE_STEP)}
    onRetryParagraph={(paragraphId) => void reader.retry(Number(paragraphId))}
    onTranslateBasic={(paragraphId) => void reader.translateBasic(Number(paragraphId))}
    onFigureImage={(paragraphId, widthPx) => reader.loadFigure(paragraphId, widthPx)}
    onExport={() => (exporting = true)}
    onRetranslateDocument={() => void reader.retranslateDocument()}
    onModeChange={(mode) => current.document.hasPages && reader.setMode(mode)}
    onPageWidth={(cssWidth) => (pageWidthPx = renderWidthFor(cssWidth, window.devicePixelRatio))}
    onRetryPage={loadPage}
    glossary={reader.pageGlossary}
    terms={reader.glossaryTerms}
    onSaveEdit={(paragraphId, text) => reader.saveEdit(paragraphId, text)}
    onRetranslateWith={(paragraphId, instruction) => reader.retranslateWith(paragraphId, instruction)}
    onRevertEdit={(paragraphId) => reader.revertEdit(paragraphId)}
    onAddTerm={(values) => reader.addTerm(values)}
    study={study.view()}
    focusRequest={study.focusRequest}
    onOpenGlossary={onGlossary ? () => onGlossary(documentTitle) : undefined}
  />
  <StudyDialogs {study} />
  {#if exporting}
    <ExportFlow
      document={{ id: current.document.id, fileName: current.document.fileName, targetLang: current.document.targetLang, title: documentTitle }}
      chapter={chapter ? { number: chapter.number, firstSection: chapter.firstSection, lastSection: chapter.lastSection } : undefined}
      onClose={() => (exporting = false)}
    />
  {/if}
{:else}
  <p class="p-8 font-ui text-muted" aria-live="polite">{m["app.loading"]()}</p>
{/if}
