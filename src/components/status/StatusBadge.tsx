import { Badge } from "@/components/primitives/Badge";
import { statusMeta, type BackupStatus } from "@/lib/backup-status";

/** The only renderer for a backup status. */
export function StatusBadge({ status }: { status: BackupStatus }) {
  const { label, tone } = statusMeta(status);
  return <Badge tone={tone}>{label}</Badge>;
}
