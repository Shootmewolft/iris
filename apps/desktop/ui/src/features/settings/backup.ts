export const BACKUP_STATUS = {
  IDLE: "idle",
  SAVING: "saving",
  SAVED: "saved",
  RESTORING: "restoring",
  NOT_A_BACKUP: "notABackup",
  FROM_NEWER_VERSION: "fromNewerVersion",
  FAILED: "failed",
} as const;

export type BackupStatus = (typeof BACKUP_STATUS)[keyof typeof BACKUP_STATUS];
