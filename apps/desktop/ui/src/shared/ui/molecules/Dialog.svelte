<script lang="ts">
  import type { Snippet } from "svelte";
  import { KEY } from "../../keyboard/keys";
  import { DIALOG_PANEL_CLASS, DIALOG_SIZE, DIALOG_TITLE_CLASS, focusableWithin, wrappedFocusTarget, type DialogSize } from "./dialog";

  interface Props {
    title: string;
    subtitle?: string;
    size?: DialogSize;
    onClose: () => void;
    children: Snippet;
  }

  let { title, subtitle, size = DIALOG_SIZE.REGULAR, onClose, children }: Props = $props();

  const titleId = $props.id();
  const subtitleId = `${titleId}-subtitle`;
  let panel: HTMLDivElement | undefined = $state();

  $effect(() => {
    const opener = document.activeElement;
    const root = panel;
    if (root) {
      (focusableWithin(root)[0] ?? root).focus();
    }
    return () => {
      if (opener instanceof HTMLElement) {
        opener.focus();
      }
    };
  });

  function handleKey(event: KeyboardEvent) {
    if (event.key === KEY.ESCAPE) {
      event.preventDefault();
      event.stopPropagation();
      onClose();
      return;
    }
    if (event.key !== KEY.TAB || !panel) {
      return;
    }
    const focusable = focusableWithin(panel);
    const target = focusable.length === 0 ? panel : wrappedFocusTarget(focusable, document.activeElement, event.shiftKey);
    if (target) {
      event.preventDefault();
      target.focus();
    }
  }
</script>

<div
  class="fixed inset-0 z-20 flex items-start justify-center overflow-y-auto bg-overlay px-4 pt-18 pb-8"
  role="presentation"
  onclick={(event) => event.target === event.currentTarget && onClose()}
>
  <div
    bind:this={panel}
    class={["flex w-full flex-col bg-raised font-ui text-ink", DIALOG_PANEL_CLASS[size]]}
    role="dialog"
    aria-modal="true"
    aria-labelledby={titleId}
    aria-describedby={subtitle === undefined ? undefined : subtitleId}
    tabindex="-1"
    onkeydown={handleKey}
  >
    {#if subtitle === undefined}
      <h2 id={titleId} class={["m-0 font-book font-medium", DIALOG_TITLE_CLASS[size]]}>{title}</h2>
    {:else}
      <div class="flex flex-col gap-1.5">
        <h2 id={titleId} class={["m-0 font-book font-medium", DIALOG_TITLE_CLASS[size]]}>{title}</h2>
        <p id={subtitleId} class="m-0 font-book text-book-row text-muted">{subtitle}</p>
      </div>
    {/if}
    {@render children()}
  </div>
</div>
