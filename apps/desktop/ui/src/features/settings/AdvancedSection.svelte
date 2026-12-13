<script lang="ts">
  import type { Snippet } from "svelte";
  import { m } from "../../shared/i18n";
  import type { AdvancedSettingsDto, SettingsLimitsDto } from "../../shared/ipc";
  import { CheckboxRow, PillGroup, Select } from "../../shared/ui";
  import SettingRow from "./SettingRow.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import { SETTING_ROW, type SettingRow as Row } from "./settings-rows";
  import { OCR_ENGINE, OCR_FLAG_BELOW, isOcrEngine, isOcrFlagBelow, type OcrEngine, type OcrFlagBelow } from "./ocr-settings";

  interface Props {
    shown: ReadonlySet<Row>;
    values: AdvancedSettingsDto;
    limits: SettingsLimitsDto;
    tesseractAvailable: boolean;
    failedRow: Row | null;
    onChange: (row: Row, patch: Partial<AdvancedSettingsDto>) => void;
    ocr?: Snippet;
  }

  let { shown, values, limits, tesseractAvailable, failedRow, onChange, ocr }: Props = $props();

  const OCR_ENGINE_LABEL: Record<OcrEngine, () => string> = {
    [OCR_ENGINE.OCRS]: () => m["settings.ocr.engineOcrs"](),
    [OCR_ENGINE.TESSERACT]: () => m["settings.ocr.engineTesseract"](),
  };
  const OCR_FLAG_BELOW_LABEL: Record<OcrFlagBelow, () => string> = {
    [OCR_FLAG_BELOW.BELOW_70]: () => m["settings.ocr.flagBelow70"](),
    [OCR_FLAG_BELOW.BELOW_85]: () => m["settings.ocr.flagBelow85"](),
  };

  const engineOptions = $derived(
    Object.values(OCR_ENGINE).map((value) => ({
      value,
      label: OCR_ENGINE_LABEL[value](),
      disabled: value === OCR_ENGINE.TESSERACT && !tesseractAvailable,
    })),
  );
  const flagBelowOptions = $derived(
    Object.values(OCR_FLAG_BELOW).map((value) => ({ value, label: OCR_FLAG_BELOW_LABEL[value]() })),
  );

  const dpiOptions = $derived(
    limits.ocrDpiChoices.map((dpi) => ({ value: String(dpi), label: m["settings.ocr.dpiOption"]({ dpi }) })),
  );

  function saveFailure(row: Row): string | undefined {
    return failedRow === row ? m["settings.saveFailed"]() : undefined;
  }
</script>

<SettingsSection title={m["settings.section.advanced"]()}>
  {#if shown.has(SETTING_ROW.OCR)}
    <SettingRow title={m["settings.ocr.title"]()} hint={m["settings.ocr.hint"]()} error={saveFailure(SETTING_ROW.OCR)}>
      <div class="flex flex-wrap items-center gap-4">
        <div class="min-w-0 flex-1">
          <Select
            label={m["settings.ocr.engine"]()}
            labelHidden
            options={engineOptions}
            value={values.ocrEngine}
            onChange={(engine) => isOcrEngine(engine) && onChange(SETTING_ROW.OCR, { ocrEngine: engine })}
          />
        </div>
        <div class="min-w-0 flex-1">
          <Select
            label={m["settings.ocr.dpi"]()}
            labelHidden
            options={dpiOptions}
            value={String(values.ocrDpi)}
            onChange={(dpi) => onChange(SETTING_ROW.OCR, { ocrDpi: Number(dpi) })}
          />
        </div>
      </div>
      {#if !tesseractAvailable}
        <p class="text-label text-muted">{m["settings.ocr.tesseractMissing"]()}</p>
      {/if}
      <PillGroup
        label={m["settings.ocr.flagBelow"]()}
        options={flagBelowOptions}
        value={values.ocrFlagBelow}
        onChange={(flagBelow) => isOcrFlagBelow(flagBelow) && onChange(SETTING_ROW.OCR, { ocrFlagBelow: flagBelow })}
      />
      {@render ocr?.()}
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.DEVELOPER)}
    <SettingRow title={m["settings.developer.title"]()} hint={m["settings.developer.hint"]()} error={saveFailure(SETTING_ROW.DEVELOPER)}>
      <CheckboxRow
        label={m["settings.developer.toggle"]()}
        checked={values.developerMode}
        onChange={(developerMode) => onChange(SETTING_ROW.DEVELOPER, { developerMode })}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.LAN)}
    <SettingRow title={m["settings.lan.title"]()} hint={m["settings.lan.hint"]()} error={saveFailure(SETTING_ROW.LAN)}>
      <CheckboxRow
        label={m["settings.lan.toggle"]()}
        checked={values.allowLan}
        onChange={(allowLan) => onChange(SETTING_ROW.LAN, { allowLan })}
      />
    </SettingRow>
  {/if}
</SettingsSection>
