<script lang="ts">
  import { untrack } from "svelte";
  import { m } from "../../shared/i18n";
  import { BUTTON_TYPE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { TERM_SCOPE, isBlankTerm, type TermScope, type TermValues } from "./glossary-mapping";
  import { FORM_CLASS } from "./glossary-style";

  interface Props {
    initial: TermValues;
    submitLabel: string;
    busy?: boolean;
    scopes?: readonly TermScope[];
    onSubmit: (values: TermValues) => void;
    onCancel?: () => void;
  }

  const ALL_SCOPES: readonly TermScope[] = [TERM_SCOPE.DOCUMENT, TERM_SCOPE.GLOBAL];

  let { initial, submitLabel, busy = false, scopes = ALL_SCOPES, onSubmit, onCancel }: Props = $props();

  const SCOPE_LABEL: Record<TermScope, () => string> = {
    [TERM_SCOPE.DOCUMENT]: () => m["glossary.form.scopeDocument"](),
    [TERM_SCOPE.GLOBAL]: () => m["glossary.form.scopeGlobal"](),
  };

  const start = untrack(() => initial);
  const offered = untrack(() => scopes);
  let source = $state(start.source);
  let translation = $state(start.translation);
  let keepOriginal = $state(start.keepOriginal);
  let scope = $state<string>(offered.includes(start.scope) ? start.scope : (offered[0] ?? TERM_SCOPE.GLOBAL));
  let blank = $state(false);

  const fieldId = $props.id();
  const sourceId = `${fieldId}-source`;
  const translationId = `${fieldId}-translation`;
  const scopeId = `${fieldId}-scope`;
  const keepId = `${fieldId}-keep`;

  function chosenScope(): TermScope {
    return scopes.find((option) => option === scope) ?? scopes[0] ?? TERM_SCOPE.GLOBAL;
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const values: TermValues = { source, translation, keepOriginal, scope: chosenScope() };
    blank = isBlankTerm(values);
    if (!blank) {
      onSubmit(values);
    }
  }
</script>

<form class={FORM_CLASS.form} onsubmit={submit} novalidate>
  <div class={FORM_CLASS.row}>
    <div class={FORM_CLASS.field}>
      <label class={FORM_CLASS.label} for={sourceId}>{m["glossary.form.source"]()}</label>
      <input id={sourceId} class={[FORM_CLASS.input, FORM_CLASS.original]} bind:value={source} spellcheck="false" />
    </div>
    <div class={FORM_CLASS.field}>
      <label class={FORM_CLASS.label} for={translationId}>{m["glossary.form.translation"]()}</label>
      <input id={translationId} class={FORM_CLASS.input} bind:value={translation} disabled={keepOriginal} spellcheck="false" />
    </div>
    <div class={FORM_CLASS.scopeField}>
      <label class={FORM_CLASS.label} for={scopeId}>{m["glossary.form.scope"]()}</label>
      <select id={scopeId} class={FORM_CLASS.select} bind:value={scope}>
        {#each scopes as option (option)}
          <option value={option}>{SCOPE_LABEL[option]()}</option>
        {/each}
      </select>
    </div>
    <div class={FORM_CLASS.check}>
      <input id={keepId} type="checkbox" class={FORM_CLASS.checkbox} bind:checked={keepOriginal} />
      <label for={keepId}>{m["glossary.form.keepOriginal"]()}</label>
    </div>
    <Button type={BUTTON_TYPE.SUBMIT} disabled={busy}>{submitLabel}</Button>
    {#if onCancel}
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onCancel}>{m["glossary.form.cancel"]()}</Button>
    {/if}
  </div>
  {#if blank}
    <p class="m-0 text-ui text-error-ink" role="alert">{m["glossary.form.blank"]()}</p>
  {/if}
</form>
