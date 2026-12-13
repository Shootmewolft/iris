<script lang="ts">
  import { onMount } from "svelte";
  import UpdateCard from "./UpdateCard.svelte";
  import { tauriUpdateNoticeServices } from "./update-notice-adapter";
  import { UPDATE_NOTICE, UpdateNoticeState } from "./update-notice.svelte";

  const notice = new UpdateNoticeState(tauriUpdateNoticeServices);

  onMount(() => {
    void notice.check();
  });
</script>

{#if notice.phase.kind !== UPDATE_NOTICE.HIDDEN}
  <div class="fixed end-6 bottom-6 z-10 flex w-full max-w-update-card justify-end">
    <UpdateCard
      version={notice.phase.version}
      notes={notice.phase.notes}
      installing={notice.phase.kind === UPDATE_NOTICE.INSTALLING}
      failed={notice.phase.kind === UPDATE_NOTICE.FAILED}
      onRestart={() => void notice.restartNow()}
      onLater={() => void notice.later()}
    />
  </div>
{/if}
