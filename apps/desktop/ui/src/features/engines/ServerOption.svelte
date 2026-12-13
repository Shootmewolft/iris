<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { SERVER_NAME } from "./server-labels";
  import { SERVER_AVAILABILITY, type DetectedServer, type ServerAvailability } from "./types";

  interface Props {
    server: DetectedServer;
    groupName: string;
    selectedModel: string | undefined;
    onSelectModel: (serverId: string, model: string) => void;
    onRescan: () => void;
  }

  let { server, groupName, selectedModel, onSelectModel, onRescan }: Props = $props();

  const AVAILABILITY_MARK_CLASS = {
    [SERVER_AVAILABILITY.REACHABLE]: "bg-accent",
    [SERVER_AVAILABILITY.UNREACHABLE]: "border-s-3 border-dotted border-unlit",
  } as const satisfies Record<ServerAvailability, string>;

  const availability = $derived(server.reachable ? SERVER_AVAILABILITY.REACHABLE : SERVER_AVAILABILITY.UNREACHABLE);
</script>

<div class="flex gap-5 border-t border-rule py-5">
  <span class={["w-wick flex-none rounded-mark", AVAILABILITY_MARK_CLASS[availability]]} aria-hidden="true"></span>
  <div class="flex min-w-0 flex-1 flex-col gap-3">
    <div class="flex flex-col gap-1">
      <span class="text-ui-large font-semibold">{SERVER_NAME[server.kind]()}</span>
      <span class="text-label text-muted">{server.host}</span>
    </div>

    {#if availability === SERVER_AVAILABILITY.UNREACHABLE}
      <div class="flex flex-wrap items-center gap-3 text-label text-muted">
        <span>{m["engines.server.notResponding"]()}</span>
        <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onRescan}>
          {m["engines.servers.rescan"]()}
        </Button>
      </div>
    {:else if server.models.length === 0}
      <span class="text-label text-muted">{m["engines.server.noModels"]()}</span>
    {:else}
      <div class="flex flex-col gap-2">
        {#each server.models as model (model)}
          <label class="flex cursor-pointer items-center gap-2 font-mono text-label">
            <input
              type="radio"
              class="accent-accent"
              name={groupName}
              checked={selectedModel === model}
              onchange={() => onSelectModel(server.id, model)}
            />
            <span>{model}</span>
          </label>
        {/each}
      </div>
    {/if}
  </div>
</div>
