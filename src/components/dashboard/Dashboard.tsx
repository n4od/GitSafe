import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { FolderCog, RefreshCw, UploadCloud } from "lucide-react";
import { BackupHistoryDialog } from "@/components/dashboard/BackupHistoryDialog";
import { FilterBar } from "@/components/dashboard/FilterBar";
import { RepositoryCard } from "@/components/dashboard/RepositoryCard";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody } from "@/components/primitives/Card";
import { Spinner } from "@/components/primitives/Spinner";
import { EmptyState } from "@/components/shell/EmptyState";
import { useDestination } from "@/hooks/useDestination";
import { useRepos } from "@/hooks/useRepos";
import { startAllBackups } from "@/lib/backup-commands";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { countByScope, filterRepositories, type RepoScope } from "@/lib/repo-selectors";
import { toast } from "@/stores/toasts";

export function Dashboard() {
  const { repositories, loading, error, refresh } = useRepos(true);
  const destination = useDestination();
  const [query, setQuery] = useState("");
  const [scope, setScope] = useState<RepoScope>("all");
  const [historyRepo, setHistoryRepo] = useState<RepositoryView | null>(null);
  const [backingAll, setBackingAll] = useState(false);

  // A finished backup changes the last-backup status; reload the cache.
  useEffect(() => {
    const finished = listen("backup://finished", () => {
      void refresh();
    });
    return () => {
      void finished.then((stop) => stop());
    };
  }, [refresh]);

  const visible = filterRepositories(repositories, query, scope);
  const counts = countByScope(repositories);

  function backUpAll(): void {
    setBackingAll(true);
    void startAllBackups()
      .then((count) => {
        toast("info", `Queued ${count} ${count === 1 ? "backup" : "backups"}`);
      })
      .catch((cause: unknown) => {
        toast(
          "error",
          "Could not start backups",
          cause instanceof Error ? cause.message : "Unknown error",
        );
      })
      .finally(() => {
        setBackingAll(false);
      });
  }

  function chooseFolder(): void {
    void destination.choose().catch((cause: unknown) => {
      toast(
        "error",
        "Could not choose a folder",
        cause instanceof Error ? cause.message : "Unknown error",
      );
    });
  }

  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-4 px-6 py-6">
      <div className="flex flex-wrap items-center gap-2">
        <h1 className="text-lg font-semibold tracking-tight text-ink">Repositories</h1>
        <span className="text-xs text-ink-muted">{repositories.length} cached</span>
        <div className="ml-auto flex items-center gap-2">
          <Button
            variant="ghost"
            size="sm"
            leadingIcon={<FolderCog className="size-3.5" />}
            onClick={chooseFolder}
            title={destination.destination}
          >
            Folder
          </Button>
          <Button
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
          <Button
            variant="primary"
            size="sm"
            loading={backingAll}
            disabled={repositories.length === 0}
            leadingIcon={<UploadCloud className="size-3.5" />}
            onClick={backUpAll}
          >
            Back up all
          </Button>
        </div>
      </div>

      <p className="truncate text-[11px] text-ink-muted" title={destination.destination}>
        Backups go to {destination.destination || "…"}
      </p>

      {error ? (
        <Card>
          <CardBody>
            <p className="selectable text-xs text-bad">{error}</p>
          </CardBody>
        </Card>
      ) : null}

      {loading && repositories.length === 0 ? (
        <div className="flex items-center gap-2 text-xs text-ink-muted">
          <Spinner className="size-4" />
          Loading repositories…
        </div>
      ) : repositories.length === 0 ? (
        <EmptyState
          title="No repositories yet"
          description="Click Refresh to fetch the repositories your token can reach."
        />
      ) : (
        <>
          <FilterBar
            query={query}
            scope={scope}
            counts={counts}
            onQuery={setQuery}
            onScope={setScope}
          />
          {visible.length === 0 ? (
            <EmptyState
              title="Nothing matches"
              description="Try a different search or filter."
            />
          ) : (
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {visible.map((repository) => (
                <RepositoryCard
                  key={repository.githubId}
                  repository={repository}
                  onHistory={setHistoryRepo}
                />
              ))}
            </div>
          )}
        </>
      )}

      {historyRepo ? (
        <BackupHistoryDialog
          repository={historyRepo}
          onClose={() => {
            setHistoryRepo(null);
          }}
        />
      ) : null}
    </div>
  );
}
