<script lang="ts">
  import { onMount } from "svelte";
  import ExportDialog from "./ExportDialog.svelte";
  import { exportTargets, type ExportChapter } from "./export-options";
  import { exportStateFor, type ExportDocument } from "./export.svelte";

  interface Props {
    document: ExportDocument;
    chapter?: ExportChapter;
    onClose: () => void;
  }

  let { document, chapter, onClose }: Props = $props();

  const flow = $derived(exportStateFor(document.id));

  onMount(() => {
    if (!flow.waiting) {
      flow.reset();
    }
    void flow.load(document.id);
  });
</script>

<ExportDialog
  targets={exportTargets(document.fileName)}
  phase={flow.phase}
  title={document.title ?? document.fileName}
  {chapter}
  sections={flow.sections}
  summary={flow.summary}
  path={flow.path}
  failure={flow.failure}
  progress={flow.progress}
  onExport={(choices) => void flow.run(document, choices)}
  onRetry={() => flow.reset()}
  {onClose}
/>
