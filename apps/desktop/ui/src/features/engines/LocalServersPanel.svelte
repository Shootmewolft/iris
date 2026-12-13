<script lang="ts">
  import { onMount } from "svelte";
  import { commands, type DiscoveredServer } from "../../shared/ipc";
  import LocalServers from "./LocalServers.svelte";
  import { choiceFor, setupErrorFor } from "./engines-mapping";
  import { customBaseUrl, localServerRows } from "./local-servers";
  import { ENGINE_SOURCE, type EngineSetupError, type ServerModelInUse } from "./types";

  interface Props {
    targetLang: string;
    inUse: ServerModelInUse | null;
    onConfigured: () => void;
  }

  let { targetLang, inUse, onConfigured }: Props = $props();

  let discovered = $state<DiscoveredServer[]>([]);
  let added = $state<DiscoveredServer[]>([]);
  let customUrl = $state("");
  let adding = $state(false);
  let customUnreachable = $state(false);
  let connecting = $state(false);
  let error = $state<EngineSetupError | undefined>(undefined);

  const servers = $derived(localServerRows(discovered, added));

  async function rescan() {
    discovered = await commands.engineDiscover();
  }

  onMount(() => {
    void rescan();
  });

  async function addServer(raw: string) {
    const baseUrl = customBaseUrl(raw);
    if (baseUrl === null) {
      return;
    }
    adding = true;
    customUnreachable = false;
    try {
      const found = await commands.engineProbe(baseUrl);
      if (found) {
        added = [...added.filter((server) => server.baseUrl !== found.baseUrl), found];
        customUrl = "";
      } else {
        customUnreachable = true;
      }
    } finally {
      adding = false;
    }
  }

  async function useModel(serverId: string, model: string) {
    const choice = choiceFor({ source: ENGINE_SOURCE.SERVER, serverId, model, targetLang }, [...discovered, ...added]);
    if (!choice) {
      return;
    }
    connecting = true;
    error = undefined;
    try {
      await commands.engineConfigure(choice);
      onConfigured();
    } catch (failure) {
      error = setupErrorFor(failure);
    } finally {
      connecting = false;
    }
  }
</script>

<LocalServers
  {servers}
  {inUse}
  bind:customUrl
  {adding}
  {customUnreachable}
  {connecting}
  {error}
  onRescan={() => void rescan()}
  onUseModel={(serverId, model) => void useModel(serverId, model)}
  onAddServer={(url) => void addServer(url)}
/>
