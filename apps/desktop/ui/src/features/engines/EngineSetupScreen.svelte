<script lang="ts">
  import { onMount } from "svelte";
  import { commands, pickModel, type DiscoveredServer } from "../../shared/ipc";
  import EngineSetup from "./EngineSetup.svelte";
  import { choiceFor, setupErrorFor, toDetectedServer } from "./engines-mapping";
  import type { EngineSelection, EngineSetupError } from "./types";

  interface Props {
    initialTargetLang: string;
    targetLanguages: readonly string[];
    onReady: () => void;
  }

  let { initialTargetLang, targetLanguages, onReady }: Props = $props();

  let discovered = $state<DiscoveredServer[]>([]);
  let targetLang = $state("");
  let ggufPath = $state("");
  let connecting = $state(false);
  let error = $state<EngineSetupError | undefined>(undefined);
  const servers = $derived(discovered.map(toDetectedServer));

  async function rescan() {
    discovered = await commands.engineDiscover();
  }

  onMount(() => {
    targetLang = initialTargetLang;
    void rescan();
  });

  async function pickGguf() {
    const picked = await pickModel();
    if (picked !== null) {
      ggufPath = picked;
    }
  }

  async function connect(selection: EngineSelection) {
    const choice = choiceFor(selection, discovered);
    if (!choice) {
      return;
    }
    connecting = true;
    error = undefined;
    try {
      await commands.engineConfigure(choice);
      onReady();
    } catch (failure) {
      error = setupErrorFor(failure);
    } finally {
      connecting = false;
    }
  }
</script>

<EngineSetup
  {servers}
  {targetLanguages}
  bind:targetLang
  bind:ggufPath
  {connecting}
  {error}
  onConnect={(selection) => void connect(selection)}
  onPickGguf={() => void pickGguf()}
  onRescan={() => void rescan()}
/>
