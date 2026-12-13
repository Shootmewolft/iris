<script lang="ts">
  import { m } from "../../shared/i18n";
  import { Logo } from "../../shared/ui";
  import CommandPalette from "./CommandPalette.svelte";
  import type { PaletteCommand, PaletteStudy, PaletteTerm } from "./command-palette";
  import ModeSwitch from "./ModeSwitch.svelte";
  import type { OutlineChapter } from "./overview-mapping";
  import { RESPONSIVE_CLASS } from "./reader-layout";
  import type { ReadingMode } from "./reading-mode";
  import type { ReaderChapter } from "./types";

  interface Props {
    documentTitle: string;
    currentPage: number;
    pageCount: number;
    chapter?: ReaderChapter;
    mode: ReadingMode;
    chapters: readonly OutlineChapter[];
    canOpenSettings: boolean;
    canOpenGlossary?: boolean;
    terms?: readonly PaletteTerm[];
    canExport?: boolean;
    canRetranslateDocument?: boolean;
    study?: PaletteStudy;
    searchMode?: boolean;
    paletteOpen?: boolean;
    onBack: () => void;
    onModeChange: (mode: ReadingMode) => void;
    canSwitchMode?: boolean;
    onCommand: (command: PaletteCommand) => void;
  }

  let {
    documentTitle,
    currentPage,
    pageCount,
    chapter,
    mode,
    chapters,
    canOpenSettings,
    canOpenGlossary = false,
    terms = [],
    canExport = false,
    canRetranslateDocument = false,
    study,
    searchMode = $bindable(false),
    paletteOpen = $bindable(false),
    onBack,
    onModeChange,
    canSwitchMode = true,
    onCommand,
  }: Props = $props();
</script>

<header class="flex items-center gap-2.5 sm:flex-wrap sm:gap-4">
  <button
    type="button"
    class="flex flex-none items-center gap-3 rounded-piece text-ink hover:text-accent-strong sm:flex-1 sm:basis-top-bar-side"
    aria-label={m["reader.topBar.backToLibrary"]()}
    onclick={onBack}
  >
    <Logo />
    <span class={[RESPONSIVE_CLASS.smallUpText, "text-ui text-muted"]}>{m["reader.topBar.library"]()}</span>
  </button>
  <CommandPalette
    bind:open={paletteOpen}
    bind:searchMode
    {documentTitle}
    position={chapter
      ? m["reader.topBar.chapterPosition"]({ chapter: chapter.number, current: currentPage, total: pageCount })
      : m["reader.topBar.position"]({ current: currentPage, total: pageCount })}
    compactPosition={m["reader.topBar.positionShort"]({ current: currentPage })}
    {chapters}
    {pageCount}
    {mode}
    {canOpenSettings}
    {canOpenGlossary}
    {terms}
    {canExport}
    {canRetranslateDocument}
    {study}
    {chapter}
    {onCommand}
  />
  <div class="flex flex-none items-center justify-end gap-1 sm:flex-1 sm:basis-top-bar-side">
    {#if canSwitchMode}
      <ModeSwitch {mode} onChange={onModeChange} />
    {/if}
  </div>
</header>
