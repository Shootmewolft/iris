<script lang="ts">
  import { m } from "../../shared/i18n";
  import { TEXT_SIZE, THEME_PREFERENCE, type TextSize, type ThemePreference } from "../../shared/theme";
  import { PillGroup, Select } from "../../shared/ui";
  import SettingRow from "./SettingRow.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import { SETTING_ROW, type SettingRow as Row } from "./settings-rows";
  import type { ReaderSettings } from "./types";

  interface Props {
    shown: ReadonlySet<Row>;
    settings: ReaderSettings;
    onReader: (settings: ReaderSettings) => void;
  }

  let { shown, settings, onReader }: Props = $props();

  const THEME_LABEL: Record<ThemePreference, () => string> = {
    [THEME_PREFERENCE.SYSTEM]: () => m["app.theme.system"](),
    [THEME_PREFERENCE.LIGHT]: () => m["app.theme.light"](),
    [THEME_PREFERENCE.SEPIA]: () => m["app.theme.sepia"](),
    [THEME_PREFERENCE.DARK]: () => m["app.theme.dark"](),
  };
  const TEXT_SIZE_LABEL: Record<TextSize, () => string> = {
    [TEXT_SIZE.SMALL]: () => m["settings.textSize.small"](),
    [TEXT_SIZE.MEDIUM]: () => m["settings.textSize.medium"](),
    [TEXT_SIZE.LARGE]: () => m["settings.textSize.large"](),
    [TEXT_SIZE.EXTRA_LARGE]: () => m["settings.textSize.extraLarge"](),
  };
  const THEMES = Object.values(THEME_PREFERENCE) as ThemePreference[];
  const TEXT_SIZES = Object.values(TEXT_SIZE) as TextSize[];

  const themeOptions = $derived(THEMES.map((value) => ({ value, label: THEME_LABEL[value]() })));
  const textSizeOptions = $derived(TEXT_SIZES.map((value) => ({ value, label: TEXT_SIZE_LABEL[value]() })));

  function isTheme(value: string): value is ThemePreference {
    return (THEMES as string[]).includes(value);
  }

  function isTextSize(value: string): value is TextSize {
    return (TEXT_SIZES as string[]).includes(value);
  }
</script>

<SettingsSection title={m["settings.section.reading"]()}>
  {#if shown.has(SETTING_ROW.THEME)}
    <SettingRow title={m["app.theme.label"]()} hint={m["settings.theme.hint"]()}>
      <PillGroup
        label={m["app.theme.label"]()}
        options={themeOptions}
        value={settings.theme}
        onChange={(theme) => isTheme(theme) && onReader({ ...settings, theme })}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.TEXT_SIZE)}
    <SettingRow title={m["settings.textSize.label"]()} hint={m["settings.textSize.hint"]()}>
      <Select
        label={m["settings.textSize.label"]()}
        labelHidden
        options={textSizeOptions}
        value={settings.textSize}
        onChange={(textSize) => isTextSize(textSize) && onReader({ ...settings, textSize })}
      />
    </SettingRow>
  {/if}
</SettingsSection>
