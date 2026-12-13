<script lang="ts">
  import { m } from "../../shared/i18n";
  import { BUTTON_SIZE, BUTTON_VARIANT, Button } from "../../shared/ui";
  import { BACKUP_STATUS, type BackupStatus } from "./backup";

  interface Props {
    status: BackupStatus;
    onCreate: () => void;
    onRestore: () => void;
  }

  let { status, onCreate, onRestore }: Props = $props();

  const STATUS_TEXT: Record<BackupStatus, () => string> = {
    [BACKUP_STATUS.IDLE]: () => "",
    [BACKUP_STATUS.SAVING]: () => m["backup.saving"](),
    [BACKUP_STATUS.SAVED]: () => m["backup.saved"](),
    [BACKUP_STATUS.RESTORING]: () => m["backup.restoring"](),
    [BACKUP_STATUS.NOT_A_BACKUP]: () => m["backup.error.notABackup"](),
    [BACKUP_STATUS.FROM_NEWER_VERSION]: () => m["backup.error.fromNewerVersion"](),
    [BACKUP_STATUS.FAILED]: () => m["backup.error.failed"](),
  };
  const busy = $derived(status === BACKUP_STATUS.SAVING || status === BACKUP_STATUS.RESTORING);
  const failed = $derived(
    status === BACKUP_STATUS.NOT_A_BACKUP || status === BACKUP_STATUS.FROM_NEWER_VERSION || status === BACKUP_STATUS.FAILED,
  );
</script>

<div class="flex flex-col gap-2">
  <div class="flex flex-wrap items-center gap-3">
    <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} disabled={busy} onclick={onCreate}>{m["backup.create"]()}</Button>
    <Button variant={BUTTON_VARIANT.SECONDARY} size={BUTTON_SIZE.COMPACT} disabled={busy} onclick={onRestore}>{m["backup.restore"]()}</Button>
  </div>
  <p role="status" aria-live="polite" class={["text-label", failed ? "text-error-ink" : "text-muted"]}>{STATUS_TEXT[status]()}</p>
</div>
