import type { BackupJob } from "@/lib/bindings/BackupJob";
import type { BackupRecord } from "@/lib/bindings/BackupRecord";
import { call } from "@/lib/ipc";

/** Starts a local backup for one repository. Progress arrives as events. */
export function startBackup(githubId: number): Promise<BackupJob> {
  return call("backup_start", { githubId });
}

/** Queues every known repository. Returns how many were accepted. */
export function startAllBackups(): Promise<number> {
  return call("backup_all");
}

/** Signals a running backup to stop. Returns whether one was found. */
export function cancelBackup(githubId: number): Promise<boolean> {
  return call("backup_cancel", { githubId });
}

/** The backup history for one repository, newest first. */
export function listBackups(githubId: number): Promise<BackupRecord[]> {
  return call("backup_history", { githubId });
}
