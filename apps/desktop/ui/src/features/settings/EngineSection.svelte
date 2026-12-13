<script lang="ts">
  import { m } from "../../shared/i18n";
  import type { AdvancedSettingsDto, GpuBackendDto, SettingsLimitsDto } from "../../shared/ipc";
  import { CheckboxRow, NUMBER_FIELD_WIDTH, NumberField, PillGroup, RangeField, Select, type SelectOption } from "../../shared/ui";
  import SettingRow from "./SettingRow.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import {
    ACCELERATION,
    DEFAULT_UNLOAD_MINUTES,
    GPU_LAYER_SLIDER_MAX,
    NO_ORIGIN,
    SETTING_ROW,
    TEMPERATURE_STEP,
    type SettingRow as Row,
  } from "./settings-rows";

  interface Props {
    shown: ReadonlySet<Row>;
    values: AdvancedSettingsDto;
    limits: SettingsLimitsDto;
    gpuBackend: GpuBackendDto;
    cudaAvailable: boolean;
    origins: readonly SelectOption[];
    origin: string | null;
    builtIn: boolean;
    failedRow: Row | null;
    onOrigin: (value: string) => void;
    onChange: (row: Row, patch: Partial<AdvancedSettingsDto>) => void;
  }

  let { shown, values, limits, gpuBackend, cudaAvailable, origins, origin, builtIn, failedRow, onOrigin, onChange }: Props = $props();

  let draggedLayers = $state<number | null>(null);

  const GPU_BACKEND_LABEL = {
    vulkan: () => m["settings.acceleration.vulkan"](),
    metal: () => m["settings.acceleration.metal"](),
  } as const satisfies Record<GpuBackendDto, () => string>;

  const accelerationOptions = $derived([
    { value: ACCELERATION.AUTO, label: m["settings.acceleration.auto"]() },
    ...(cudaAvailable ? [{ value: ACCELERATION.CUDA, label: m["settings.acceleration.cuda"]() }] : []),
    { value: ACCELERATION.GPU, label: GPU_BACKEND_LABEL[gpuBackend]() },
    { value: ACCELERATION.CPU, label: m["settings.acceleration.cpu"]() },
  ]);
  const originOptions = $derived(
    origin === null ? [{ value: NO_ORIGIN, label: m["settings.origin.none"]() }, ...origins] : origins,
  );
  const cpuOnly = $derived(values.acceleration === ACCELERATION.CPU);
  const shownLayers = $derived(draggedLayers ?? values.gpuLayers ?? GPU_LAYER_SLIDER_MAX);
  const layersReadout = $derived(
    shownLayers >= GPU_LAYER_SLIDER_MAX ? m["settings.gpuLayers.all"]() : String(shownLayers),
  );
  const unloadMinutes = $derived(values.unloadAfterMin ?? DEFAULT_UNLOAD_MINUTES);

  function saveFailure(row: Row): string | undefined {
    return failedRow === row ? m["settings.saveFailed"]() : undefined;
  }

  function isAcceleration(value: string): value is AdvancedSettingsDto["acceleration"] {
    return (Object.values(ACCELERATION) as string[]).includes(value);
  }

  function commitLayers(layers: number) {
    draggedLayers = null;
    onChange(SETTING_ROW.GPU_LAYERS, { gpuLayers: layers >= GPU_LAYER_SLIDER_MAX ? null : layers });
  }
</script>

<SettingsSection title={m["settings.section.engine"]()}>
  {#if shown.has(SETTING_ROW.ORIGIN)}
    <SettingRow
      title={m["settings.origin.title"]()}
      hint={m["settings.origin.hint"]()}
      error={failedRow === SETTING_ROW.ORIGIN ? m["settings.origin.failed"]() : undefined}
    >
      <Select
        label={m["settings.origin.title"]()}
        labelHidden
        options={originOptions}
        value={origin ?? NO_ORIGIN}
        onChange={(value) => value !== NO_ORIGIN && onOrigin(value)}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.ACCELERATION)}
    <SettingRow
      title={m["settings.acceleration.title"]()}
      hint={m["settings.acceleration.hint"]()}
      error={saveFailure(SETTING_ROW.ACCELERATION)}
    >
      <PillGroup
        label={m["settings.acceleration.title"]()}
        options={accelerationOptions}
        value={values.acceleration}
        onChange={(acceleration) => isAcceleration(acceleration) && onChange(SETTING_ROW.ACCELERATION, { acceleration })}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.GPU_LAYERS)}
    <SettingRow title={m["settings.gpuLayers.title"]()} hint={m["settings.gpuLayers.hint"]()} error={saveFailure(SETTING_ROW.GPU_LAYERS)}>
      <RangeField
        label={m["settings.gpuLayers.title"]()}
        min={0}
        max={GPU_LAYER_SLIDER_MAX}
        value={shownLayers}
        readout={layersReadout}
        disabled={cpuOnly}
        onInput={(layers) => (draggedLayers = layers)}
        onChange={commitLayers}
      />
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.PARAMETERS)}
    <SettingRow
      title={m["settings.parameters.title"]()}
      hint={builtIn ? m["settings.parameters.hint"]() : m["settings.parameters.external"]()}
      error={saveFailure(SETTING_ROW.PARAMETERS)}
    >
      <div class="flex flex-wrap gap-4">
        <NumberField
          label={m["settings.context.label"]()}
          value={values.contextSize}
          min={limits.minContextSize}
          max={limits.maxContextSize}
          placeholder={m["settings.parameters.automatic"]()}
          width={NUMBER_FIELD_WIDTH.WIDE}
          onChange={(contextSize) => onChange(SETTING_ROW.PARAMETERS, { contextSize })}
        />
        <NumberField
          label={m["settings.threads.label"]()}
          value={values.threads}
          min={limits.minThreads}
          max={limits.maxThreads}
          placeholder={m["settings.parameters.automatic"]()}
          width={NUMBER_FIELD_WIDTH.NARROW}
          disabled={!builtIn}
          onChange={(threads) => onChange(SETTING_ROW.PARAMETERS, { threads })}
        />
        <NumberField
          label={m["settings.temperature.label"]()}
          value={values.temperature}
          min={limits.minTemperature ?? undefined}
          max={limits.maxTemperature ?? undefined}
          step={TEMPERATURE_STEP}
          placeholder={m["settings.parameters.automatic"]()}
          width={NUMBER_FIELD_WIDTH.NARROW}
          onChange={(temperature) => onChange(SETTING_ROW.PARAMETERS, { temperature })}
        />
      </div>
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.MEMORY)}
    <SettingRow title={m["settings.memory.title"]()} hint={m["settings.memory.hint"]()} error={saveFailure(SETTING_ROW.MEMORY)}>
      <CheckboxRow
        label={m["settings.memory.unload"]({ minutes: unloadMinutes })}
        checked={values.unloadAfterMin !== null}
        disabled={!builtIn}
        onChange={(checked) => onChange(SETTING_ROW.MEMORY, { unloadAfterMin: checked ? unloadMinutes : null })}
      />
      {#if values.unloadAfterMin !== null}
        <NumberField
          label={m["settings.memory.minutes"]()}
          value={values.unloadAfterMin}
          min={limits.minUnloadAfterMin}
          max={limits.maxUnloadAfterMin}
          width={NUMBER_FIELD_WIDTH.NARROW}
          disabled={!builtIn}
          onChange={(minutes) => minutes !== null && onChange(SETTING_ROW.MEMORY, { unloadAfterMin: minutes })}
        />
      {/if}
    </SettingRow>
  {/if}
</SettingsSection>
