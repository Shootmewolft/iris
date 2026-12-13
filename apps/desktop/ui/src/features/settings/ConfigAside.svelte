<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { CONFIG_LINE_KIND, type ConfigLine, type ConfigLineKind } from "./config-file";

  interface Props {
    path: string;
    lines: readonly ConfigLine[];
    onOpen: () => void;
  }

  let { path, lines, onOpen }: Props = $props();

  const KIND_CLASS: Record<ConfigLineKind, string> = {
    [CONFIG_LINE_KIND.COMMENT]: "text-muted",
    [CONFIG_LINE_KIND.SECTION]: "font-semibold text-accent-strong",
    [CONFIG_LINE_KIND.ENTRY]: "text-ink",
  };
  const BLANK_LINE = " ";
</script>

<aside
  class="flex min-w-0 shrink grow basis-settings-aside flex-col gap-3 self-start lg:sticky lg:top-6 max-w-settings-aside"
  aria-label={m["settings.config.label"]()}
>
  <pre
    class="overflow-x-auto rounded-panel bg-raised px-5 py-4 font-mono text-config shadow-floating"><code
      >{#each lines as line, index (index)}<span
          class={["block rounded-badge px-1", line.changed ? "bg-soft text-accent-strong" : KIND_CLASS[line.kind]]}
          data-changed={line.changed || undefined}>{line.text || BLANK_LINE}</span
        >{/each}</code
    ></pre>
  <div class="flex flex-wrap items-center justify-between gap-3">
    <span class="min-w-0 truncate font-mono text-note text-muted" title={path}>{path}</span>
    <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} onclick={onOpen}>{m["settings.config.open"]()}</Button>
  </div>
  <p class="text-note text-muted">{m["settings.config.legend"]()}</p>
</aside>
