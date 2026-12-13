<script lang="ts">
  const DEFAULT_LOGO_SIZE = 30;

  type Props = { size?: number; label?: string };

  let { size = DEFAULT_LOGO_SIZE, label }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 64 64"
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : true}
>
  <path
    class="fill-accent"
    d="M33 3C35 15 48 21 49 36C50 51 41 61 31 61C20 61 13 52 13 42C13 32 20 27 22 19C26 24 27 30 26 35C31 30 35 19 33 3Z"
  />
  <path class="fill-surface" d="M32 35C36 40 39 44 39 49C39 54 36 57 32 57C28 57 25 54 25 50C25 45 29 41 32 35Z" />
</svg>
