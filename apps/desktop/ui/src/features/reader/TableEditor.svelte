<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, TextField } from "../../shared/ui";
  import EditCard from "./EditCard.svelte";
  import { EDIT_FAILURE, EDIT_FAILURE_MESSAGE, type EditFailure, type RetranslateOutcome } from "./edit-paragraph";
  import { bodyRows, headerRows, parseTableGrid, type TableGrid } from "./table-grid";
  import type { ParagraphState, ReaderTable } from "./types";

  interface Props {
    table: ReaderTable;
    edited: boolean;
    wick: ParagraphState;
    sourceLang: string;
    targetLang: string;
    onSave: (text: string) => Promise<boolean>;
    onRetranslate: (instruction: string) => Promise<RetranslateOutcome>;
    onRevert: () => Promise<boolean>;
    onClose: () => void;
  }

  let { table, edited, wick, sourceLang, targetLang, onSave, onRetranslate, onRevert, onClose }: Props = $props();

  const BUSY = {
    SAVING: "saving",
    RETRANSLATING: "retranslating",
    REVERTING: "reverting",
  } as const;
  type Busy = (typeof BUSY)[keyof typeof BUSY];

  let instruction = $state("");
  let proposal = $state<{ json: string; grid: TableGrid } | undefined>(undefined);
  let busy = $state<Busy | undefined>(undefined);
  let failure = $state<EditFailure | undefined>(undefined);

  const previewId = $props.id();
  const shown = $derived(proposal?.grid ?? table.translation ?? table.source);

  async function retranslate() {
    busy = BUSY.RETRANSLATING;
    failure = undefined;
    const outcome = await onRetranslate(instruction);
    busy = undefined;
    if (!("text" in outcome)) {
      failure = outcome.failure;
      return;
    }
    const grid = parseTableGrid(outcome.text);
    if (grid === undefined) {
      failure = EDIT_FAILURE.SAVE;
      return;
    }
    proposal = { json: outcome.text, grid };
  }

  async function save() {
    if (proposal === undefined) {
      return;
    }
    busy = BUSY.SAVING;
    const saved = await onSave(proposal.json);
    busy = undefined;
    if (saved) {
      onClose();
    } else {
      failure = EDIT_FAILURE.SAVE;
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

<EditCard label={m["reader.editTable.title"]()} {wick} {onClose}>
  <form class="flex flex-col gap-5" onsubmit={submit} novalidate>
    <div class="overflow-x-auto">
      <table class="w-full border-collapse font-book text-book" aria-labelledby={previewId} lang={proposal || table.translation ? targetLang : sourceLang}>
        <caption id={previewId} class="pb-2 text-start font-ui text-label font-semibold">{m["reader.editTable.preview"]()}</caption>
        <thead>
          {#each headerRows(shown) as row, rowIndex (rowIndex)}
            <tr class="border-b border-rule">
              {#each row as cell, cellIndex (cellIndex)}
                <th scope="col" class="px-3 py-2 text-start font-semibold">{cell.text}</th>
              {/each}
            </tr>
          {/each}
        </thead>
        <tbody>
          {#each bodyRows(shown) as row, rowIndex (rowIndex)}
            <tr class="border-b border-rule">
              {#each row as cell, cellIndex (cellIndex)}
                <td class="px-3 py-2">{cell.text}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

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

    <div class="flex flex-wrap items-center justify-end gap-4">
      {#if edited}
        <span class="me-auto">
          <Button variant={BUTTON_VARIANT.TEXT} disabled={busy !== undefined} onclick={() => void revert()}>
            {m["reader.edit.revert"]()}
          </Button>
        </span>
      {/if}
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onClose}>{m["reader.edit.cancel"]()}</Button>
      <Button type="submit" size={BUTTON_SIZE.REGULAR} disabled={busy !== undefined || proposal === undefined}>
        {m["reader.edit.save"]()}
      </Button>
    </div>
  </form>
</EditCard>
