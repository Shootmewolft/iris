<script lang="ts">
  import NoteDialog from "../notes/NoteDialog.svelte";
  import NotesPanel from "../notes/NotesPanel.svelte";
  import { NOTE_DIALOG, type ReaderStudyState } from "./study.svelte";

  interface Props {
    study: ReaderStudyState;
  }

  let { study }: Props = $props();
</script>

{#if study.dialog}
  {@const dialog = study.dialog}
  {@const entry = dialog.kind === NOTE_DIALOG.EDIT ? dialog.entry : undefined}
  {@const quote = dialog.kind === NOTE_DIALOG.EDIT ? dialog.entry.quote : dialog.selection?.quote}
  <NoteDialog
    title={study.dialogTitle(dialog)}
    {quote}
    initialText={entry?.text}
    initialColor={entry?.color}
    textRequired={quote === undefined}
    error={study.dialogError}
    onSave={(text, color) => void study.save(text, color)}
    onDelete={entry ? () => void study.remove() : undefined}
    onClose={() => study.closeDialog()}
  />
{/if}

{#if study.panelOpen}
  <NotesPanel
    entries={study.notes.entries}
    onGoTo={(entry) => {
      study.panelOpen = false;
      study.goTo(entry.section, entry.paragraphId, false);
    }}
    onEdit={(entry) => study.openEdit(entry)}
    onClose={() => (study.panelOpen = false)}
  />
{/if}
