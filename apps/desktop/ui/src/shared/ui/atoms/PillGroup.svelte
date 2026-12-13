<script lang="ts">
  import type { SelectOption } from "./select";

  interface Props {
    label: string;
    options: readonly SelectOption[];
    value: string;
    disabled?: boolean;
    onChange?: (value: string) => void;
  }

  let { label, options, value, disabled = false, onChange }: Props = $props();

  const ARROW_STEP: Readonly<Record<string, number>> = {
    ArrowRight: 1,
    ArrowDown: 1,
    ArrowLeft: -1,
    ArrowUp: -1,
  };

  const TAB_INDEX = { ACTIVE: 0, INACTIVE: -1 } as const;

  const PILL_CLASS = {
    base: "inline-flex h-pill items-center justify-center rounded-pill border-(length:--control-border) px-3.5 font-ui text-label whitespace-nowrap disabled:cursor-not-allowed",
    active: "border-transparent bg-ink font-semibold text-surface disabled:bg-disabled",
    inactive: "border-control bg-transparent font-medium text-ink enabled:hover:border-ink disabled:text-disabled",
  } as const;

  const buttons: HTMLButtonElement[] = $state([]);

  const checkedIndex = $derived(options.findIndex((option) => option.value === value));
  const tabbableIndex = $derived(checkedIndex === -1 ? 0 : checkedIndex);

  function select(next: string) {
    if (disabled || next === value) {
      return;
    }
    onChange?.(next);
  }

  function handleKeydown(event: KeyboardEvent, index: number) {
    const step = ARROW_STEP[event.key];
    if (step === undefined || disabled || options.length === 0) {
      return;
    }
    event.preventDefault();
    const nextIndex = (index + step + options.length) % options.length;
    const nextOption = options[nextIndex];
    if (nextOption === undefined) {
      return;
    }
    select(nextOption.value);
    buttons[nextIndex]?.focus();
  }
</script>

<div role="radiogroup" aria-label={label} aria-disabled={disabled || undefined} class="flex flex-wrap gap-1.5">
  {#each options as option, index (option.value)}
    {@const checked = option.value === value}
    <button
      bind:this={buttons[index]}
      type="button"
      role="radio"
      aria-checked={checked}
      tabindex={index === tabbableIndex ? TAB_INDEX.ACTIVE : TAB_INDEX.INACTIVE}
      {disabled}
      class={[PILL_CLASS.base, checked ? PILL_CLASS.active : PILL_CLASS.inactive]}
      onclick={() => select(option.value)}
      onkeydown={(event) => handleKeydown(event, index)}>{option.label}</button
    >
  {/each}
</div>
