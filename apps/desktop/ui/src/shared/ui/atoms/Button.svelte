<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import {
    BUTTON_SIZE,
    BUTTON_SIZE_CLASS,
    BUTTON_TYPE,
    BUTTON_VARIANT,
    BUTTON_VARIANT_CLASS,
    type ButtonSize,
    type ButtonType,
    type ButtonVariant,
  } from "./button";

  interface Props extends Omit<HTMLButtonAttributes, "type" | "class"> {
    variant?: ButtonVariant;
    size?: ButtonSize;
    type?: ButtonType;
    children: Snippet;
  }

  let {
    variant = BUTTON_VARIANT.PRIMARY,
    size = BUTTON_SIZE.REGULAR,
    type = BUTTON_TYPE.BUTTON,
    children,
    ...rest
  }: Props = $props();

  const sizeClass = $derived(variant === BUTTON_VARIANT.TEXT ? undefined : BUTTON_SIZE_CLASS[size]);
</script>

<button
  {type}
  class={[
    "inline-flex items-center justify-center gap-2 font-ui font-semibold whitespace-nowrap disabled:cursor-not-allowed",
    BUTTON_VARIANT_CLASS[variant],
    sizeClass,
  ]}
  {...rest}>{@render children()}</button
>
