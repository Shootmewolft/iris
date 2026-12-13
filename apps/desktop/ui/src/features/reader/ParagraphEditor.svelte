<script lang="ts">
  import { untrack } from "svelte";
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, FIELD_FONT, TextArea, TextField } from "../../shared/ui";
  import EditCard from "./EditCard.svelte";
  import type { ParagraphState } from "./types";
  import { EDIT_FAILURE, EDIT_FAILURE_MESSAGE, type EditFailure, type RetranslateOutcome } from "./edit-paragraph";

  interface Props {
    original: string;
    translation: string;
    edited: boolean;
    wick: ParagraphState;
    sourceLang: string;
    targetLang: string;
    onSave: (text: string) => Promise<boolean>;
    onRetranslate: (instruction: string) => Promise<RetranslateOutcome>;
    onRevert: () => Promise<boolean>;
    onClose: () => void;
  }

  let { original, translation, edited, wick, sourceLang, targetLang, onSave, onRetranslate, onRevert, onClose }: Props = $props();

  const EDITOR_ROWS = 5;
  const BUSY = {
    SAVING: "saving",
    RETRANSLATING: "retranslating",
    REVERTING: "reverting",
  } as const;
  type Busy = (typeof BUSY)[keyof typeof BUSY];

  let text = $state(untrack(() => translation));
  let instruction = $state("");
  let busy = $state<Busy | undefined>(undefined);
  let failure = $state<EditFailure | undefined>(undefined);

  const noteId = $props.id();

  async function save() {
    if (text.trim() === "") {
      failure = EDIT_FAILURE.EMPTY;
      return;
    }
    busy = BUSY.SAVING;
    const saved = await onSave(text);
    busy = undefined;
    if (saved) {
      onClose();
    } else {
      failure = EDIT_FAILURE.SAVE;
    }
  }

  async function retranslate() {
    busy = BUSY.RETRANSLATING;
    failure = undefined;
    const outcome = await onRetranslate(instruction);
    busy = undefined;
    if ("text" in outcome) {
      text = outcome.text;
    } else {
      failure = outcome.failure;
    }
  }

  async function revert() {
    busy = BUSY.REVERTING;
    const reverted = await onRevert();
    busy = undefined;
    if (reverted) {
      onClose();
    } else {
      failure = EDIT_FAILURE.SAVE;
    }
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void save();
  }
</script>

<EditCard label={m["reader.edit.title"]()} {wick} {onClose}>
  <form class="flex flex-col gap-5" onsubmit={submit} novalidate>
    <div class="flex flex-col gap-2">
      <span class="text-label font-semibold">{m["reader.edit.original"]()}</span>
      <p class="m-0 font-book text-original text-accent-strong italic" lang={sourceLang}>{original}</p>
    </div>

    <TextArea
      label={m["reader.edit.yours"]()}
      bind:value={text}
      rows={EDITOR_ROWS}
      font={FIELD_FONT.BOOK}
      lang={targetLang}
      disabled={busy !== undefined}
      describedBy={noteId}
    />

    <div class="flex flex-wrap items-end gap-3">
      <div class="min-w-0 flex-1">
        <TextField
          label={m["reader.edit.instruction"]()}
          bind:value={instruction}
          placeholder={m["reader.edit.instructionPlaceholder"]()}
          disabled={busy !== undefined}
        />
      </div>
      <Button variant={BUTTON_VARIANT.SECONDARY} disabled={busy !== undefined} onclick={() => void retranslate()}>
        {m["reader.edit.retranslate"]()}
      </Button>
    </div>

    <p class="m-0 min-h-5 text-label text-muted" aria-live="polite">
      {#if busy === BUSY.RETRANSLATING}{m["reader.edit.retranslating"]()}{/if}
    </p>
    {#if failure}
      <p class="m-0 text-ui text-error-ink" role="alert">{EDIT_FAILURE_MESSAGE[failure]()}</p>
    {/if}

    <p class="m-0 text-label text-muted" id={noteId}>{m["reader.edit.note"]()}</p>

    <div class="flex flex-wrap items-center justify-end gap-4">
      {#if edited}
        <span class="me-auto">
          <Button variant={BUTTON_VARIANT.TEXT} disabled={busy !== undefined} onclick={() => void revert()}>
            {m["reader.edit.revert"]()}
          </Button>
        </span>
      {/if}
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onClose}>{m["reader.edit.cancel"]()}</Button>
      <Button type="submit" size={BUTTON_SIZE.REGULAR} disabled={busy !== undefined}>{m["reader.edit.save"]()}</Button>
    </div>
  </form>
</EditCard>
