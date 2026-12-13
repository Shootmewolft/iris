<script lang="ts">
  import type { Snippet } from "svelte";
  import { m } from "../../shared/i18n";
  import { formatBytes } from "../../shared/i18n/format";
  import type { EngineOriginDto, EngineStatusDto, ModelsOverviewDto } from "../../shared/ipc";
  import { BUTTON_VARIANT, Button, Callout, Logo } from "../../shared/ui";
  import { ENGINE_ORIGIN, LOCAL_SERVER_KIND, SERVER_NAME } from "../engines";
  import {
    ENGINE_HERO,
    ENGINE_PLACE,
    catalogModels,
    diskFullDetails,
    downloadedModels,
    engineHero,
    type DownloadFailureNotice,
    type EngineHero,
  } from "./models-mapping";
  import DiskFullCard from "./tables/DiskFullCard.svelte";
  import ModelTable from "./tables/ModelTable.svelte";
  import { MODEL_TABLE } from "./tables/model-table";
  import { FAILURE_MESSAGE, TIER_TITLE } from "./tier-labels";
  import { DOWNLOAD_FAILURE, MODEL_ACTION, type ModelAction } from "./types";

  interface Props {
    overview: ModelsOverviewDto;
    status: EngineStatusDto | null;
    query: string;
    failure: DownloadFailureNotice | null;
    modelsFolder: string | null;
    rescanning: boolean;
    onAction: (modelId: string, action: ModelAction) => void;
    onRescanHardware: () => void;
    onChooseModelsFolder: () => void;
    children?: Snippet;
  }

  let { overview, status, query, failure, modelsFolder, rescanning, onAction, onRescanHardware, onChooseModelsFolder, children }: Props = $props();

  const HERO_FLAME_SIZE = 96;

  const SERVER_LABEL: Record<EngineOriginDto, () => string> = {
    [ENGINE_ORIGIN.SIDECAR]: () => m["models.hero.server.sidecar"](),
    [ENGINE_ORIGIN.LM_STUDIO]: () => SERVER_NAME[LOCAL_SERVER_KIND.LM_STUDIO](),
    [ENGINE_ORIGIN.OLLAMA]: () => SERVER_NAME[LOCAL_SERVER_KIND.OLLAMA](),
    [ENGINE_ORIGIN.CUSTOM]: () => m["models.hero.server.custom"](),
  };

  const hero = $derived(engineHero(overview, status));
  const downloaded = $derived(downloadedModels(overview.models, query));
  const catalog = $derived(catalogModels(overview.models, query));
  const searching = $derived(query.trim() !== "");
  const failedModel = $derived(failure ? overview.models.find((model) => model.id === failure.modelId) : undefined);
  const diskFull = $derived(failure?.reason === DOWNLOAD_FAILURE.DISK_FULL && failedModel ? failedModel : undefined);

  function heroTitle(current: EngineHero): string {
    switch (current.kind) {
      case ENGINE_HERO.TIER:
        return m["models.hero.title.tier"]({ tier: TIER_TITLE[current.tier]() });
      case ENGINE_HERO.EXTERNAL:
        return m["models.hero.title.external"]({ server: SERVER_LABEL[current.origin]() });
      case ENGINE_HERO.NONE:
        return m["models.hero.title.none"]();
    }
  }

  function heroDescription(current: EngineHero): string {
    switch (current.kind) {
      case ENGINE_HERO.TIER:
        return current.place.kind === ENGINE_PLACE.GPU
          ? m["models.hero.engine.gpu"]({ name: current.name, vram: formatBytes(current.place.vramBytes) })
          : m["models.hero.engine.cpu"]({ name: current.name });
      case ENGINE_HERO.EXTERNAL:
        return m["models.hero.engine.external"]({ model: current.model });
      case ENGINE_HERO.NONE:
        return m["models.hero.engine.none"]();
    }
  }

  function flameLabel(current: EngineHero): string {
    return current.kind === ENGINE_HERO.TIER
      ? m["models.hero.flame.tier"]({ tier: TIER_TITLE[current.tier]() })
      : m["models.hero.flame.none"]();
  }

  function emptyText(whenEmpty: () => string): string {
    return searching ? m["models.search.empty"]({ query: query.trim() }) : whenEmpty();
  }
</script>

<div class="mx-auto flex w-full max-w-library flex-col gap-14 px-7 pt-14 pb-18 font-ui text-ink">
  <div class="flex flex-wrap items-center gap-8">
    <Logo size={HERO_FLAME_SIZE} label={flameLabel(hero)} />
    <div class="flex min-w-0 flex-1 basis-hero-text flex-col gap-2">
      <h1 class="m-0 font-book text-hero font-medium tracking-hero">{heroTitle(hero)}</h1>
      <p class="m-0 text-ui-large leading-prose text-muted">{heroDescription(hero)}</p>
    </div>
    <Button variant={BUTTON_VARIANT.SECONDARY} disabled={rescanning} aria-busy={rescanning} onclick={onRescanHardware}>
      {m["models.rescanHardware"]()}
    </Button>
  </div>

  {#if diskFull}
    <DiskFullCard
      modelName={diskFull.displayName}
      details={diskFullDetails(diskFull, overview.hardware.freeDiskBytes)}
      folder={modelsFolder}
      onResume={() => onAction(diskFull.id, MODEL_ACTION.RESUME)}
      onChooseFolder={onChooseModelsFolder}
    />
  {:else if failure}
    <Callout
      title={m["models.error.title"]({ name: failedModel?.displayName ?? failure.modelId })}
      body={failure.reason ? FAILURE_MESSAGE[failure.reason]() : m["models.error.action"]()}
    />
  {/if}

  <ModelTable
    title={m["models.downloaded.title"]()}
    table={MODEL_TABLE.DOWNLOADED}
    models={downloaded}
    emptyText={emptyText(() => m["models.downloaded.empty"]())}
    {onAction}
  />

  <ModelTable
    title={m["models.catalog.title"]()}
    table={MODEL_TABLE.CATALOG}
    models={catalog}
    emptyText={emptyText(() => m["models.catalog.empty"]())}
    {onAction}
  />

  {@render children?.()}
</div>
