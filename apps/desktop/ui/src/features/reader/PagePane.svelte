<script lang="ts">
  import { m } from "../../shared/i18n";
  import { Callout } from "../../shared/ui";
  import { PAGE_IMAGE_STATUS, type PageImage } from "./page-image";

  interface Props {
    page: number;
    image: PageImage | undefined;
    onWidth: (cssWidth: number) => void;
    onRetry: () => void;
    paired?: string;
    onPair?: (paragraphId: string | undefined) => void;
  }

  let { page, image, onWidth, onRetry, paired, onPair }: Props = $props();

  const PERCENT = 100;

  function percent(fraction: number): string {
    return `${fraction * PERCENT}%`;
  }

  let width = $state(0);

  $effect(() => {
    if (width > 0) {
      onWidth(width);
    }
  });
</script>

<section class="flex min-w-0 flex-col gap-3.5" aria-label={m["reader.page.original"]({ page })}>
  <span class="font-ui text-label text-muted">{m["reader.page.original"]({ page })}</span>
  <div class="w-full" bind:clientWidth={width}>
    {#if image?.status === PAGE_IMAGE_STATUS.READY}
      <div class="rounded-paper bg-raised px-6 py-5.5 shadow-floating sm:px-12 sm:py-11">
        <div class="relative">
          <img
            class="block h-auto w-full"
            src={image.dataUrl}
            width={image.widthPx}
            height={image.heightPx}
            alt={m["reader.page.alt"]({ page })}
          />
          {#each image.regions as region (region.paragraphId)}
            <div
              data-testid="page-region"
              data-paired={region.paragraphId === paired}
              class={["absolute rounded-piece", region.paragraphId === paired && "bg-accent/15"]}
              style:left={percent(region.x)}
              style:top={percent(region.y)}
              style:width={percent(region.width)}
              style:height={percent(region.height)}
              aria-hidden="true"
              onmouseenter={() => onPair?.(region.paragraphId)}
              onmouseleave={() => onPair?.(undefined)}
            ></div>
          {/each}
        </div>
      </div>
    {:else if image?.status === PAGE_IMAGE_STATUS.FAILED}
      <Callout
        title={m["reader.page.errorTitle"]()}
        body={m["reader.page.errorBody"]()}
        actionLabel={m["reader.page.retry"]()}
        onAction={onRetry}
      />
    {:else}
      <p class="m-0 font-ui text-ui text-muted" aria-live="polite">{m["reader.page.loading"]()}</p>
    {/if}
  </div>
</section>
