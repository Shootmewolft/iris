<script lang="ts">
  import { onMount } from "svelte";
  import { commands } from "../../shared/ipc";
  import OcrView from "./OcrView.svelte";
  import { OCR_STATUS, type OcrStatus } from "./ocr";

  const NO_SIZE = 0;

  let status = $state<OcrStatus>(OCR_STATUS.LOADING);
  let sizeBytes = $state(NO_SIZE);

  onMount(async () => {
    try {
      const current = await commands.ocrStatus();
      sizeBytes = current.sizeBytes ?? NO_SIZE;
      status = current.installed ? OCR_STATUS.INSTALLED : OCR_STATUS.MISSING;
    } catch {
      status = OCR_STATUS.FAILED;
    }
  });

  async function install() {
    status = OCR_STATUS.INSTALLING;
    try {
      const current = await commands.ocrInstall();
      status = current.installed ? OCR_STATUS.INSTALLED : OCR_STATUS.FAILED;
    } catch {
      status = OCR_STATUS.FAILED;
    }
  }
</script>

<OcrView {status} {sizeBytes} onInstall={() => void install()} />
