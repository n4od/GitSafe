import { RefreshCw } from "lucide-react";
import { Badge } from "@/components/primitives/Badge";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody, CardHeader } from "@/components/primitives/Card";
import { Spinner } from "@/components/primitives/Spinner";
import { useRepos } from "@/hooks/useRepos";
import { startBackup } from "@/lib/backup-commands";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { useBackupStore } from "@/stores/backups";
import { toast } from "@/stores/toasts";

/** A compact cache view. The full dashboard grid arrives in M6. */
export function RepositoryList() {
  const { repositories, loading, error, refresh } = useRepos(true);

  return (
    <Card>
      <CardHeader>
        <span className="text-xs font-medium text-ink-soft">Repositories</span>
        <span className="text-[11px] text-ink-muted">{repositories.length} cached</span>
        <Button
          className="ml-auto"
          variant="secondary"
          size="sm"
          loading={loading}
          leadingIcon={<RefreshCw className="size-3.5" />}
          onClick={() => {
            void refresh();
          }}
        >
          Refresh
        </Button>
      </CardHeader>
      <CardBody className="space-y-2">
        {error ? <p className="selectable text-xs text-bad">{error}</p> : null}
        {loading && repositories.length === 0 ? (
          <div className="flex items-center gap-2 text-xs text-ink-muted">
            <Spinner className="size-3.5" />
            Loading repositories…
          </div>
        ) : repositories.length === 0 ? (
          <p className="text-xs leading-5 text-ink-soft">
            No repositories cached yet. Click Refresh to fetch them from GitHub.
          </p>
        ) : (
          <ul className="divide-y divide-line">
            {repositories.map((repository) => (
              <RepositoryRow key={repository.githubId} repository={repository} />
            ))}
          </ul>
        )}
      </CardBody>
    </Card>
  );
}

function RepositoryRow({ repository }: { repository: RepositoryView }) {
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
    <li className="flex items-center gap-2 py-2 text-xs">
      <span className="truncate font-medium text-ink">{repository.fullName}</span>
      {repository.private ? (
        <Badge tone="warning">private</Badge>
      ) : (
        <Badge tone="neutral">public</Badge>
      )}
      {repository.archived ? <Badge tone="neutral">archived</Badge> : null}
      <span className="ml-auto whitespace-nowrap text-ink-muted">
        {formatSize(repository.sizeKb)}
      </span>
      {phase ? (
        <span className="flex w-24 items-center justify-end gap-1.5 text-[11px] text-ink-muted">
          <Spinner className="size-3.5" />
          {phase}
        </span>
      ) : (
        <Button variant="secondary" size="sm" onClick={backUp}>
          Back up
        </Button>
      )}
    </li>
  );
}

function formatSize(sizeKb: number): string {
  if (sizeKb >= 1024) return `${(sizeKb / 1024).toFixed(1)} MB`;
  return `${sizeKb} KB`;
}
