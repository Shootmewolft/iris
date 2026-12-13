<script module lang="ts">
  import { m } from "../../shared/i18n";
  import { formatBytes } from "../../shared/i18n/format";
  import type { HardwareDto } from "../../shared/ipc";

  export function hardwareSentence(hardware: HardwareDto): string {
    const ram = formatBytes(hardware.totalRamBytes);
    const disk =
      hardware.freeDiskBytes === null
        ? m["models.hardware.summary.diskUnknown"]()
        : m["models.hardware.summary.disk"]({ size: formatBytes(hardware.freeDiskBytes) });
    if (hardware.gpuName === null) {
      return m["models.hardware.summary.noGpu"]({ ram, disk });
    }
    if (hardware.vramBytes === null) {
      return m["models.hardware.summary.gpu"]({ gpu: hardware.gpuName, ram, disk });
    }
    return m["models.hardware.summary.gpuVram"]({ vram: formatBytes(hardware.vramBytes), ram, disk });
  }
</script>

<script lang="ts">
  interface Props {
    hardware: HardwareDto;
  }

  let { hardware }: Props = $props();
</script>

<span>{hardwareSentence(hardware)}</span>
