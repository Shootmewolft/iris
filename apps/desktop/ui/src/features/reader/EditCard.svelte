<script lang="ts">
  import type { Snippet } from "svelte";
  import { KEY } from "../../shared/keyboard/keys";
  import { Wick, type WickState } from "../../shared/ui";
  import { focusableWithin } from "../../shared/ui/molecules/dialog";

  interface Props {
    label: string;
    wick: WickState;
    onClose: () => void;
    children: Snippet;
  }

  let { label, wick, onClose, children }: Props = $props();

  let card: HTMLElement | undefined = $state();

  $effect(() => {
    const root = card;
    if (root) {
      (focusableWithin(root).find((element) => element instanceof HTMLTextAreaElement) ?? focusableWithin(root)[0])?.focus();
    }
  });

  function handleKey(event: KeyboardEvent) {
    if (event.key === KEY.ESCAPE && event.target instanceof Node && card?.contains(event.target)) {
      event.preventDefault();
      event.stopPropagation();
      onClose();
    }
  }
</script>

<svelte:window onkeydown={handleKey} />

<section
  bind:this={card}
  class="-ms-6 flex gap-wick-gap rounded-panel bg-raised p-6 font-ui text-ink shadow-floating"
  aria-label={label}
>
  <Wick state={wick} animated={false} />
  <div class="flex min-w-0 flex-1 flex-col gap-4.5">
    {@render children()}
  </div>
</section>
