<script lang="ts">
  import { formatSeconds, m } from "../../shared/i18n";
  import { formatPercent, formatRelativeDay } from "../../shared/i18n/format";
  import { isActivationKey } from "../../shared/keyboard/keys";
  import { BUTTON_VARIANT, Button, Wick } from "../../shared/ui";
  import HighlightedText from "../notes/HighlightedText.svelte";
  import { TEXT_SIDE, selectionWithin, type ParagraphNotes, type SelectionAnchor } from "../notes/notes-model";
  import {
    PARAGRAPH_CLASS,
    PARAGRAPH_DISPLAY,
    TEXT_DISPLAY_CLASS,
    TEXT_KIND_CLASS,
    TEXT_TAG,
  } from "./paragraph-style";
  import { BLOCK_KIND, PARAGRAPH_FAILURE, PARAGRAPH_STATE, type ParagraphFailure, type ParagraphState, type ReaderParagraph } from "./types";

  interface Props {
    paragraph: ReaderParagraph;
    sourceLang: string;
    targetLang: string;
    wickAnimated?: boolean;
    developerMode?: boolean;
    focused?: boolean;
    paired?: boolean;
    onHover?: (paragraphId: string | undefined) => void;
    originalOpen?: boolean;
    onRetry: (paragraphId: string) => void;
    onTranslateBasic?: (paragraphId: string) => void;
    onEdit?: (paragraphId: string) => void;
    onAddToGlossary?: (paragraphId: string) => void;
    notes?: ParagraphNotes;
    onNote?: (paragraphId: string, selection: SelectionAnchor | undefined) => void;
    onOpenNote?: (noteId: number) => void;
  }

  let {
    paragraph,
    sourceLang,
    targetLang,
    wickAnimated = true,
    developerMode = false,
    focused = false,
    paired = false,
    onHover,
    originalOpen = $bindable(false),
    onRetry,
    onTranslateBasic,
    onEdit,
    onAddToGlossary,
    notes,
    onNote,
    onOpenNote,
  }: Props = $props();

  const TRANSLATION_VISIBLE_STATES: ReadonlySet<ParagraphState> = new Set([
    PARAGRAPH_STATE.TRANSLATED,
    PARAGRAPH_STATE.EDITED,
    PARAGRAPH_STATE.STALE,
  ]);

  const MILLISECONDS_PER_SECOND = 1_000;

  const FAILURE_MESSAGE: Record<ParagraphFailure, () => string> = {
    [PARAGRAPH_FAILURE.ENGINE_UNAVAILABLE]: () => m["reader.paragraph.failure.engineUnavailable"](),
    [PARAGRAPH_FAILURE.TIMEOUT]: () => m["reader.paragraph.failure.timeout"](),
    [PARAGRAPH_FAILURE.INVALID_OUTPUT]: () => m["reader.paragraph.failure.invalidOutput"](),
    [PARAGRAPH_FAILURE.REJECTED]: () => m["reader.paragraph.failure.rejected"](),
    [PARAGRAPH_FAILURE.STORAGE]: () => m["reader.paragraph.failure.storage"](),
  };

  function failureMessage(failure: ParagraphFailure | undefined): string {
    return failure === undefined ? m["reader.paragraph.error"]() : FAILURE_MESSAGE[failure]();
  }

  function editedNote(editedAt: number | undefined): string {
    return editedAt === undefined
      ? m["reader.paragraph.editedNote"]()
      : m["reader.paragraph.editedAgo"]({ ago: formatRelativeDay(new Date(editedAt * MILLISECONDS_PER_SECOND), new Date()) });
  }

  let root: HTMLDivElement | undefined = $state();

  $effect(() => {
    if (focused) {
      root?.focus();
    }
  });

  const originalId = $props.id();
  const ocrCheckId = `${originalId}-ocr`;
  const translation = $derived(
    paragraph.kind !== BLOCK_KIND.CODE && TRANSLATION_VISIBLE_STATES.has(paragraph.state)
      ? paragraph.translatedText
      : undefined,
  );
  const display = $derived(translation === undefined ? PARAGRAPH_DISPLAY.SOURCE : PARAGRAPH_DISPLAY.TRANSLATION);
  const showsOriginal = $derived(translation !== undefined && originalOpen);

  function selectedInside(): SelectionAnchor | undefined {
    return root ? selectionWithin(root, window.getSelection()) : undefined;
  }

  function toggleOriginal() {
    if (onNote && selectedInside()) {
      originalOpen = true;
      return;
    }
    originalOpen = !originalOpen;
  }

  function toggleOriginalFromKeyboard(event: KeyboardEvent) {
    if (!isActivationKey(event.key)) {
      return;
    }
    event.preventDefault();
    toggleOriginal();
  }
</script>

{#if paragraph.kind === BLOCK_KIND.CODE}
  <div
    bind:this={root}
    class={[PARAGRAPH_CLASS.block, focused && PARAGRAPH_CLASS.focused]}
    tabindex="-1"
  >
    <span class={PARAGRAPH_CLASS.wickSpace} aria-hidden="true"></span>
    <pre class={PARAGRAPH_CLASS.code} lang={sourceLang}><code>{paragraph.sourceText}</code></pre>
  </div>
{:else}
  <div
    bind:this={root}
    class={[
      PARAGRAPH_CLASS.block,
      showsOriginal && PARAGRAPH_CLASS.openBlock,
      paragraph.state === PARAGRAPH_STATE.ERROR && PARAGRAPH_CLASS.errorBlock,
      focused && PARAGRAPH_CLASS.focused,
      paired && PARAGRAPH_CLASS.paired,
    ]}
    data-paired={paired}
    tabindex="-1"
    role="group"
    aria-describedby={paragraph.lowOcrConfidence === undefined ? undefined : ocrCheckId}
    onmouseenter={() => onHover?.(paragraph.id)}
    onmouseleave={() => onHover?.(undefined)}
  >
    <Wick state={paragraph.state} animated={wickAnimated} />
    <div class={PARAGRAPH_CLASS.content}>
      <svelte:element
        this={TEXT_TAG[paragraph.kind]}
        class={[PARAGRAPH_CLASS.text, TEXT_KIND_CLASS[paragraph.kind], TEXT_DISPLAY_CLASS[display]]}
      >
        {#if translation !== undefined}
          <span
            role="button"
            tabindex="0"
            class={PARAGRAPH_CLASS.toggle}
            lang={targetLang}
            aria-expanded={originalOpen}
            aria-controls={originalId}
            onclick={toggleOriginal}
            data-text-side={TEXT_SIDE.TRANSLATION}
            onkeydown={toggleOriginalFromKeyboard}><HighlightedText text={translation} marks={notes?.translation} /></span
          >
        {:else}
          <span lang={sourceLang} data-text-side={TEXT_SIDE.ORIGINAL}><HighlightedText text={paragraph.sourceText} marks={notes?.original} /></span>
        {/if}
      </svelte:element>

      {#if showsOriginal}
        <p class={PARAGRAPH_CLASS.original} id={originalId} lang={sourceLang} data-text-side={TEXT_SIDE.ORIGINAL}>
          <HighlightedText text={paragraph.sourceText} marks={notes?.original} />
        </p>
        <div class={PARAGRAPH_CLASS.openActions} role="group" aria-label={m["reader.paragraph.actions"]()}>
          {#if onEdit}
            <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onEdit(paragraph.id)}>{m["reader.paragraph.edit"]()}</Button>
          {/if}
          <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onRetry(paragraph.id)}>{m["reader.paragraph.retranslate"]()}</Button>
          {#if onAddToGlossary}
            <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onAddToGlossary(paragraph.id)}>
              {m["reader.paragraph.addToGlossary"]()}
            </Button>
          {/if}
          {#if onNote}
            <Button variant={BUTTON_VARIANT.TEXT} onmousedown={(event) => event.preventDefault()} onclick={() => onNote(paragraph.id, selectedInside())}>
              {m["reader.paragraph.note"]()}
            </Button>
          {/if}
        </div>
      {/if}

      {#if paragraph.lowOcrConfidence !== undefined}
        <span id={ocrCheckId} role="note" class={PARAGRAPH_CLASS.ocrCheck}>
          {m["reader.paragraph.ocrCheck"]({ confidence: formatPercent(paragraph.lowOcrConfidence) })}
        </span>
      {/if}

      {#each notes?.notes ?? [] as note (note.id)}
        <button
          type="button"
          class={[PARAGRAPH_CLASS.note, "self-start text-start underline decoration-dashed underline-offset-4 hover:text-accent-strong"]}
          aria-label={m["notes.paragraph.editLabel"]({ note: note.text })}
          onclick={() => onOpenNote?.(note.id)}>{m["notes.paragraph.inline"]({ note: note.text })}</button
        >
      {/each}

      {#if developerMode && translation !== undefined && paragraph.provenance}
        <span class={PARAGRAPH_CLASS.provenance}>
          {m["reader.paragraph.provenance"]({
            engine: paragraph.provenance.engine,
            prompt: paragraph.provenance.promptVersion,
            time: formatSeconds(paragraph.provenance.durationMs),
          })}
        </span>
      {/if}

      {#if paragraph.state === PARAGRAPH_STATE.EDITED}
        <span class={PARAGRAPH_CLASS.note}>{editedNote(paragraph.editedAt)}</span>
      {:else if paragraph.state === PARAGRAPH_STATE.STALE}
        <span class={PARAGRAPH_CLASS.note}>{m["reader.paragraph.staleNote"]()}</span>
      {:else if paragraph.state === PARAGRAPH_STATE.ERROR}
        <span class={PARAGRAPH_CLASS.errorMessage}>{failureMessage(paragraph.failure)}</span>
        <div class={PARAGRAPH_CLASS.actions}>
          <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onRetry(paragraph.id)}>
            {m["reader.paragraph.retry"]()}
          </Button>
          {#if onTranslateBasic}
            <Button variant={BUTTON_VARIANT.TEXT} onclick={() => onTranslateBasic(paragraph.id)}>
              {m["reader.paragraph.translateBasic"]()}
            </Button>
          {/if}
        </div>
      {/if}
    </div>
  </div>
{/if}
