/**
 * Canonical backup-status vocabulary.
 *
 * Everything that renders a status reads from here, so the words and colours
 * cannot drift between the dashboard, the job list and the history view.
 * Colour is never the only signal — every status also has a label.
 */

export type BackupStatus =
  "never" | "queued" | "running" | "succeeded" | "failed" | "cancelled" | "skipped";

export type StatusTone = "neutral" | "info" | "success" | "warning" | "danger";

export interface BackupStatusMeta {
  label: string;
  tone: StatusTone;
  terminal: boolean;
}

export const BACKUP_STATUS: Record<BackupStatus, BackupStatusMeta> = {
  never: { label: "Never backed up", tone: "neutral", terminal: false },
  queued: { label: "Queued", tone: "info", terminal: false },
  running: { label: "Backing up", tone: "info", terminal: false },
  succeeded: { label: "Backed up", tone: "success", terminal: true },
  failed: { label: "Failed", tone: "danger", terminal: true },
  cancelled: { label: "Cancelled", tone: "warning", terminal: true },
  skipped: { label: "Skipped", tone: "neutral", terminal: true },
};

/** Exhaustive list, kept in sync with the record by test. */
export const ALL_BACKUP_STATUSES: readonly BackupStatus[] = [
  "never",
  "queued",
  "running",
  "succeeded",
  "failed",
  "cancelled",
  "skipped",
];

const SEVERITY: Record<BackupStatus, number> = {
  succeeded: 0,
  never: 1,
  skipped: 2,
  cancelled: 3,
  queued: 4,
  running: 5,
  failed: 6,
};

export function statusMeta(status: BackupStatus): BackupStatusMeta {
  return BACKUP_STATUS[status];
}

export function isTerminal(status: BackupStatus): boolean {
  return BACKUP_STATUS[status].terminal;
}

/** The most attention-worthy status in a set; `never` when the set is empty. */
export function worstOf(statuses: readonly BackupStatus[]): BackupStatus {
  let worst: BackupStatus | null = null;
  for (const status of statuses) {
    if (worst === null || SEVERITY[status] > SEVERITY[worst]) {
      worst = status;
    }
  }
  return worst ?? "never";
}

/** Narrows an untrusted status string (for example from a DB row) to the union. */
export function toBackupStatus(value: string | null | undefined): BackupStatus {
  if (value && ALL_BACKUP_STATUSES.includes(value as BackupStatus)) {
    return value as BackupStatus;
  }
  return "never";
}
