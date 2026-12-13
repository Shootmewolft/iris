<script lang="ts">
  import { formatBytes, m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { OCR_STATUS, type OcrStatus } from "./ocr";

  interface Props {
    status: OcrStatus;
    sizeBytes: number;
    onInstall: () => void;
  }

  let { status, sizeBytes, onInstall }: Props = $props();

  const STATUS_TEXT: Record<OcrStatus, () => string> = {
    [OCR_STATUS.LOADING]: () => "",
    [OCR_STATUS.MISSING]: () => "",
    [OCR_STATUS.INSTALLING]: () => m["ocr.installing"](),
    [OCR_STATUS.INSTALLED]: () => m["ocr.installed"](),
    [OCR_STATUS.FAILED]: () => m["ocr.failed"](),
  };
  const installed = $derived(status === OCR_STATUS.INSTALLED);
</script>

<div class="flex flex-col gap-2">
  {#if !installed}
    <p class="text-label text-muted">{m["ocr.license"]({ size: formatBytes(sizeBytes) })}</p>
    <div>
      <Button
        variant={BUTTON_VARIANT.SECONDARY}
        size={BUTTON_SIZE.COMPACT}
        disabled={status === OCR_STATUS.INSTALLING || status === OCR_STATUS.LOADING}
        onclick={onInstall}>{m["ocr.install"]()}</Button
      >
    </div>
  {/if}
  <p role="status" aria-live="polite" class={["text-label", status === OCR_STATUS.FAILED ? "text-error-ink" : "text-muted"]}>
    {STATUS_TEXT[status]()}
  </p>
</div>
