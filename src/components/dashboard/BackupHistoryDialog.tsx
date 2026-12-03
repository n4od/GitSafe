import { useEffect, useState } from "react";
import { FolderOpen, X } from "lucide-react";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import { Spinner } from "@/components/primitives/Spinner";
import { StatusBadge } from "@/components/status/StatusBadge";
import { listBackups } from "@/lib/backup-commands";
import { toBackupStatus } from "@/lib/backup-status";
import type { BackupRecord } from "@/lib/bindings/BackupRecord";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { formatBytes, formatWhen } from "@/lib/format";
import { revealPath } from "@/lib/system-commands";
import { toast } from "@/stores/toasts";

interface BackupHistoryDialogProps {
  repository: RepositoryView;
  onClose: () => void;
}

export function BackupHistoryDialog({ repository, onClose }: BackupHistoryDialogProps) {
  const [records, setRecords] = useState<BackupRecord[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void listBackups(repository.githubId)
      .then((items) => {
        if (active) setRecords(items);
      })
      .catch((cause: unknown) => {
        if (active) {
          setError(cause instanceof Error ? cause.message : "Could not load history");
        }
      });
    return () => {
      active = false;
    };
  }, [repository.githubId]);

  function reveal(path: string): void {
    void revealPath(path).catch((cause: unknown) => {
      toast(
        "error",
        "Could not reveal the bundle",
        cause instanceof Error ? cause.message : "Unknown error",
      );
    });
  }

  return (
    <div
      className="fixed inset-0 z-40 grid place-items-center bg-black/50 p-6"
      role="dialog"
      aria-modal="true"
      aria-label={`Backup history for ${repository.fullName}`}
    >
      <Card className="max-h-[80vh] w-full max-w-lg overflow-hidden">
        <CardHeader>
          <span className="truncate text-xs font-medium text-ink-soft">
            {repository.fullName}
          </span>
          <Button
            className="ml-auto"
            variant="ghost"
            size="sm"
            aria-label="Close history"
            onClick={onClose}
          >
            <X className="size-3.5" />
          </Button>
        </CardHeader>
        <CardBody className="max-h-[60vh] space-y-2 overflow-auto">
          {error ? <p className="selectable text-xs text-bad">{error}</p> : null}
          {records === null && !error ? (
            <div className="flex items-center gap-2 text-xs text-ink-muted">
              <Spinner className="size-3.5" />
              Loading…
            </div>
          ) : null}
          {records && records.length === 0 ? (
            <p className="text-xs text-ink-soft">No backups yet.</p>
          ) : null}
          {records?.map((record) => (
            <div
              key={record.id}
              className="flex flex-wrap items-center gap-2 rounded-control bg-overlay px-3 py-2 text-xs"
            >
              <StatusBadge status={toBackupStatus(record.status)} />
              <span className="text-ink-muted">
                {formatWhen(record.finishedAt ?? record.startedAt)}
              </span>
              {record.sizeBytes !== null ? (
                <span className="text-ink-muted">{formatBytes(record.sizeBytes)}</span>
              ) : null}
              {record.sha256 ? (
                <code
                  className="truncate text-[10px] text-ink-muted"
                  title={record.sha256}
                >
                  {record.sha256.slice(0, 12)}
                </code>
              ) : null}
              {record.bundlePath ? (
                <Button
                  className="ml-auto"
                  variant="ghost"
                  size="sm"
                  aria-label="Reveal bundle"
                  onClick={() => reveal(record.bundlePath ?? "")}
                >
                  <FolderOpen className="size-3.5" />
                </Button>
              ) : null}
            </div>
          ))}
        </CardBody>
      </Card>
    </div>
  );
}
