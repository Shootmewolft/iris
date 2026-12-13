<script lang="ts">
  import { m } from "../../shared/i18n";
  import { isTypingTarget } from "../../shared/keyboard/keys";
  import { BUTTON_VARIANT, Button, Dialog } from "../../shared/ui";
  import { EMPTY_TERM, PageGlossary, TermForm, type GlossaryRow, type TermValues } from "../glossary";
  import { PALETTE_COMMAND, type PaletteCommand, type PaletteTerm } from "./command-palette";
  import type { RetranslateOutcome } from "./edit-paragraph";
  import { aheadSummary, engineSummary } from "./engine-panel";
  import EnginePanel from "./EnginePanel.svelte";
  import Minimap from "./Minimap.svelte";
  import PageNav from "./PageNav.svelte";
  import ParagraphEditor from "./ParagraphEditor.svelte";
  import ReaderBottomBar from "./ReaderBottomBar.svelte";
  import { syncedScrollTop } from "./scroll-sync";
  import TableEditor from "./TableEditor.svelte";
  import type { MinimapTick, OutlineChapter } from "./overview-mapping";
  import PagePane from "./PagePane.svelte";
  import type { PageImage } from "./page-image";
  import BookTable from "./BookTable.svelte";
  import Figure from "./Figure.svelte";
  import type { FigureLoader } from "./figure-image";
  import Paragraph from "./Paragraph.svelte";
  import { RESPONSIVE_CLASS } from "./reader-layout";
  import ReaderTopBar from "./ReaderTopBar.svelte";
  import { READING_MODE, showsPage, showsTranslation, toggledDualMode, type ReadingMode } from "./reading-mode";
  import { READER_ACTION, readerActionFor, type ReaderAction } from "./shortcuts";
  import { isStudyCommand, type FocusRequest, type ReaderStudy } from "./study";
  import {
    BLOCK_KIND,
    PARAGRAPH_STATE,
    type BlockKind,
    type PageRange,
    type ReaderChapter,
    type ReaderEngine,
    type ReaderParagraph,
    type ReaderSection,
  } from "./types";

  interface Props {
    documentTitle: string;
    section: ReaderSection;
    paragraphs: readonly ReaderParagraph[];
    sourceLang: string;
    targetLang: string;
    engine: ReaderEngine;
    wickAnimated?: boolean;
    developerMode?: boolean;
    mode?: ReadingMode;
    ticks?: readonly MinimapTick[];
    minimapSummary?: string;
    chapters?: readonly OutlineChapter[];
    pageImage?: PageImage;
    onBack: () => void;
    onPreviousPage: () => void;
    onNextPage: () => void;
    onRetryParagraph: (paragraphId: string) => void;
    onTranslateBasic?: (paragraphId: string) => void;
    onModeChange?: (mode: ReadingMode) => void;
    canSwitchMode?: boolean;
    onGoToPage?: (page: number) => void;
    onPageWidth?: (cssWidth: number) => void;
    onRetryPage?: () => void;
    onSettings?: () => void;
    glossary?: readonly GlossaryRow[];
    terms?: readonly PaletteTerm[];
    onSaveEdit?: (paragraphId: string, text: string) => Promise<boolean>;
    onRetranslateWith?: (paragraphId: string, instruction: string) => Promise<RetranslateOutcome>;
    onRevertEdit?: (paragraphId: string) => Promise<boolean>;
    onAddTerm?: (values: TermValues) => Promise<boolean>;
    onOpenGlossary?: () => void;
    onFigureImage?: FigureLoader;
    onExport?: () => void;
    onRetranslateDocument?: () => void;
    study?: ReaderStudy;
    focusRequest?: FocusRequest;
    chapter?: ReaderChapter;
    ready?: PageRange;
    onTranslateChapter?: () => void;
  }

  const noop = () => {};

  let {
    documentTitle,
    section,
    paragraphs,
    sourceLang,
    targetLang,
    engine,
    developerMode = false,
    wickAnimated = true,
    mode = READING_MODE.READING,
    ticks = [],
    minimapSummary,
    chapters = [],
    pageImage,
    onBack,
    onPreviousPage,
    onNextPage,
    onRetryParagraph,
    onTranslateBasic,
    onModeChange = noop,
    canSwitchMode = true,
    onGoToPage = noop,
    onPageWidth = noop,
    onRetryPage = noop,
    onSettings,
    glossary,
    terms = [],
    onSaveEdit,
    onRetranslateWith,
    onRevertEdit,
    onAddTerm,
    onOpenGlossary,
    onFigureImage,
    onExport,
    onRetranslateDocument,
    study,
    focusRequest,
    chapter,
    ready,
    onTranslateChapter,
  }: Props = $props();

  const FIRST_PAGE = 1;
  const STEP = 1;
  const NOT_FOUND = -1;
  const FIRST_INDEX = 0;
  const UNEDITABLE_KINDS: ReadonlySet<BlockKind> = new Set([BLOCK_KIND.CODE, BLOCK_KIND.FIGURE]);

  let paletteOpen = $state(false);
  let focusedId = $state<string | undefined>(undefined);
  let openOriginals = $state<Record<string, boolean>>({});
  let editingId = $state<string | undefined>(undefined);
  let termSource = $state<string | undefined>(undefined);
  let glossaryOpen = $state(false);
  let searchMode = $state(false);
  let appliedFocus: FocusRequest | undefined;

  $effect(() => {
    const request = focusRequest;
    if (request === undefined || request === appliedFocus || !paragraphs.some((paragraph) => paragraph.id === request.paragraphId)) {
      return;
    }
    appliedFocus = request;
    focusedId = request.paragraphId;
    if (request.openOriginal) {
      openOriginals[request.paragraphId] = true;
    }
  });

  const glossaryPanelId = $props.id();
  const editable = (paragraph: ReaderParagraph | undefined) =>
    paragraph !== undefined && !UNEDITABLE_KINDS.has(paragraph.kind) && onSaveEdit !== undefined;

  const translationShown = $derived(showsTranslation(mode));
  const pageShown = $derived(showsPage(mode));
  const dual = $derived(pageShown && translationShown);
  const reading = $derived(mode === READING_MODE.READING);
  const motor = $derived(engineSummary(engine));
  const ahead = $derived(aheadSummary(ready, section.currentPage));

  let pageScroller: HTMLElement | undefined = $state();
  let translationScroller: HTMLElement | undefined = $state();
  let echoTarget: HTMLElement | undefined;

  function syncScroll(source: HTMLElement | undefined, target: HTMLElement | undefined) {
    if (!source || !target) {
      return;
    }
    if (echoTarget === source) {
      echoTarget = undefined;
      return;
    }
    const top = syncedScrollTop(source, target);
    if (target.scrollTop !== top) {
      echoTarget = target;
      target.scrollTop = top;
    }
  }

  function previousPage() {
    if (section.currentPage > FIRST_PAGE) {
      onPreviousPage();
    }
  }

  function nextPage() {
    if (section.currentPage < section.pageCount) {
      onNextPage();
    }
  }

  function moveFocus(step: number) {
    if (!translationShown || paragraphs.length === FIRST_INDEX) {
      return;
    }
    const index = paragraphs.findIndex((paragraph) => paragraph.id === focusedId);
    const start = index === NOT_FOUND ? (step > FIRST_INDEX ? NOT_FOUND : paragraphs.length) : index;
    const next = Math.min(paragraphs.length - STEP, Math.max(FIRST_INDEX, start + step));
    focusedId = paragraphs[next]?.id ?? focusedId;
  }

  function toggleFocusedOriginal() {
    if (focusedId !== undefined) {
      openOriginals[focusedId] = !openOriginals[focusedId];
    }
  }

  function close() {
    if (focusedId !== undefined && openOriginals[focusedId]) {
      openOriginals[focusedId] = false;
    } else {
      focusedId = undefined;
    }
  }

  function openEditor(paragraphId: string) {
    if (editable(paragraphs.find((paragraph) => paragraph.id === paragraphId))) {
      editingId = paragraphId;
    }
  }

  function editFocused() {
    if (focusedId !== undefined) {
      openEditor(focusedId);
    }
  }

  function openSearch() {
    if (study) {
      searchMode = true;
      paletteOpen = true;
    }
  }

  function noteFocused() {
    if (study && focusedId !== undefined) {
      study.onNote(focusedId, undefined);
    }
  }

  function selectedText(): string {
    return window.getSelection()?.toString().trim() ?? "";
  }

  function openTermForm() {
    termSource = selectedText();
  }

  async function addTerm(values: TermValues) {
    if (onAddTerm && (await onAddTerm(values))) {
      termSource = undefined;
    }
  }

  const ACTIONS: Record<ReaderAction, () => void> = {
    [READER_ACTION.PALETTE]: () => (paletteOpen = true),
    [READER_ACTION.PREVIOUS_PAGE]: previousPage,
    [READER_ACTION.NEXT_PAGE]: nextPage,
    [READER_ACTION.NEXT_PARAGRAPH]: () => moveFocus(STEP),
    [READER_ACTION.PREVIOUS_PARAGRAPH]: () => moveFocus(-STEP),
    [READER_ACTION.SHOW_ORIGINAL]: toggleFocusedOriginal,
    [READER_ACTION.EDIT]: editFocused,
    [READER_ACTION.TOGGLE_DUAL]: () => onModeChange(toggledDualMode(mode)),
    [READER_ACTION.CLOSE]: close,
    [READER_ACTION.CONFIRM]: noop,
    [READER_ACTION.EXPORT]: () => onExport?.(),
    [READER_ACTION.SEARCH]: openSearch,
    [READER_ACTION.NOTE]: noteFocused,
    [READER_ACTION.TRANSLATE_CHAPTER]: () => onTranslateChapter?.(),
  };

  function handleKey(event: KeyboardEvent) {
    if (paletteOpen || editingId !== undefined || termSource !== undefined || event.defaultPrevented || isTypingTarget(event.target)) {
      return;
    }
    const action = readerActionFor(event);
    if (action === undefined) {
      return;
    }
    event.preventDefault();
    ACTIONS[action]();
  }

  let confirmingRetranslate = $state(false);
  let pairedId = $state<string | undefined>(undefined);

  function pair(paragraphId: string | undefined) {
    pairedId = paragraphId;
  }

  function retranslateDocument() {
    confirmingRetranslate = false;
    onRetranslateDocument?.();
  }

  function runCommand(command: PaletteCommand) {
    if (command.kind === PALETTE_COMMAND.GO_TO_PAGE) {
      onGoToPage(command.page);
    } else if (command.kind === PALETTE_COMMAND.MODE) {
      onModeChange(command.mode);
    } else if (command.kind === PALETTE_COMMAND.SETTINGS) {
      onSettings?.();
    } else if (command.kind === PALETTE_COMMAND.GLOSSARY) {
      onOpenGlossary?.();
    } else if (command.kind === PALETTE_COMMAND.EXPORT) {
      onExport?.();
    } else if (command.kind === PALETTE_COMMAND.TRANSLATE_CHAPTER) {
      onTranslateChapter?.();
    } else if (command.kind === PALETTE_COMMAND.RETRANSLATE_DOCUMENT) {
      confirmingRetranslate = true;
    } else if (isStudyCommand(command)) {
      study?.onCommand(command);
    } else {
      onBack();
    }
  }
</script>

<svelte:window onkeydown={handleKey} />

{#snippet blocks()}
  {#each paragraphs as paragraph (paragraph.id)}
    {#if paragraph.id === editingId && onSaveEdit && onRetranslateWith && onRevertEdit && paragraph.kind === BLOCK_KIND.TABLE && paragraph.table}
      {@const paragraphId = paragraph.id}
      <TableEditor
        table={paragraph.table}
        edited={paragraph.state === PARAGRAPH_STATE.EDITED}
        wick={paragraph.state}
        {sourceLang}
        {targetLang}
        onSave={(text) => onSaveEdit(paragraphId, text)}
        onRetranslate={(instruction) => onRetranslateWith(paragraphId, instruction)}
        onRevert={() => onRevertEdit(paragraphId)}
        onClose={() => (editingId = undefined)}
      />
    {:else if paragraph.id === editingId && onSaveEdit && onRetranslateWith && onRevertEdit}
      {@const paragraphId = paragraph.id}
      <ParagraphEditor
        original={paragraph.sourceText}
        translation={paragraph.translatedText ?? ""}
        edited={paragraph.state === PARAGRAPH_STATE.EDITED}
        wick={paragraph.state}
        {sourceLang}
        {targetLang}
        onSave={(text) => onSaveEdit(paragraphId, text)}
        onRetranslate={(instruction) => onRetranslateWith(paragraphId, instruction)}
        onRevert={() => onRevertEdit(paragraphId)}
        onClose={() => (editingId = undefined)}
      />
    {:else if paragraph.kind === BLOCK_KIND.TABLE && paragraph.table}
      <BookTable
        id={paragraph.id}
        table={paragraph.table}
        paragraphState={paragraph.state}
        {sourceLang}
        {targetLang}
        {wickAnimated}
        focused={paragraph.id === focusedId}
        bind:originalOpen={() => openOriginals[paragraph.id] ?? false, (open) => (openOriginals[paragraph.id] = open)}
        onRetry={onRetryParagraph}
        onEdit={onSaveEdit ? openEditor : undefined}
      />
    {:else if paragraph.kind === BLOCK_KIND.FIGURE}
      {#if onFigureImage}
        <Figure id={paragraph.id} alt={paragraph.figureAlt} description={paragraph.sourceText} {targetLang} focused={paragraph.id === focusedId} load={onFigureImage} />
      {/if}
    {:else}
      <Paragraph
        {paragraph}
        {sourceLang}
        {targetLang}
        {wickAnimated}
        {developerMode}
        focused={paragraph.id === focusedId}
        bind:originalOpen={() => openOriginals[paragraph.id] ?? false, (open) => (openOriginals[paragraph.id] = open)}
        onRetry={onRetryParagraph}
        onTranslateBasic={engine.basicFallback ? onTranslateBasic : undefined}
        paired={dual && paragraph.id === pairedId}
        onHover={dual ? pair : undefined}
        onEdit={onSaveEdit ? openEditor : undefined}
        onAddToGlossary={onAddTerm ? openTermForm : undefined}
        notes={study?.notes.get(paragraph.id)}
        onNote={study?.onNote}
        onOpenNote={study?.onOpenNote}
      />
    {/if}
  {/each}
{/snippet}

{#snippet pageNav()}
  <PageNav
    currentPage={section.currentPage}
    pageCount={section.pageCount}
    {ready}
    readyOnlyWidest={reading}
    onPrevious={previousPage}
    onNext={nextPage}
  />
{/snippet}

<div
  class={[
    "flex h-dvh flex-col bg-surface px-4 pt-4 text-ink sm:px-7 sm:pt-5",
    dual ? "gap-7 pb-4 sm:gap-8 sm:pb-12" : "gap-7 sm:gap-10",
  ]}
>
  <ReaderTopBar
    bind:paletteOpen
    bind:searchMode
    {documentTitle}
    currentPage={section.currentPage}
    pageCount={section.pageCount}
    {chapter}
    {mode}
    {canSwitchMode}
    {chapters}
    canOpenSettings={onSettings !== undefined}
    canOpenGlossary={onOpenGlossary !== undefined}
    {terms}
    canExport={onExport !== undefined}
    canRetranslateDocument={onRetranslateDocument !== undefined}
    study={study?.palette}
    {onBack}
    {onModeChange}
    onCommand={runCommand}
  />

  {#if dual}
    <div class="mx-auto grid min-h-0 w-full max-w-dual flex-1 grid-cols-1 gap-7 sm:grid-cols-2 sm:gap-0">
      <div
        bind:this={pageScroller}
        class="min-h-0 overflow-y-auto sm:border-e sm:border-rule sm:pe-10"
        onscroll={() => syncScroll(pageScroller, translationScroller)}
      >
        <PagePane page={section.currentPage} image={pageImage} onWidth={onPageWidth} onRetry={onRetryPage} paired={pairedId} onPair={pair} />
      </div>
      <div
        bind:this={translationScroller}
        class="min-h-0 overflow-y-auto sm:ps-10"
        onscroll={() => syncScroll(translationScroller, pageScroller)}
      >
        <main class="flex w-full min-w-0 flex-col gap-5.5 font-book text-book" aria-label={m["reader.translation.label"]()}>
          <span class="font-ui text-label text-muted">{m["reader.dual.translationLabel"]()}</span>
          {@render blocks()}
          {@render pageNav()}
        </main>
      </div>
    </div>
  {:else}
    <div class="-mx-4 flex min-h-0 flex-1 flex-col overflow-x-hidden overflow-y-auto px-4 pb-4 sm:-mx-7 sm:px-7 sm:pb-14">
      <div class="flex justify-center gap-4 min-[900px]:gap-12">
        {#if ticks.length > 0}
          <Minimap {ticks} summary={minimapSummary} onSelectPage={onGoToPage} />
        {/if}

        {#if pageShown}
          <div class="flex min-w-0 flex-1 basis-library flex-col gap-10 max-w-library">
            <PagePane page={section.currentPage} image={pageImage} onWidth={onPageWidth} onRetry={onRetryPage} />
            {@render pageNav()}
          </div>
        {:else}
          <main class="flex min-w-0 flex-1 basis-reading flex-col gap-5.5 font-book text-book max-w-reading sm:gap-6.5" aria-label={m["reader.translation.label"]()}>
            {#if section.chapterLabel || section.title}
              <header class="flex flex-col gap-1 ps-(--reading-indent) sm:gap-1.5">
                {#if section.chapterLabel}
                  <span class="font-ui text-label text-muted sm:text-ui">{section.chapterLabel}</span>
                {/if}
                {#if section.title}
                  <h1 class="m-0 text-chapter-narrow font-medium tracking-chapter-narrow sm:text-chapter sm:tracking-chapter" lang={targetLang}>
                    {section.title}
                  </h1>
                {/if}
              </header>
            {/if}
            {@render blocks()}
            {@render pageNav()}
          </main>

          <aside
            class={[RESPONSIVE_CLASS.widestFlex, "sticky top-0 max-w-reader-side flex-none grow basis-reader-side-min flex-col gap-5.5 self-start pt-2"]}
            aria-label={m["reader.glossary.onThisPage"]()}
          >
            {#if glossary !== undefined}
              <PageGlossary rows={glossary} {sourceLang} {targetLang} />
            {/if}
            <EnginePanel summary={motor} {ahead} />
          </aside>
        {/if}
      </div>

      {#if reading}
        <div class={[RESPONSIVE_CLASS.belowWidestFlex, "sticky bottom-4 flex-col gap-2"]}>
          {#if glossaryOpen && glossary !== undefined}
            <div id={glossaryPanelId} class="rounded-panel bg-raised p-5 shadow-floating">
              <PageGlossary rows={glossary} {sourceLang} {targetLang} />
            </div>
          {/if}
          <ReaderBottomBar
            termCount={glossary?.length ?? 0}
            {glossaryOpen}
            {glossaryPanelId}
            {ready}
            onToggleGlossary={() => (glossaryOpen = !glossaryOpen)}
          />
        </div>
      {/if}
    </div>
  {/if}
</div>

{#if termSource !== undefined}
  <Dialog title={m["reader.glossary.addTitle"]()} onClose={() => (termSource = undefined)}>
    <TermForm
      initial={{ ...EMPTY_TERM, source: termSource }}
      submitLabel={m["glossary.form.add"]()}
      onSubmit={(values) => void addTerm(values)}
      onCancel={() => (termSource = undefined)}
    />
  </Dialog>
{/if}

{#if confirmingRetranslate}
  <Dialog title={m["library.retranslate.title"]({ title: documentTitle })} onClose={() => (confirmingRetranslate = false)}>
    <p class="m-0 text-ui leading-prose text-muted">{m["library.retranslate.body"]()}</p>
    <div class="flex flex-wrap justify-end gap-3">
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={() => (confirmingRetranslate = false)}>{m["library.dialog.cancel"]()}</Button>
      <Button onclick={retranslateDocument}>{m["library.retranslate.confirm"]()}</Button>
    </div>
  </Dialog>
{/if}
