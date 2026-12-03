import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Activity, CalendarClock, HardDrive, RefreshCw, UploadCloud } from "lucide-react";
import { BackupHistoryDialog } from "@/components/dashboard/BackupHistoryDialog";
import { FilterBar } from "@/components/dashboard/FilterBar";
import { RepositoryCard } from "@/components/dashboard/RepositoryCard";
import { Button } from "@/components/primitives/Button";
import { Card, CardBody } from "@/components/primitives/Card";
import { Spinner } from "@/components/primitives/Spinner";
import { EmptyState } from "@/components/shell/EmptyState";
import { useRepos } from "@/hooks/useRepos";
import { startAllBackups } from "@/lib/backup-commands";
import { statusMeta, toBackupStatus, type StatusTone } from "@/lib/backup-status";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import type { SettingsView } from "@/lib/bindings/SettingsView";
import { cn } from "@/lib/cn";
import { formatRelative } from "@/lib/format";
import { countByScope, filterRepositories, type RepoScope } from "@/lib/repo-selectors";
import { getSettings } from "@/lib/settings-commands";
import { toast } from "@/stores/toasts";

const TONE_DOT: Record<StatusTone, string> = {
  success: "bg-ok",
  warning: "bg-warn",
  danger: "bg-bad",
  info: "bg-accent",
  neutral: "bg-idle",
};

/** The repositories with a backup, most recent first. */
function recentActivity(repositories: readonly RepositoryView[]): RepositoryView[] {
  return repositories
    .filter((repository) => repository.lastBackupAt !== null)
    .slice()
    .sort(
      (a, b) =>
        new Date(b.lastBackupAt ?? 0).getTime() - new Date(a.lastBackupAt ?? 0).getTime(),
    )
    .slice(0, 4);
}

export function Dashboard() {
  const { repositories, loading, error, refresh } = useRepos(true);
  const [query, setQuery] = useState("");
  const [scope, setScope] = useState<RepoScope>("all");
  const [historyRepo, setHistoryRepo] = useState<RepositoryView | null>(null);
  const [backingAll, setBackingAll] = useState(false);
  const [settings, setSettings] = useState<SettingsView | null>(null);

  // A finished backup changes the last-backup status; reload the cache.
  useEffect(() => {
    const finished = listen("backup://finished", () => {
      void refresh();
    });
    return () => {
      void finished.then((stop) => stop());
    };
  }, [refresh]);

  // The archive card and the next-run card read the destination and schedule.
  useEffect(() => {
    let active = true;
    void getSettings()
      .then((next) => {
        if (active) setSettings(next);
      })
      .catch(() => {
        // The rail is supplementary; a failure here must not break the dashboard.
      });
    return () => {
      active = false;
    };
  }, []);

  const visible = filterRepositories(repositories, query, scope);
  const counts = countByScope(repositories);
  const backedUp = counts["backed-up"];
  const activity = useMemo(() => recentActivity(repositories), [repositories]);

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

  return (
    <div className="grid h-full grid-cols-[minmax(0,1fr)_332px] overflow-hidden">
      <div className="min-w-0 overflow-y-auto">
        <div className="flex flex-col gap-6 px-7 py-6">
          <header className="flex flex-wrap items-end justify-between gap-3">
            <div>
              <h1 className="font-display text-2xl font-bold tracking-[-0.03em] text-ink">
                Your repositories
              </h1>
              <p className="mt-1 text-[13px] text-ink-soft">
                {repositories.length} tracked, backed up locally — nothing uploaded
                anywhere.
              </p>
            </div>
            <div className="flex items-center gap-2">
              <Button
                variant="secondary"
                loading={loading}
                leadingIcon={<RefreshCw className="size-4" />}
                onClick={() => {
                  void refresh();
                }}
              >
                Refresh
              </Button>
              <Button
                variant="primary"
                loading={backingAll}
                disabled={repositories.length === 0}
                leadingIcon={<UploadCloud className="size-4" />}
                onClick={backUpAll}
              >
                Back up all
              </Button>
            </div>
          </header>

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
              Loading repositories...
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
                <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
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
        </div>
      </div>

      <aside className="flex min-h-0 flex-col gap-6 overflow-y-auto border-l border-line bg-raised px-6 py-6">
        <ArchiveCard
          destination={settings?.destination ?? null}
          total={repositories.length}
          backedUp={backedUp}
        />
        <ActivitySection items={activity} />
        <NextRunCard settings={settings} />
      </aside>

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

function ArchiveCard({
  destination,
  total,
  backedUp,
}: {
  destination: string | null;
  total: number;
  backedUp: number;
}) {
  const percent = total > 0 ? Math.round((backedUp / total) * 100) : 0;

  return (
    <div className="relative overflow-hidden rounded-card border border-white/10 bg-panel p-5 text-white shadow-[0_20px_40px_-24px_rgba(20,22,26,0.6)] dark:shadow-none">
      <div
        className="pointer-events-none absolute -right-12 -top-16 size-40 rounded-full bg-accent/50 blur-3xl dark:bg-accent/35"
        aria-hidden="true"
      />
      <div className="relative">
        <div className="text-[11px] font-medium text-white/60">Local archive</div>
        <div className="mt-2 flex items-baseline gap-2">
          <span className="font-display text-3xl font-extrabold tracking-[-0.03em]">
            {backedUp}
          </span>
          <span className="text-[13px] font-semibold text-white/55">
            saved of {total}
          </span>
        </div>
        <div className="mt-4 h-1.5 overflow-hidden rounded-full bg-white/15">
          <div
            className="h-full rounded-full bg-accent"
            style={{ width: `${percent}%` }}
          />
        </div>
        <div className="mt-3 flex items-center gap-1.5 text-[11px] text-white/55">
          <HardDrive className="size-3.5 shrink-0" aria-hidden="true" />
          <span className="truncate font-mono" title={destination ?? undefined}>
            {destination ?? "Destination not set"}
          </span>
        </div>
      </div>
    </div>
  );
}

function ActivitySection({ items }: { items: RepositoryView[] }) {
  return (
    <section>
      <div className="mb-3 flex items-center gap-2">
        <Activity className="size-4 text-ink-muted" aria-hidden="true" />
        <h2 className="font-display text-[13px] font-bold text-ink">Activity</h2>
      </div>
      {items.length === 0 ? (
        <p className="text-[12px] text-ink-muted">No backups yet.</p>
      ) : (
        <div className="flex flex-col">
          {items.map((repository) => {
            const { label, tone } = statusMeta(
              toBackupStatus(repository.lastBackupStatus),
            );
            return (
              <div
                key={repository.githubId}
                className="flex items-start gap-2.5 border-t border-line py-3 first:border-t-0 first:pt-0"
              >
                <span
                  className={cn("mt-1.5 size-2 shrink-0 rounded-full", TONE_DOT[tone])}
                  aria-hidden="true"
                />
                <div className="min-w-0">
                  <div className="truncate text-[12.5px] font-semibold text-ink">
                    {repository.fullName}
                  </div>
                  <div className="text-[11px] text-ink-muted">
                    {label}
                    {repository.lastBackupAt
                      ? ` · ${formatRelative(repository.lastBackupAt)}`
                      : ""}
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}

function NextRunCard({ settings }: { settings: SettingsView | null }) {
  let line = "Loading...";
  let detail = "Skips repositories backed up in the last 20 hours.";
  if (settings) {
    if (settings.scheduleEnabled) {
      line = `Every ${settings.scheduleIntervalHours} ${settings.scheduleIntervalHours === 1 ? "hour" : "hours"}`;
    } else if (settings.backupOnLaunch) {
      line = "On launch";
      detail = "Automatic scheduling is off.";
    } else {
      line = "Off";
      detail = "Enable a schedule in Settings.";
    }
  }

  return (
    <div className="rounded-card border border-line bg-surface p-4">
      <div className="flex items-start gap-3">
        <CalendarClock
          className="mt-0.5 size-4 shrink-0 text-ink-muted"
          aria-hidden="true"
        />
        <div className="min-w-0">
          <div className="text-[10.5px] font-bold uppercase tracking-[0.08em] text-ink-muted">
            Next scheduled run
          </div>
          <div className="mt-1 text-[14px] font-bold text-ink">{line}</div>
          <div className="mt-0.5 text-[12px] leading-5 text-ink-soft">{detail}</div>
        </div>
      </div>
    </div>
  );
}
