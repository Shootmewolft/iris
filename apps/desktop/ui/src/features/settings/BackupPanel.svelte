<script lang="ts">
  import { relaunch } from "@tauri-apps/plugin-process";
  import { ERROR_CODE, chooseBackupDestination, commands, errorCodeOf, pickBackup } from "../../shared/ipc";
  import BackupView from "./BackupView.svelte";
  import { BACKUP_STATUS, type BackupStatus } from "./backup";

  let status = $state<BackupStatus>(BACKUP_STATUS.IDLE);

  const FAILURE_STATUS: Partial<Record<string, BackupStatus>> = {
    [ERROR_CODE.NOT_A_BACKUP]: BACKUP_STATUS.NOT_A_BACKUP,
    [ERROR_CODE.BACKUP_FROM_NEWER_VERSION]: BACKUP_STATUS.FROM_NEWER_VERSION,
  };

  function failure(error: unknown): BackupStatus {
    const code = errorCodeOf(error);
    return (code && FAILURE_STATUS[code]) || BACKUP_STATUS.FAILED;
  }

  async function create() {
    const path = await chooseBackupDestination();
    if (!path) return;
    status = BACKUP_STATUS.SAVING;
    try {
      await commands.backupCreate(path);
      status = BACKUP_STATUS.SAVED;
    } catch (error) {
      status = failure(error);
    }
  }

  async function restore() {
    const path = await pickBackup();
    if (!path) return;
    status = BACKUP_STATUS.RESTORING;
    try {
      await commands.backupRestore(path);
      await relaunch();
    } catch (error) {
      status = failure(error);
    }
  }
</script>

<BackupView {status} onCreate={() => void create()} onRestore={() => void restore()} />
