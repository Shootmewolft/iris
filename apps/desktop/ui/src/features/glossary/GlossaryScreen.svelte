<script lang="ts">
  import { m } from "../../shared/i18n";
  import { commands } from "../../shared/ipc";
  import { Callout } from "../../shared/ui";
  import { globalTabLabel, requeuedLabel } from "./glossary-labels";
  import {
    EMPTY_TERM,
    TERM_SCOPE,
    rowsInScope,
    rowsMatching,
    toDocumentNumber,
    valuesOf,
    type GlossaryRow,
    type TermScope,
    type TermValues,
  } from "./glossary-mapping";
  import { GlossaryState } from "./glossary.svelte";
  import GlossaryTable from "./GlossaryTable.svelte";
  import { CARD_CLASS, TAB_CLASS } from "./glossary-style";
  import TermForm from "./TermForm.svelte";

  interface Props {
    documentId: string | null;
    query: string;
    documentTitle?: string;
  }

  let { documentId, query, documentTitle = "" }: Props = $props();

  const glossary = new GlossaryState();
  const NEW_TERM_KEY = "new";
  const NOTHING_REQUEUED = 0;
  const GLOBAL_ONLY: readonly TermScope[] = [TERM_SCOPE.GLOBAL];
  const BOTH_SCOPES: readonly TermScope[] = [TERM_SCOPE.DOCUMENT, TERM_SCOPE.GLOBAL];

  const bookId = $derived(toDocumentNumber(documentId));
  const tabs = $derived<readonly TermScope[]>(bookId === null ? GLOBAL_ONLY : [TERM_SCOPE.GLOBAL, TERM_SCOPE.DOCUMENT]);

  let chosenTab = $state<TermScope | undefined>(undefined);
  let editing = $state<GlossaryRow | undefined>(undefined);
  let busy = $state(false);
  let formKey = $state(0);

  $effect(() => {
    void glossary.load(bookId);
  });

  const tab = $derived(chosenTab !== undefined && tabs.includes(chosenTab) ? chosenTab : bookId === null ? TERM_SCOPE.GLOBAL : TERM_SCOPE.DOCUMENT);
  const visibleRows = $derived(rowsMatching(rowsInScope(glossary.rows, tab), query));

  let foundTitle = $state("");

  $effect(() => {
    const id = bookId;
    if (id === null || documentTitle !== "") {
      return;
    }
    void commands.libraryList().then((documents) => {
      const document = documents.find((entry) => entry.id === id);
      foundTitle = document ? (document.title ?? document.fileName) : "";
    });
  });

  const bookTitle = $derived(documentTitle || foundTitle || m["glossary.tabBook"]());

  const TAB_LABEL: Record<TermScope, () => string> = {
    [TERM_SCOPE.GLOBAL]: () => globalTabLabel(rowsInScope(glossary.rows, TERM_SCOPE.GLOBAL).length),
    [TERM_SCOPE.DOCUMENT]: () => bookTitle,
  };

  async function submit(values: TermValues) {
    busy = true;
    const saved = await glossary.save(bookId, values, editing);
    busy = false;
    if (saved) {
      editing = undefined;
      formKey += 1;
    }
  }

  async function remove(row: GlossaryRow) {
    busy = true;
    await glossary.remove(bookId, row);
    busy = false;
    if (editing?.id === row.id) {
      editing = undefined;
    }
  }
</script>

<div class="mx-auto flex w-full max-w-library flex-col gap-9 px-4 pb-16 font-ui text-ink sm:px-7">
  <div class="flex flex-wrap items-end justify-between gap-6">
    <div class="flex flex-col gap-2.5">
      <h1 class="m-0 font-book text-library-title font-medium tracking-library-title">{m["glossary.title"]()}</h1>
      <p class="m-0 max-w-130 text-ui-large leading-prose text-muted">{m["glossary.intro"]()}</p>
    </div>
    <div class={TAB_CLASS.list} role="tablist" aria-label={m["glossary.tabs"]()}>
      {#each tabs as option (option)}
        <button
          type="button"
          role="tab"
          class={[TAB_CLASS.base, option === tab ? TAB_CLASS.active : TAB_CLASS.idle]}
          aria-selected={option === tab}
          onclick={() => (chosenTab = option)}
        >
          {TAB_LABEL[option]()}
        </button>
      {/each}
    </div>
  </div>

  {#if glossary.failed}
    <Callout title={m["glossary.title"]()} body={m["glossary.error.load"]()} actionLabel={m["glossary.error.retry"]()} onAction={() => void glossary.load(bookId)} />
  {:else}
    <div class={CARD_CLASS}>
      {#key editing?.id ?? `${NEW_TERM_KEY}-${formKey}`}
        <TermForm
          initial={editing ? valuesOf(editing) : { ...EMPTY_TERM, scope: tab }}
          submitLabel={editing ? m["glossary.form.update"]() : m["glossary.form.add"]()}
          scopes={bookId === null ? GLOBAL_ONLY : BOTH_SCOPES}
          {busy}
          onSubmit={(values) => void submit(values)}
          onCancel={editing ? () => (editing = undefined) : undefined}
        />
      {/key}
    </div>

    <p class="sr-only" aria-live="polite">
      {#if glossary.recentChange}
        {glossary.recentChange.requeued > NOTHING_REQUEUED ? requeuedLabel(glossary.recentChange.requeued) : m["glossary.change.saved"]()}
      {/if}
    </p>
    {#if glossary.saveFailed}
      <p class="m-0 text-ui text-error-ink" role="alert">{m["glossary.error.save"]()}</p>
    {/if}

    {#if glossary.loaded}
      <GlossaryTable
        rows={visibleRows}
        sourceLang={glossary.sourceLang}
        targetLang={glossary.targetLang}
        recentChange={glossary.recentChange}
        onEdit={(row) => (editing = row)}
        onDelete={(row) => void remove(row)}
      />
    {/if}
  {/if}
</div>
