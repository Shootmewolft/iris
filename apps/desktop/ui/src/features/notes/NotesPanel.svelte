<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_VARIANT, Button, Dialog } from "../../shared/ui";
  import { HIGHLIGHT_LABEL, HIGHLIGHT_SWATCH_CLASS, TEXT_SIDE, type NoteEntry } from "./notes-model";

  interface Props {
    entries: readonly NoteEntry[];
    onGoTo: (entry: NoteEntry) => void;
    onEdit: (entry: NoteEntry) => void;
    onClose: () => void;
  }

  let { entries, onGoTo, onEdit, onClose }: Props = $props();

  const ID_SEPARATOR = "-";
  const baseId = $props.id();
  const describedId = (entryId: number) => [baseId, entryId].join(ID_SEPARATOR);
</script>

<Dialog title={m["notes.panel.title"]()} {onClose}>
  {#if entries.length === 0}
    <p class="m-0 font-ui text-ui leading-prose text-muted">{m["notes.panel.empty"]()}</p>
  {:else}
    <ul class="m-0 flex max-h-96 list-none flex-col overflow-y-auto p-0" aria-label={m["notes.panel.list"]()}>
      {#each entries as entry (entry.id)}
        <li class="flex items-start gap-2 border-t border-rule first:border-t-0">
          <button
            type="button"
            class="flex min-w-0 flex-1 flex-col items-start gap-1.5 rounded-piece px-2 py-3 text-start text-ink hover:bg-soft"
            aria-label={m["notes.panel.goTo"]({ page: entry.page })}
            aria-describedby={describedId(entry.id)}
            onclick={() => onGoTo(entry)}
          >
            <span class="flex flex-wrap items-center gap-2 font-ui text-label text-muted">
              {#if entry.color}
                <span class={["size-3 rounded-mark border-2", HIGHLIGHT_SWATCH_CLASS[entry.color]]} title={HIGHLIGHT_LABEL[entry.color]()} aria-hidden="true"></span>
              {/if}
              <span>{m["notes.panel.page"]({ page: entry.page })}</span>
              <span>
                {entry.side === TEXT_SIDE.ORIGINAL
                  ? m["notes.panel.inOriginal"]()
                  : entry.side === TEXT_SIDE.TRANSLATION
                    ? m["notes.panel.inTranslation"]()
                    : m["notes.panel.paragraph"]()}
              </span>
            </span>
            <span id={describedId(entry.id)} class="flex flex-col gap-1">
              {#if entry.quote !== undefined}
                <span class="font-book text-original text-accent-strong italic">{entry.quote}</span>
              {:else if entry.excerpt !== undefined}
                <span class="line-clamp-2 font-book text-original text-ink-soft">{entry.excerpt}</span>
              {/if}
              {#if entry.text !== ""}
                <span class="font-ui text-ui text-ink">{entry.text}</span>
              {/if}
              {#if entry.orphaned}
                <span class="font-ui text-label text-ember-ink">{m["notes.panel.orphaned"]()}</span>
              {/if}
            </span>
          </button>
          <span class="flex-none pt-2">
            <Button variant={BUTTON_VARIANT.TEXT} aria-label={m["notes.panel.editLabel"]({ page: entry.page })} onclick={() => onEdit(entry)}>
              {m["notes.panel.edit"]()}
            </Button>
          </span>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="flex justify-end">
    <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onClose}>{m["notes.panel.close"]()}</Button>
  </div>
</Dialog>
