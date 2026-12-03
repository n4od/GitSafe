import { History, Package } from "lucide-react";
import { Badge } from "@/components/primitives/Badge";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody } from "@/components/primitives/Card";
import { ProgressBar } from "@/components/primitives/ProgressBar";
import { StatusBadge } from "@/components/status/StatusBadge";
import { startBackup } from "@/lib/backup-commands";
import { toBackupStatus } from "@/lib/backup-status";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { formatSizeKb, formatWhen } from "@/lib/format";
import { useBackupStore } from "@/stores/backups";
import { toast } from "@/stores/toasts";

const PHASE_PROGRESS: Record<string, number> = {
  cloning: 20,
  bundling: 65,
  hashing: 90,
  moving: 98,
};

interface RepositoryCardProps {
  repository: RepositoryView;
  onHistory: (repository: RepositoryView) => void;
}

export function RepositoryCard({ repository, onHistory }: RepositoryCardProps) {
  const phase = useBackupStore((store) => store.phases[repository.githubId]);

  function backUp(): void {
    void startBackup(repository.githubId).catch((error: unknown) => {
      toast(
        "error",
        "Could not start the backup",
        error instanceof Error ? error.message : "Unknown error",
      );
    });
  }

  return (
    <Card>
      <CardBody className="space-y-3">
        <div className="flex items-start gap-2">
          <Package className="mt-0.5 size-4 shrink-0 text-ink-muted" aria-hidden="true" />
          <div className="min-w-0 flex-1">
            <div
              className="truncate text-[13px] font-medium text-ink"
              title={repository.fullName}
            >
              {repository.fullName}
            </div>
            <div className="mt-1 flex flex-wrap items-center gap-1.5">
              {repository.private ? (
                <Badge tone="warning">private</Badge>
              ) : (
                <Badge tone="neutral">public</Badge>
              )}
              {repository.archived ? <Badge tone="neutral">archived</Badge> : null}
              <Badge tone="neutral">{formatSizeKb(repository.sizeKb)}</Badge>
            </div>
          </div>
          <StatusBadge status={toBackupStatus(repository.lastBackupStatus)} />
        </div>

        <div className="text-[11px] text-ink-muted">
          {repository.lastBackupAt
            ? `Last backup ${formatWhen(repository.lastBackupAt)}`
            : "Never backed up"}
        </div>

        {phase ? (
          <div className="space-y-1.5">
            <ProgressBar
              value={PHASE_PROGRESS[phase] ?? 10}
              label={`${repository.fullName}: ${phase}`}
            />
            <div className="text-[11px] text-ink-muted">{phase}…</div>
          </div>
        ) : null}

        <div className="flex items-center gap-2">
          <Button variant="secondary" size="sm" loading={Boolean(phase)} onClick={backUp}>
            Back up
          </Button>
          <Button
            variant="ghost"
            size="sm"
            leadingIcon={<History className="size-3.5" />}
            onClick={() => onHistory(repository)}
          >
            History
          </Button>
        </div>
      </CardBody>
    </Card>
  );
}
