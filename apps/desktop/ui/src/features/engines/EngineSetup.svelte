<script lang="ts">
  import { languageName, m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button, Callout, FIELD_FONT, Select, TextField } from "../../shared/ui";
  import ServerOption from "./ServerOption.svelte";
  import {
    ENGINE_SETUP_ERROR,
    ENGINE_SOURCE,
    type DetectedServer,
    type EngineSelection,
    type EngineSetupError,
  } from "./types";

  interface Props {
    servers: readonly DetectedServer[];
    targetLanguages: readonly string[];
    targetLang?: string;
    ggufPath?: string;
    connecting?: boolean;
    error?: EngineSetupError;
    onConnect: (selection: EngineSelection) => void;
    onPickGguf: () => void;
    onRescan: () => void;
  }

  let {
    servers,
    targetLanguages,
    targetLang = $bindable(""),
    ggufPath = $bindable(""),
    connecting = false,
    error,
    onConnect,
    onPickGguf,
    onRescan,
  }: Props = $props();

  type Choice =
    | { readonly source: typeof ENGINE_SOURCE.SERVER; readonly serverId: string; readonly model: string }
    | { readonly source: typeof ENGINE_SOURCE.GGUF };

  interface ErrorCopy {
    readonly title: () => string;
    readonly body: () => string;
    readonly action?: { readonly label: () => string; readonly run: () => void };
  }

  const ERROR_COPY: Record<EngineSetupError, ErrorCopy> = {
    [ENGINE_SETUP_ERROR.SERVER_UNREACHABLE]: {
      title: () => m["engines.error.serverUnreachable.title"](),
      body: () => m["engines.error.serverUnreachable.body"](),
      action: { label: () => m["engines.servers.rescan"](), run: () => onRescan() },
    },
    [ENGINE_SETUP_ERROR.MODEL_LOAD_FAILED]: {
      title: () => m["engines.error.modelLoadFailed.title"](),
      body: () => m["engines.error.modelLoadFailed.body"](),
    },
    [ENGINE_SETUP_ERROR.FILE_NOT_FOUND]: {
      title: () => m["engines.error.fileNotFound.title"](),
      body: () => m["engines.error.fileNotFound.body"](),
      action: { label: () => m["engines.gguf.pick"](), run: () => onPickGguf() },
    },
  };

  let choice = $state<Choice | null>(null);

  const radioGroup = $props.id();
  const languageOptions = $derived(targetLanguages.map((code) => ({ value: code, label: languageName(code) })));
  const errorCopy = $derived(error ? ERROR_COPY[error] : undefined);
  const trimmedGgufPath = $derived(ggufPath.trim());
  const selection = $derived.by((): EngineSelection | null => {
    if (choice === null || targetLang === "") {
      return null;
    }
    if (choice.source === ENGINE_SOURCE.SERVER) {
      return { source: ENGINE_SOURCE.SERVER, serverId: choice.serverId, model: choice.model, targetLang };
    }
    return trimmedGgufPath === "" ? null : { source: ENGINE_SOURCE.GGUF, ggufPath: trimmedGgufPath, targetLang };
  });

  function selectedModelOf(serverId: string): string | undefined {
    return choice?.source === ENGINE_SOURCE.SERVER && choice.serverId === serverId ? choice.model : undefined;
  }

  function selectServerModel(serverId: string, model: string) {
    choice = { source: ENGINE_SOURCE.SERVER, serverId, model };
  }

  function selectGguf() {
    choice = { source: ENGINE_SOURCE.GGUF };
  }

  function connect() {
    if (selection !== null) {
      onConnect(selection);
    }
  }
</script>

<section class="mx-auto flex w-full max-w-setup flex-col gap-8 px-7 py-10 text-ink">
  <header class="flex flex-col gap-3">
    <h1 class="m-0 text-screen-title font-semibold tracking-screen-title">{m["engines.setup.title"]()}</h1>
    <p class="m-0 text-ui-large leading-prose text-muted">{m["engines.setup.intro"]()}</p>
  </header>

  {#if errorCopy}
    <Callout
      title={errorCopy.title()}
      body={errorCopy.body()}
      actionLabel={errorCopy.action?.label()}
      onAction={errorCopy.action?.run}
    />
  {/if}

  <fieldset class="m-0 flex flex-col gap-3 border-0 p-0">
    <legend class="mb-3 p-0 font-book text-entry-title font-medium">{m["engines.servers.title"]()}</legend>
    {#if servers.length === 0}
      <div class="flex flex-col items-start gap-3">
        <p class="m-0 text-ui-large leading-prose text-muted">{m["engines.servers.empty"]()}</p>
        <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onRescan}>
          {m["engines.servers.rescan"]()}
        </Button>
      </div>
    {:else}
      {#each servers as server (server.id)}
        <ServerOption
          {server}
          groupName={radioGroup}
          selectedModel={selectedModelOf(server.id)}
          onSelectModel={selectServerModel}
          {onRescan}
        />
      {/each}
    {/if}
  </fieldset>

  <fieldset class="m-0 flex flex-col gap-3 border-0 p-0">
    <legend class="mb-3 p-0 font-book text-entry-title font-medium">{m["engines.gguf.title"]()}</legend>
    <label class="flex cursor-pointer items-center gap-2 text-ui">
      <input type="radio" class="accent-accent" name={radioGroup} checked={choice?.source === ENGINE_SOURCE.GGUF} onchange={selectGguf} />
      <span>{m["engines.gguf.option"]()}</span>
    </label>
    <div class="flex flex-wrap items-end gap-3">
      <div class="flex-1 basis-field">
        <TextField
          label={m["engines.gguf.pathLabel"]()}
          placeholder={m["engines.gguf.pathPlaceholder"]()}
          font={FIELD_FONT.MONO}
          bind:value={ggufPath}
        />
      </div>
      <Button variant={BUTTON_VARIANT.SECONDARY} onclick={onPickGguf}>{m["engines.gguf.pick"]()}</Button>
    </div>
  </fieldset>

  <div class="flex flex-wrap items-end justify-between gap-4 border-t border-rule pt-6">
    <div class="shrink grow-0 basis-field">
      <Select label={m["engines.target.label"]()} options={languageOptions} bind:value={targetLang} />
    </div>
    <Button disabled={selection === null || connecting} aria-busy={connecting} onclick={connect}>
      {connecting ? m["engines.connecting"]() : m["engines.connect"]()}
    </Button>
  </div>
</section>
