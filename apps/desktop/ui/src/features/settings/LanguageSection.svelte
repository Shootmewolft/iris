<script lang="ts">
  import { languageName, locales, m } from "../../shared/i18n";
  import { Select } from "../../shared/ui";
  import SettingRow from "./SettingRow.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import { SETTING_ROW, SOURCE_AUTO, type SettingRow as Row } from "./settings-rows";
  import { UI_LANGUAGE_SYSTEM, type ReaderSettings } from "./types";

  interface Props {
    shown: ReadonlySet<Row>;
    settings: ReaderSettings;
    targetLanguages: readonly string[];
    sourceLang: string | null;
    sourceFailed: boolean;
    onReader: (settings: ReaderSettings) => void;
    onSource: (sourceLang: string | null) => void;
  }

  let { shown, settings, targetLanguages, sourceLang, sourceFailed, onReader, onSource }: Props = $props();

  const uiLanguageOptions = $derived([
    { value: UI_LANGUAGE_SYSTEM, label: m["settings.uiLanguage.system"]() },
    ...locales.map((code) => ({ value: code, label: languageName(code) })),
  ]);
  const targetOptions = $derived(targetLanguages.map((code) => ({ value: code, label: languageName(code) })));
  const sourceOptions = $derived([{ value: SOURCE_AUTO, label: m["settings.source.auto"]() }, ...targetOptions]);
</script>

<SettingsSection title={m["settings.section.language"]()}>
  {#if shown.has(SETTING_ROW.UI_LANGUAGE)}
    <SettingRow title={m["settings.uiLanguage.title"]()} hint={m["settings.uiLanguage.hint"]()}>
      <Select
        label={m["settings.uiLanguage.title"]()}
        labelHidden
        options={uiLanguageOptions}
        value={settings.uiLanguage}
        onChange={(uiLanguage) => onReader({ ...settings, uiLanguage })}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.TARGET)}
    <SettingRow title={m["settings.target.title"]()} hint={m["settings.target.hint"]()}>
      <Select
        label={m["settings.target.title"]()}
        labelHidden
        options={targetOptions}
        value={settings.targetLang}
        onChange={(targetLang) => onReader({ ...settings, targetLang })}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.SOURCE)}
    <SettingRow
      title={m["settings.source.title"]()}
      hint={m["settings.source.hint"]()}
      error={sourceFailed ? m["settings.saveFailed"]() : undefined}
    >
      <Select
        label={m["settings.source.title"]()}
        labelHidden
        options={sourceOptions}
        value={sourceLang ?? SOURCE_AUTO}
        onChange={(value) => onSource(value === SOURCE_AUTO ? null : value)}
      />
    </SettingRow>
  {/if}
</SettingsSection>
