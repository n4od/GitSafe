import { History, Lock, Package } from "lucide-react";
import { Badge } from "@/components/primitives/Badge";
import { Button } from "@/components/primitives/Button";
import { Card } from "@/components/primitives/Card";
import { ProgressBar } from "@/components/primitives/ProgressBar";
import { StatusBadge } from "@/components/status/StatusBadge";
import { startBackup } from "@/lib/backup-commands";
import { toBackupStatus } from "@/lib/backup-status";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { formatSizeKb, formatRelative } from "@/lib/format";
import { useBackupStore } from "@/stores/backups";
import { toast } from "@/stores/toasts";

const PHASE_PROGRESS: Record<string, number> = {
  cloning: 20,
  bundling: 65,
  hashing: 90,
  moving: 98,
};

/** Tints for the repository monogram, chosen deterministically from the id. */
const TINTS = [
  { bg: "var(--tint-1-bg)", fg: "var(--tint-1-fg)" },
  { bg: "var(--tint-2-bg)", fg: "var(--tint-2-fg)" },
  { bg: "var(--tint-3-bg)", fg: "var(--tint-3-fg)" },
  { bg: "var(--tint-4-bg)", fg: "var(--tint-4-fg)" },
];
const FALLBACK_TINT = { bg: "var(--tint-1-bg)", fg: "var(--tint-1-fg)" };

function monogram(fullName: string): string {
  const name = fullName.split("/").pop() ?? fullName;
  const letters = name.replace(/[^a-zA-Z0-9]/g, "");
  return (letters.slice(0, 2) || "??").toUpperCase();
}

interface RepositoryCardProps {
  repository: RepositoryView;
  onHistory: (repository: RepositoryView) => void;
}

export function RepositoryCard({ repository, onHistory }: RepositoryCardProps) {
  const phase = useBackupStore((store) => store.phases[repository.githubId]);
  const percent = PHASE_PROGRESS[phase ?? ""] ?? 10;
  const tint = TINTS[Math.abs(repository.githubId) % TINTS.length] ?? FALLBACK_TINT;
  const slash = repository.fullName.indexOf("/");
  const owner = slash === -1 ? "" : repository.fullName.slice(0, slash);
  const name = slash === -1 ? repository.fullName : repository.fullName.slice(slash + 1);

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
    <Card className="border-0 p-[18px] shadow-[0_2px_10px_-4px_rgba(20,22,26,0.12)] transition-shadow duration-200 hover:shadow-[0_14px_30px_-14px_rgba(20,22,26,0.22)] dark:border dark:border-line dark:shadow-none dark:hover:border-line-strong">
      <div className="flex items-center gap-3">
        <div
          className="grid size-9 shrink-0 place-items-center rounded-[11px] font-mono text-[12px] font-semibold"
          style={{ backgroundColor: tint.bg, color: tint.fg }}
          aria-hidden="true"
        >
          {monogram(repository.fullName)}
        </div>
        <div
          className="min-w-0 flex-1 truncate text-[14.5px] font-bold tracking-[-0.01em] text-ink"
          title={repository.fullName}
        >
          {owner ? <span className="text-ink-muted">{owner}/</span> : null}
          {name}
        </div>
        <StatusBadge status={toBackupStatus(repository.lastBackupStatus)} />
      </div>

      <div className="mt-3.5 flex flex-wrap items-center gap-x-4 gap-y-1 text-[12px] text-ink-soft">
        <span className="font-mono">{repository.defaultBranch}</span>
        <span className="text-ink-muted">
          {repository.lastBackupAt
            ? formatRelative(repository.lastBackupAt)
            : "Never backed up"}
        </span>
        <span className="font-mono font-medium text-ink">
          {formatSizeKb(repository.sizeKb)}
        </span>
        {repository.private ? (
          <Badge tone="warning" className="gap-1">
            <Lock className="size-3" aria-hidden="true" />
            Private
          </Badge>
        ) : null}
        {repository.archived ? <span className="text-ink-muted">Archived</span> : null}
      </div>

      {phase ? (
        <div className="mt-3.5">
          <div className="mb-1.5 flex items-center justify-between text-[11.5px]">
            <span className="text-ink-soft">{phase}...</span>
            <span className="font-mono font-semibold text-ink">{percent}%</span>
          </div>
          <ProgressBar value={percent} label={`${repository.fullName}: ${phase}`} />
        </div>
      ) : null}

      <div className="mt-4 flex items-center gap-2">
        <Button
          variant="secondary"
          size="sm"
          loading={Boolean(phase)}
          leadingIcon={<Package className="size-3.5" />}
          onClick={backUp}
        >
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
    </Card>
  );
}
