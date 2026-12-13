<script lang="ts">
  import { m } from "../../i18n";
  import Logo from "../atoms/Logo.svelte";
  import { isSearchShortcut, type HeaderLink, type HeaderSearch } from "./app-header";

  type Props = {
    links: readonly HeaderLink[];
    current?: string;
    search: HeaderSearch;
    onHome: () => void;
    onNavigate: (id: string) => void;
  };

  let { links, current, search, onHome, onNavigate }: Props = $props();

  let input = $state<HTMLInputElement | null>(null);

  function handleWindowKey(event: KeyboardEvent): void {
    if (isSearchShortcut(event)) {
      event.preventDefault();
      input?.focus();
    }
  }

  function handleSubmit(event: SubmitEvent): void {
    event.preventDefault();
    search.onSubmit?.(search.value);
  }
</script>

<svelte:window onkeydown={handleWindowKey} />

<header class="flex w-full flex-wrap items-center gap-4">
  <span class="flex flex-1 basis-(--container-top-bar-side) items-center">
    <button
      type="button"
      class="flex items-center gap-2.5 rounded-piece font-book text-brand font-medium text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus"
      aria-label={m["app.header.home"]()}
      onclick={onHome}
    >
      <Logo />
      <span>{m["app.brand"]()}</span>
    </button>
  </span>
  <form role="search" class="flex shrink grow-0 basis-(--container-title-bar)" onsubmit={handleSubmit}>
    <label
      class="flex h-command-bar w-full items-center gap-3 rounded-panel bg-raised ps-4.5 pe-2 shadow-floating focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-focus"
    >
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" class="stroke-muted" stroke-width="1.7" aria-hidden="true">
        <circle cx="11" cy="11" r="7" />
        <path d="M20 20l-4-4" />
      </svg>
      <input
        bind:this={input}
        type="search"
        class="min-w-0 flex-1 border-none bg-transparent font-ui text-ui-large text-ink outline-none placeholder:text-muted"
        aria-label={search.label}
        placeholder={search.placeholder}
        value={search.value}
        oninput={(event) => search.onInput(event.currentTarget.value)}
      />
      <kbd class="rounded-piece bg-chip px-2 py-1 font-ui text-note font-medium text-muted">{m["app.header.shortcut"]()}</kbd>
    </label>
  </form>
  <nav aria-label={m["app.header.sections"]()} class="flex flex-1 basis-(--container-top-bar-side) justify-end gap-wick-gap font-ui text-ui font-medium">
    {#each links as link (link.id)}
      <button
        type="button"
        class={[
          "rounded-piece focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus",
          link.id === current
            ? "text-ink underline decoration-accent decoration-2 underline-offset-6"
            : "text-muted hover:text-ink",
        ]}
        aria-current={link.id === current ? "page" : undefined}
        onclick={() => onNavigate(link.id)}
      >
        {link.label}
      </button>
    {/each}
  </nav>
</header>
