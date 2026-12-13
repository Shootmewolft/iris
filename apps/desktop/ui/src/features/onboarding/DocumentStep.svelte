<script lang="ts">
  import { m } from "../../shared/i18n";
  import { formatBytes } from "../../shared/i18n/format";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, Callout } from "../../shared/ui";
  import OnboardingFrame from "./OnboardingFrame.svelte";
  import { DOWNLOAD_ESTIMATE } from "./download-eta";
  import type { FirstStepDownload } from "./types";

  interface Props {
    step: number;
    download: FirstStepDownload | null;
    downloadFailed: boolean;
    basicMeanwhile: boolean;
    openFailed: boolean;
    opening: boolean;
    onChooseFile: () => void;
    onTrySample: () => void;
    onLibrary: () => void;
  }

  let { step, download, downloadFailed, basicMeanwhile, openFailed, opening, onChooseFile, onTrySample, onLibrary }: Props = $props();

  const DROP_LOGO_SIZE = 56;
  const DROP_LOGO_STROKE = 2.5;
  const PERCENT = 100;
  const FLAME_OUTLINE = "M33 3C35 15 48 21 49 36C50 51 41 61 31 61C20 61 13 52 13 42C13 32 20 27 22 19C26 24 27 30 26 35C31 30 35 19 33 3Z";

  const fraction = $derived(download && download.totalBytes > 0 ? Math.min(download.downloadedBytes / download.totalBytes, 1) : 0);
  const remaining = $derived.by(() => {
    if (!download) {
      return "";
    }
    const amounts = { downloaded: formatBytes(download.downloadedBytes), total: formatBytes(download.totalBytes) };
    switch (download.estimate.kind) {
      case DOWNLOAD_ESTIMATE.MINUTES:
        return m["onboarding.document.remaining.minutes"]({ ...amounts, minutes: download.estimate.minutes });
      case DOWNLOAD_ESTIMATE.UNDER_MINUTE:
        return m["onboarding.document.remaining.underMinute"](amounts);
      case DOWNLOAD_ESTIMATE.UNKNOWN:
        return m["onboarding.document.remaining.estimating"](amounts);
    }
  });
</script>

<OnboardingFrame {step} title={m["onboarding.document.title"]()} intro={m["onboarding.document.intro"]()}>
  <section
    class="flex w-full max-w-drop-zone flex-col items-center gap-5 rounded-drop-zone border-2 border-dashed border-unlit bg-raised px-10 py-14 text-center"
    aria-label={m["onboarding.document.drop"]()}
  >
    <svg width={DROP_LOGO_SIZE} height={DROP_LOGO_SIZE} viewBox="0 0 64 64" aria-hidden="true">
      <path class="fill-none stroke-accent" stroke-width={DROP_LOGO_STROKE} d={FLAME_OUTLINE} />
    </svg>
    <span class="font-book text-tier">{m["onboarding.document.drop"]()}</span>
    <div class="flex flex-wrap justify-center gap-3">
      <Button size={BUTTON_SIZE.LARGE} disabled={opening} onclick={onChooseFile}>{m["onboarding.document.choose"]()}</Button>
      <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.LARGE} disabled={opening} onclick={onTrySample}>
        {m["onboarding.document.sample"]()}
      </Button>
    </div>
    <span class="text-label text-muted">{m["onboarding.document.sampleNote"]()}</span>
  </section>

  {#if openFailed}
    <div class="w-full max-w-drop-zone">
      <Callout title={m["library.error.title"]()} body={m["library.error.body"]()} />
    </div>
  {/if}

  {#if download}
    <div class="flex w-full max-w-drop-zone flex-col gap-2.5">
      <div class="flex flex-wrap justify-between gap-4 text-ui">
        <span class="font-semibold">{m["onboarding.document.downloading"]({ tier: download.tierTitle })}</span>
        <span class="text-muted">{remaining}</span>
      </div>
      <div
        class="h-1.5 overflow-hidden rounded-mark bg-rule"
        role="progressbar"
        aria-label={m["onboarding.document.downloading"]({ tier: download.tierTitle })}
        aria-valuemin={0}
        aria-valuemax={PERCENT}
        aria-valuenow={Math.round(fraction * PERCENT)}
      >
        <div class="h-full bg-accent" style:width={`${fraction * PERCENT}%`}></div>
      </div>
      {#if downloadFailed}
        <span class="text-label text-error-ink" role="alert">{m["onboarding.document.failed"]()}</span>
      {:else if basicMeanwhile}
        <span class="text-label text-muted">{m["onboarding.document.meanwhile"]()}</span>
      {/if}
    </div>
  {/if}

  <Button variant={BUTTON_VARIANT.TEXT} onclick={onLibrary}>{m["onboarding.document.library"]()}</Button>
</OnboardingFrame>
