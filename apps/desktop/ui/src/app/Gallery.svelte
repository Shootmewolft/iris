<script lang="ts">
  import {
    GALLERY_DOCUMENTS,
    GALLERY_DOCUMENT_TITLE,
    GALLERY_ENGINE,
    GALLERY_PARAGRAPHS,
    GALLERY_PICKED_GGUF,
    GALLERY_SECTION,
    GALLERY_SERVERS,
    GALLERY_SOURCE_LANG,
    GALLERY_TARGET_LANG,
    GALLERY_TARGET_LANGUAGES,
  } from "./gallery-fixtures";
  import { ENGINE_SETUP_ERROR, EngineSetup } from "../features/engines";
  import { LibraryView } from "../features/library";
  import { PARAGRAPH_STATE, ReaderView, type ReaderParagraph } from "../features/reader";
  import { m } from "../shared/i18n";
  import { THEME_PREFERENCE, themeState, type ThemePreference } from "../shared/theme";
  import { Select } from "../shared/ui";

  const THEME_LABEL: Record<ThemePreference, () => string> = {
    [THEME_PREFERENCE.SYSTEM]: () => m["app.theme.system"](),
    [THEME_PREFERENCE.LIGHT]: () => m["app.theme.light"](),
    [THEME_PREFERENCE.SEPIA]: () => m["app.theme.sepia"](),
    [THEME_PREFERENCE.DARK]: () => m["app.theme.dark"](),
  };
  const THEME_PREFERENCES: readonly ThemePreference[] = Object.values(THEME_PREFERENCE);
  const themeOptions = THEME_PREFERENCES.map((value) => ({ value, label: THEME_LABEL[value]() }));

  let selectedTheme = $state<string>(themeState.preference);
  let paragraphs = $state<ReaderParagraph[]>([...GALLERY_PARAGRAPHS]);
  let currentPage = $state(GALLERY_SECTION.currentPage);
  let ggufPath = $state("");
  let targetLang = $state(GALLERY_TARGET_LANG);

  const section = $derived({ ...GALLERY_SECTION, currentPage });

  $effect(() => themeState.watchSystemScheme());

  $effect(() => {
    const preference = THEME_PREFERENCES.find((value) => value === selectedTheme);
    if (preference) {
      themeState.setPreference(preference);
    }
  });

  $effect(() => {
    themeState.applyTo(document.documentElement);
  });

  function noop() {}

  function retryParagraph(paragraphId: string) {
    paragraphs = paragraphs.map((paragraph) =>
      paragraph.id === paragraphId ? { ...paragraph, state: PARAGRAPH_STATE.TRANSLATING } : paragraph,
    );
  }

  function pickGguf() {
    ggufPath = GALLERY_PICKED_GGUF;
  }
</script>

<div class="flex flex-col gap-14 bg-surface py-8 text-ink">
  <header class="flex flex-wrap items-end justify-between gap-6 px-7">
    <div>
      <h1 class="m-0 text-screen-title font-semibold tracking-screen-title">{m["app.gallery.title"]()}</h1>
      <p class="m-0 text-muted">{m["app.gallery.intro"]()}</p>
    </div>
    <div class="shrink grow-0 basis-field">
      <Select label={m["app.theme.label"]()} options={themeOptions} bind:value={selectedTheme} />
    </div>
  </header>

  <section class="border-t border-rule" aria-label={m["app.gallery.libraryEmpty"]()}>
    <h2 class="m-0 px-7 pt-4 text-label font-semibold text-muted">{m["app.gallery.libraryEmpty"]()}</h2>
    <LibraryView documents={[]} onOpenDocument={noop} onOpenSample={noop} onSelectDocument={noop} />
  </section>

  <section class="border-t border-rule" aria-label={m["app.gallery.library"]()}>
    <h2 class="m-0 px-7 pt-4 text-label font-semibold text-muted">{m["app.gallery.library"]()}</h2>
    <LibraryView documents={GALLERY_DOCUMENTS} onOpenDocument={noop} onSelectDocument={noop} />
  </section>

  <section class="border-t border-rule" aria-label={m["app.gallery.reader"]()}>
    <h2 class="m-0 px-7 pt-4 text-label font-semibold text-muted">{m["app.gallery.reader"]()}</h2>
    <ReaderView
      documentTitle={GALLERY_DOCUMENT_TITLE}
      {section}
      {paragraphs}
      sourceLang={GALLERY_SOURCE_LANG}
      targetLang={GALLERY_TARGET_LANG}
      engine={GALLERY_ENGINE}
      onBack={noop}
      onPreviousPage={() => (currentPage -= 1)}
      onNextPage={() => (currentPage += 1)}
      onRetryParagraph={retryParagraph}
    />
  </section>

  <section class="border-t border-rule" aria-label={m["app.gallery.engines"]()}>
    <h2 class="m-0 px-7 pt-4 text-label font-semibold text-muted">{m["app.gallery.engines"]()}</h2>
    <EngineSetup
      servers={GALLERY_SERVERS}
      targetLanguages={GALLERY_TARGET_LANGUAGES}
      bind:targetLang
      bind:ggufPath
      onConnect={noop}
      onPickGguf={pickGguf}
      onRescan={noop}
    />
  </section>

  <section class="border-t border-rule" aria-label={m["app.gallery.enginesError"]()}>
    <h2 class="m-0 px-7 pt-4 text-label font-semibold text-muted">{m["app.gallery.enginesError"]()}</h2>
    <EngineSetup
      servers={[]}
      targetLanguages={GALLERY_TARGET_LANGUAGES}
      targetLang={GALLERY_TARGET_LANG}
      error={ENGINE_SETUP_ERROR.SERVER_UNREACHABLE}
      onConnect={noop}
      onPickGguf={noop}
      onRescan={noop}
    />
  </section>
</div>
