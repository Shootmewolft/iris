<script lang="ts">
  import { m } from "../../shared/i18n";
  import type { AdvancedSettingsDto, PromptInfoDto, SettingsLimitsDto, SkipKindDto } from "../../shared/ipc";
  import {
    BUTTON_SIZE,
    BUTTON_VARIANT,
    Button,
    CHECKBOX_SIZE,
    CheckboxRow,
    FIELD_FONT,
    NUMBER_FIELD_WIDTH,
    NumberField,
    TextArea,
  } from "../../shared/ui";
  import SettingRow from "./SettingRow.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import { INSTRUCTION_PLACEHOLDER, hasRequiredPlaceholders, instructionsToSave } from "./instructions";
  import { PROMPT_PROFILE, SETTING_ROW, SKIP_KIND, type SettingRow as Row } from "./settings-rows";

  interface Props {
    shown: ReadonlySet<Row>;
    values: AdvancedSettingsDto;
    limits: SettingsLimitsDto;
    prompt: PromptInfoDto;
    failedRow: Row | null;
    onChange: (row: Row, patch: Partial<AdvancedSettingsDto>) => void;
  }

  let { shown, values, limits, prompt, failedRow, onChange }: Props = $props();

  const INSTRUCTION_ROWS = 7;
  const SKIP_LABEL: Record<SkipKindDto, () => string> = {
    [SKIP_KIND.CODE]: () => m["settings.skip.code"](),
    [SKIP_KIND.FORMULA]: () => m["settings.skip.formula"](),
    [SKIP_KIND.URLS]: () => m["settings.skip.urls"](),
    [SKIP_KIND.BIBLIOGRAPHY]: () => m["settings.skip.bibliography"](),
  };
  const SKIP_KINDS = Object.values(SKIP_KIND) as SkipKindDto[];

  const saved = $derived(values.instructions ?? prompt.defaultInstructions);
  let edited = $state<string | null>(null);
  const draft = $derived(edited ?? saved);
  const fixed = $derived(prompt.profile === PROMPT_PROFILE.HY_MT);
  const valid = $derived(hasRequiredPlaceholders(draft));
  const dirty = $derived(draft !== saved);
  const READER_REQUEST_ROWS = 3;
  const savedRequest = $derived(values.readerRequest ?? "");
  let editedRequest = $state<string | null>(null);
  const requestDraft = $derived(editedRequest ?? savedRequest);
  const requestDirty = $derived(requestDraft.trim() !== savedRequest.trim());

  function saveFailure(row: Row): string | undefined {
    return failedRow === row ? m["settings.saveFailed"]() : undefined;
  }

  function toggleSkip(kind: SkipKindDto, checked: boolean) {
    const skip = checked ? [...values.skip.filter((each) => each !== kind), kind] : values.skip.filter((each) => each !== kind);
    onChange(SETTING_ROW.SKIP, { skip });
  }

  function saveInstructions() {
    onChange(SETTING_ROW.INSTRUCTIONS, { instructions: instructionsToSave(draft, prompt.defaultInstructions) });
    edited = null;
  }

  function saveReaderRequest() {
    const trimmed = requestDraft.trim();
    onChange(SETTING_ROW.INSTRUCTIONS, { readerRequest: trimmed === "" ? null : trimmed });
    editedRequest = null;
  }

  function clearReaderRequest() {
    editedRequest = null;
    onChange(SETTING_ROW.INSTRUCTIONS, { readerRequest: null });
  }

  function resetInstructions() {
    edited = null;
    onChange(SETTING_ROW.INSTRUCTIONS, { instructions: null });
  }
</script>

<SettingsSection title={m["settings.section.translation"]()}>
  {#if shown.has(SETTING_ROW.PACE)}
    <SettingRow title={m["settings.pace.title"]()} hint={m["settings.pace.hint"]()} error={saveFailure(SETTING_ROW.PACE)}>
      <div class="flex flex-wrap gap-4">
        <NumberField
          label={m["settings.lookAhead.label"]()}
          value={values.lookAhead}
          min={0}
          max={limits.maxLookAhead}
          width={NUMBER_FIELD_WIDTH.REGULAR}
          onChange={(lookAhead) => lookAhead !== null && onChange(SETTING_ROW.PACE, { lookAhead })}
        />
        <NumberField
          label={m["settings.contextParagraphs.label"]()}
          value={values.contextParagraphs}
          min={0}
          max={limits.maxContextParagraphs}
          width={NUMBER_FIELD_WIDTH.REGULAR}
          onChange={(contextParagraphs) => contextParagraphs !== null && onChange(SETTING_ROW.PACE, { contextParagraphs })}
        />
      </div>
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.INSTRUCTIONS)}
    <SettingRow
      title={m["settings.instructions.title"]()}
      hint={fixed ? m["settings.instructions.fixed"]() : m["settings.instructions.hint"]()}
      error={saveFailure(SETTING_ROW.INSTRUCTIONS)}
    >
      {#if fixed}
        <TextArea
          label={m["settings.instructions.title"]()}
          labelHidden
          readonly
          value={prompt.fixedTemplate}
          rows={INSTRUCTION_ROWS}
          font={FIELD_FONT.MONO}
        />
        <TextArea
          label={m["settings.readerRequest.label"]()}
          bind:value={() => requestDraft, (text) => (editedRequest = text)}
          rows={READER_REQUEST_ROWS}
        />
        <div class="flex flex-wrap gap-3">
          <Button size={BUTTON_SIZE.COMPACT} disabled={!requestDirty} onclick={saveReaderRequest}>{m["settings.readerRequest.save"]()}</Button>
          <Button
            variant={BUTTON_VARIANT.SECONDARY}
            size={BUTTON_SIZE.COMPACT}
            disabled={values.readerRequest === null && editedRequest === null}
            onclick={clearReaderRequest}>{m["settings.readerRequest.clear"]()}</Button
          >
        </div>
      {:else}
        <TextArea
          label={m["settings.instructions.title"]()}
          labelHidden
          bind:value={() => draft, (text) => (edited = text)}
          rows={INSTRUCTION_ROWS}
          font={FIELD_FONT.MONO}
        />
        {#if !valid}
          <p class="text-label text-error-ink">
            {m["settings.instructions.required"]({
              glossary: INSTRUCTION_PLACEHOLDER.GLOSSARY,
              context: INSTRUCTION_PLACEHOLDER.CONTEXT,
            })}
          </p>
        {/if}
        <div class="flex flex-wrap gap-3">
          <Button size={BUTTON_SIZE.COMPACT} disabled={!dirty || !valid} onclick={saveInstructions}>{m["settings.instructions.save"]()}</Button>
          <Button
            variant={BUTTON_VARIANT.SECONDARY}
            size={BUTTON_SIZE.COMPACT}
            disabled={values.instructions === null && !dirty}
            onclick={resetInstructions}>{m["settings.instructions.reset"]()}</Button
          >
        </div>
      {/if}
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.SKIP)}
    <SettingRow title={m["settings.skip.title"]()} hint={m["settings.skip.hint"]()} error={saveFailure(SETTING_ROW.SKIP)}>
      <div class="flex flex-wrap gap-x-6 gap-y-2">
        {#each SKIP_KINDS as kind (kind)}
          <CheckboxRow
            label={SKIP_LABEL[kind]()}
            size={CHECKBOX_SIZE.COMPACT}
            checked={values.skip.includes(kind)}
            onChange={(checked) => toggleSkip(kind, checked)}
          />
        {/each}
      </div>
    </SettingRow>
  {/if}
</SettingsSection>
