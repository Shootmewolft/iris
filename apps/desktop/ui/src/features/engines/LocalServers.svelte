<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_TYPE, BUTTON_VARIANT, Button, Callout, FIELD_FONT, TextField } from "../../shared/ui";
  import { SERVER_NAME, SETUP_ERROR_TEXT, USE_MODEL_LABEL } from "./server-labels";
  import { SERVER_AVAILABILITY, type DetectedServer, type EngineSetupError, type ServerAvailability, type ServerModelInUse } from "./types";

  interface Props {
    servers: readonly DetectedServer[];
    inUse: ServerModelInUse | null;
    customUrl?: string;
    adding?: boolean;
    customUnreachable?: boolean;
    connecting?: boolean;
    error?: EngineSetupError;
    onRescan: () => void;
    onUseModel: (serverId: string, model: string) => void;
    onAddServer: (url: string) => void;
  }

  let {
    servers,
    inUse,
    customUrl = $bindable(""),
    adding = false,
    customUnreachable = false,
    connecting = false,
    error,
    onRescan,
    onUseModel,
    onAddServer,
  }: Props = $props();

  const STATUS_DOT_CLASS = {
    [SERVER_AVAILABILITY.REACHABLE]: "bg-success",
    [SERVER_AVAILABILITY.UNREACHABLE]: "border-(length:--control-border) border-disabled",
  } as const satisfies Record<ServerAvailability, string>;

  let openServerId = $state<string | null>(null);

  const errorText = $derived(error ? SETUP_ERROR_TEXT[error] : undefined);

  function availabilityOf(server: DetectedServer): ServerAvailability {
    return server.reachable ? SERVER_AVAILABILITY.REACHABLE : SERVER_AVAILABILITY.UNREACHABLE;
  }

  function isInUse(server: DetectedServer, model: string): boolean {
    return inUse !== null && inUse.kind === server.kind && inUse.model === model;
  }

  function toggle(serverId: string) {
    openServerId = openServerId === serverId ? null : serverId;
  }

  function addServer(event: SubmitEvent) {
    event.preventDefault();
    onAddServer(customUrl);
  }
</script>

<div class="flex flex-col gap-4">
  {#if errorText}
    <Callout title={errorText.title()} body={errorText.body()} />
  {/if}

  <ul class="m-0 flex list-none flex-col border-t-(length:--control-border) border-ink p-0">
    {#each servers as server (server.id)}
      {@const availability = availabilityOf(server)}
      <li class="flex flex-wrap items-center gap-x-6 gap-y-3 border-b border-rule py-4.5">
        <span class={["size-status-dot flex-none rounded-full", STATUS_DOT_CLASS[availability]]} aria-hidden="true"></span>
        <div class="flex min-w-0 flex-1 basis-field flex-col gap-0.5">
          <span class="text-ui-large font-semibold">{SERVER_NAME[server.kind]()}</span>
          <span class="font-mono text-label text-muted">
            {availability === SERVER_AVAILABILITY.REACHABLE
              ? m["engines.servers.models"]({ host: server.host, count: server.models.length })
              : m["engines.servers.unreachable"]({ host: server.host })}
          </span>
        </div>
        {#if availability === SERVER_AVAILABILITY.UNREACHABLE}
          <span class="text-label text-accent">
            <Button variant={BUTTON_VARIANT.TEXT} onclick={onRescan}>{m["engines.servers.rescan"]()}</Button>
          </span>
        {:else if server.models.length === 0}
          <span class="text-label text-muted">{m["engines.server.noModels"]()}</span>
        {:else}
          <Button
            variant={BUTTON_VARIANT.SECONDARY}
            size={BUTTON_SIZE.COMPACT}
            aria-expanded={openServerId === server.id}
            onclick={() => toggle(server.id)}
          >
            {USE_MODEL_LABEL[server.kind]()}
          </Button>
        {/if}
        {#if openServerId === server.id && availability === SERVER_AVAILABILITY.REACHABLE}
          <ul
            class="m-0 flex basis-full list-none flex-col p-0 ps-8"
            aria-label={m["engines.servers.modelsOf"]({ server: SERVER_NAME[server.kind]() })}
          >
            {#each server.models as model (model)}
              <li class="flex items-center justify-between gap-4 border-t border-rule py-2.5">
                <span class="min-w-0 truncate font-mono text-label">{model}</span>
                {#if isInUse(server, model)}
                  <span class="text-ui font-semibold text-accent-strong">{m["models.state.inUse"]()}</span>
                {:else}
                  <span class="text-ui text-accent">
                    <Button variant={BUTTON_VARIANT.TEXT} disabled={connecting} onclick={() => onUseModel(server.id, model)}>
                      {m["models.action.use"]()}
                    </Button>
                  </span>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      </li>
    {/each}
  </ul>

  <form class="flex flex-wrap items-end gap-2" onsubmit={addServer}>
    <div class="min-w-0 flex-1 basis-field">
      <TextField
        label={m["engines.servers.customLabel"]()}
        placeholder={m["engines.servers.customPlaceholder"]()}
        font={FIELD_FONT.MONO}
        bind:value={customUrl}
      />
    </div>
    <Button variant={BUTTON_VARIANT.SECONDARY} type={BUTTON_TYPE.SUBMIT} disabled={adding} aria-busy={adding}>
      {adding ? m["engines.servers.adding"]() : m["engines.servers.add"]()}
    </Button>
  </form>
  {#if customUnreachable}
    <p class="m-0 text-label text-error-ink" role="alert">{m["engines.servers.customUnreachable"]()}</p>
  {/if}
</div>
