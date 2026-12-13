<script lang="ts">
  import type { Snippet } from "svelte";
  import { m } from "../../shared/i18n";
  import type { ImageCacheLimitDto } from "../../shared/ipc";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, PathField, Select } from "../../shared/ui";
  import SettingRow from "./SettingRow.svelte";
  import SettingsSection from "./SettingsSection.svelte";
  import { IMAGE_CACHE_LIMIT, SETTING_ROW, type SettingRow as Row } from "./settings-rows";

  interface Props {
    shown: ReadonlySet<Row>;
    databasePath: string;
    modelsDir: string;
    pendingDatabase: string | null;
    pendingModelsDir: string | null;
    failedRow: Row | null;
    imageCache: ImageCacheLimitDto;
    onImageCache: (limit: ImageCacheLimitDto) => void;
    onMoveDatabase: () => void;
    onChangeModelsDir: () => void;
    onRestart: () => void;
    backup?: Snippet;
  }

  let {
    shown,
    databasePath,
    modelsDir,
    pendingDatabase,
    pendingModelsDir,
    failedRow,
    imageCache,
    onImageCache,
    onMoveDatabase,
    onChangeModelsDir,
    onRestart,
    backup,
  }: Props = $props();

  const restartNeeded = $derived(pendingDatabase !== null || pendingModelsDir !== null);

  const IMAGE_CACHE_LABEL = {
    [IMAGE_CACHE_LIMIT.FIVE_GB]: () => m["settings.imageCache.fiveGb"](),
    [IMAGE_CACHE_LIMIT.TWO_GB]: () => m["settings.imageCache.twoGb"](),
    [IMAGE_CACHE_LIMIT.UNLIMITED]: () => m["settings.imageCache.unlimited"](),
  } as const satisfies Record<ImageCacheLimitDto, () => string>;

  const imageCacheOptions = $derived(
    (Object.values(IMAGE_CACHE_LIMIT) as ImageCacheLimitDto[]).map((limit) => ({ value: limit, label: IMAGE_CACHE_LABEL[limit]() })),
  );

  function failure(row: Row): string | undefined {
    return failedRow === row ? m["settings.storage.failed"]() : undefined;
  }
</script>

<SettingsSection title={m["settings.section.storage"]()}>
  {#if shown.has(SETTING_ROW.DATABASE)}
    <SettingRow title={m["settings.database.title"]()} hint={m["settings.database.hint"]()} error={failure(SETTING_ROW.DATABASE)}>
      <PathField
        label={m["settings.database.title"]()}
        value={databasePath}
        actionLabel={m["settings.database.move"]()}
        onAction={onMoveDatabase}
      />
      {#if pendingDatabase}
        <p class="text-label text-muted">{m["settings.database.pending"]({ path: pendingDatabase })}</p>
      {/if}
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.MODELS_DIR)}
    <SettingRow title={m["settings.modelsDir.title"]()} hint={m["settings.modelsDir.hint"]()} error={failure(SETTING_ROW.MODELS_DIR)}>
      <PathField
        label={m["settings.modelsDir.title"]()}
        value={modelsDir}
        actionLabel={m["settings.modelsDir.change"]()}
        onAction={onChangeModelsDir}
      />
      {#if pendingModelsDir}
        <p class="text-label text-muted">{m["settings.modelsDir.pending"]({ path: pendingModelsDir })}</p>
      {/if}
    </SettingRow>
  {/if}
  {#if shown.has(SETTING_ROW.IMAGE_CACHE)}
    <SettingRow title={m["settings.imageCache.title"]()} hint={m["settings.imageCache.hint"]()} error={failure(SETTING_ROW.IMAGE_CACHE)}>
      <Select
        label={m["settings.imageCache.title"]()}
        labelHidden
        options={imageCacheOptions}
        value={imageCache}
        onChange={(limit) => onImageCache(limit as ImageCacheLimitDto)}
      />
    </SettingRow>
  {/if}
  {#if restartNeeded && (shown.has(SETTING_ROW.DATABASE) || shown.has(SETTING_ROW.MODELS_DIR))}
    <div class="flex flex-wrap items-center gap-4 rounded-card bg-warn-surface px-4 py-3" role="status">
      <p class="min-w-0 flex-1 text-label text-warn-ink">{m["settings.restart.notice"]()}</p>
      <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onRestart}>{m["settings.restart.action"]()}</Button>
    </div>
  {/if}
  {#if shown.has(SETTING_ROW.BACKUP)}
    <SettingRow title={m["backup.title"]()} hint={m["settings.backup.hint"]()}>
      {@render backup?.()}
    </SettingRow>
  {/if}
</SettingsSection>
