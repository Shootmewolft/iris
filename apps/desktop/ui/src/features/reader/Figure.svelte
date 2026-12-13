<script lang="ts">
  import { m } from "../../shared/i18n";
  import { FIGURE_STATUS, type FigureImage, type FigureLoader, type FigureStatus } from "./figure-image";
  import { renderWidthFor } from "./page-image";
  import { PARAGRAPH_CLASS } from "./paragraph-style";

  interface Props {
    id: string;
    alt?: string;
    description?: string;
    targetLang: string;
    focused?: boolean;
    load: FigureLoader;
  }

  let { id, alt, description = "", targetLang, focused = false, load }: Props = $props();

  const described = $derived(description.trim() !== "");

  const NO_WIDTH = 0;

  let root: HTMLElement | undefined = $state();
  let width = $state(NO_WIDTH);
  let visible = $state(false);
  let status = $state<FigureStatus>(FIGURE_STATUS.WAITING);
  let image = $state<FigureImage | undefined>(undefined);

  $effect(() => {
    if (focused) {
      root?.focus();
    }
  });

  $effect(() => {
    const target = root;
    if (!target || typeof IntersectionObserver === "undefined") {
      visible = true;
      return;
    }
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        visible = true;
        observer.disconnect();
      }
    });
    observer.observe(target);
    return () => observer.disconnect();
  });

  $effect(() => {
    if (!visible || width <= NO_WIDTH || status !== FIGURE_STATUS.WAITING) {
      return;
    }
    status = FIGURE_STATUS.LOADING;
    void load(id, renderWidthFor(width, window.devicePixelRatio)).then((loaded) => {
      image = loaded;
      status = loaded ? FIGURE_STATUS.READY : FIGURE_STATUS.UNAVAILABLE;
    });
  });
</script>

{#if status === FIGURE_STATUS.UNAVAILABLE && described}
  <figure bind:this={root} class={["m-0 flex gap-wick-gap rounded-piece", focused && PARAGRAPH_CLASS.focused]} tabindex="-1" aria-label={description}>
    <span class={PARAGRAPH_CLASS.wickSpace} aria-hidden="true"></span>
    <figcaption class="flex min-w-0 flex-1 items-center gap-3 rounded-panel bg-soft px-5 py-4.5 font-ui text-ui text-muted">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" class="flex-none stroke-muted" stroke-width="1.6" aria-hidden="true">
        <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
        <circle cx="9" cy="10" r="1.8" />
        <path d="M4 17l5-4.5 4 3.5 3-2.5 4 3.5" />
      </svg>
      <span class="italic">{description}</span>
    </figcaption>
  </figure>
{:else if status !== FIGURE_STATUS.UNAVAILABLE}
  <figure bind:this={root} class={["m-0 flex gap-wick-gap rounded-piece", focused && PARAGRAPH_CLASS.focused]} tabindex="-1">
    <span class={PARAGRAPH_CLASS.wickSpace} aria-hidden="true"></span>
    <div class="min-w-0 flex-1" bind:clientWidth={width}>
      {#if status === FIGURE_STATUS.READY && image}
        <img
          class="block h-auto w-full rounded-mark bg-raised"
          src={image.dataUrl}
          width={image.widthPx}
          height={image.heightPx}
          alt={alt ?? m["reader.figure.alt"]()}
          lang={targetLang}
          loading="lazy"
        />
      {:else}
        <p class="m-0 font-ui text-ui text-muted" aria-live="polite">{m["reader.figure.loading"]()}</p>
      {/if}
    </div>
  </figure>
{/if}
