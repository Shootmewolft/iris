<script lang="ts">
  import type { Snippet } from "svelte";
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, Dialog } from "../../shared/ui";
  import LibraryEntry from "./LibraryEntry.svelte";
  import { filterDocuments } from "./library-mapping";
  import type { LibraryDocument } from "./types";

  interface Props {
    documents: readonly LibraryDocument[];
    query?: string;
    now?: Date;
    onOpenDocument: () => void;
    onOpenSample?: () => void;
    onSelectDocument: (documentId: string) => void;
    onStartBackground?: (documentId: string) => void;
    onPauseBackground?: (documentId: string) => void;
    onExportDocument?: (documentId: string) => void;
    onRetranslateDocument?: (documentId: string) => void;
    onRetryDamaged?: (documentId: string) => void;
    onDeleteDocument?: (documentId: string) => void;
    notices?: Snippet;
    results?: Snippet;
  }

  let {
    documents,
    query = "",
    now = new Date(),
    onOpenDocument,
    onOpenSample,
    onSelectDocument,
    onStartBackground,
    onPauseBackground,
    onExportDocument,
    onRetranslateDocument,
    onRetryDamaged,
    onDeleteDocument,
    notices,
    results,
  }: Props = $props();

  const CONFIRMATION = {
    DELETE: "delete",
    RETRANSLATE: "retranslate",
  } as const;

  type Confirmation = (typeof CONFIRMATION)[keyof typeof CONFIRMATION];

  const CONFIRMATION_TEXT = {
    [CONFIRMATION.DELETE]: {
      title: (title: string) => m["library.delete.title"]({ title }),
      body: () => m["library.delete.body"](),
      confirm: () => m["library.delete.confirm"](),
    },
    [CONFIRMATION.RETRANSLATE]: {
      title: (title: string) => m["library.retranslate.title"]({ title }),
      body: () => m["library.retranslate.body"](),
      confirm: () => m["library.retranslate.confirm"](),
    },
  } as const satisfies Record<Confirmation, { title: (title: string) => string; body: () => string; confirm: () => string }>;

  let confirming = $state<{ kind: Confirmation; document: LibraryDocument } | null>(null);

  function ask(kind: Confirmation, documentId: string) {
    const document = documents.find((entry) => entry.id === documentId);
    if (document) {
      confirming = { kind, document };
    }
  }

  function confirm() {
    if (confirming === null) {
      return;
    }
    const { kind, document } = confirming;
    confirming = null;
    const act = kind === CONFIRMATION.DELETE ? onDeleteDocument : onRetranslateDocument;
    act?.(document.id);
  }

  const EMPTY_WICK_HEIGHT_CLASSES = ["h-10", "h-16", "h-12"] as const;
  const isEmpty = $derived(documents.length === 0);
  const visible = $derived(filterDocuments(documents, query));
</script>

<div class="flex w-full max-w-library flex-col gap-10 text-ink">
  <div class="flex flex-wrap items-end justify-between gap-6">
    <h1 class="m-0 font-book text-library-title font-medium tracking-library-title">{m["library.title"]()}</h1>
    {#if !isEmpty}
      <div class="flex flex-wrap items-center gap-4">
        <span class="text-ui text-muted">{m["library.dropHint"]()}</span>
        <Button onclick={onOpenDocument}>{m["library.open"]()}</Button>
      </div>
    {/if}
  </div>

  {#if notices}
    {@render notices()}
  {/if}

  {#if isEmpty}
    <section class="flex flex-col items-center gap-wick-gap border-y border-rule px-8 py-18 text-center">
      <div class="flex h-16 items-end gap-2.5" aria-hidden="true">
        {#each EMPTY_WICK_HEIGHT_CLASSES as heightClass, index (index)}
          <span class={["w-wick border-s-3 border-dotted border-unlit", heightClass]}></span>
        {/each}
      </div>
      <h2 class="m-0 font-book text-section leading-title font-normal">{m["library.empty.title"]()}</h2>
      <p class="m-0 max-w-empty-text text-ui-large leading-prose text-muted">{m["library.empty.body"]()}</p>
      <div class="flex flex-wrap justify-center gap-3">
        <Button size={BUTTON_SIZE.LARGE} onclick={onOpenDocument}>{m["library.open"]()}</Button>
        {#if onOpenSample}
          <Button size={BUTTON_SIZE.LARGE} variant={BUTTON_VARIANT.SECONDARY} onclick={onOpenSample}>{m["library.sample"]()}</Button>
        {/if}
      </div>
    </section>
  {:else}
    {#if visible.length > 0}
      <ul class="m-0 list-none border-b border-rule p-0" aria-label={m["library.list.label"]()}>
        {#each visible as document (document.id)}
          <li class="border-t border-rule">
            <LibraryEntry
              {document}
              {now}
              onSelect={onSelectDocument}
              {onStartBackground}
              {onPauseBackground}
              onExport={onExportDocument}
              onRetranslate={onRetranslateDocument ? (documentId) => ask(CONFIRMATION.RETRANSLATE, documentId) : undefined}
              onDelete={onDeleteDocument ? (documentId) => ask(CONFIRMATION.DELETE, documentId) : undefined}
              {onRetryDamaged}
            />
          </li>
        {/each}
      </ul>
    {:else}
      <p class="m-0 border-y border-rule py-7 text-ui text-muted" role="status">{m["library.filter.empty"]()}</p>
    {/if}
    {#if results}
      {@render results()}
    {/if}
  {/if}
</div>

{#if confirming}
  {@const text = CONFIRMATION_TEXT[confirming.kind]}
  <Dialog title={text.title(confirming.document.title)} onClose={() => (confirming = null)}>
    <p class="m-0 text-ui leading-prose text-muted">{text.body()}</p>
    <div class="flex flex-wrap justify-end gap-3">
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={() => (confirming = null)}>{m["library.dialog.cancel"]()}</Button>
      <Button onclick={confirm}>{text.confirm()}</Button>
    </div>
  </Dialog>
{/if}
