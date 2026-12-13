<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { onMount } from "svelte";
  import { commands } from "../../shared/ipc";
  import { PROJECT_LINK } from "./settings-rows";
  import AboutView from "./AboutView.svelte";
  import { tauriUpdateServices } from "./updater-adapter";
  import { UpdateState } from "./updates.svelte";

  const updates = new UpdateState(tauriUpdateServices);
  let version = $state("");

  onMount(async () => {
    version = await getVersion();
  });
</script>

<AboutView
  {version}
  phase={updates.phase}
  onCheck={() => void updates.check()}
  onInstall={() => void updates.install()}
  onStar={() => void commands.projectLinkOpen(PROJECT_LINK.REPOSITORY)}
  onReport={() => void commands.projectLinkOpen(PROJECT_LINK.ISSUES)}
/>
