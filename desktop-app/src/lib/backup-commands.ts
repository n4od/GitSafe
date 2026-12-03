import type { BackupJob } from "@/lib/bindings/BackupJob";
import { call } from "@/lib/ipc";

/** Starts a local backup for one repository. Progress arrives as events. */
export function startBackup(githubId: number): Promise<BackupJob> {
  return call("backup_start", { githubId });
}

/** Signals a running backup to stop. Returns whether one was found. */
export function cancelBackup(githubId: number): Promise<boolean> {
  return call("backup_cancel", { githubId });
}
