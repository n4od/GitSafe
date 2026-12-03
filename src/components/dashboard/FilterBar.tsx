import { Search } from "lucide-react";
import { cn } from "@/lib/cn";
import { REPO_SCOPES, type RepoScope } from "@/lib/repo-selectors";

const LABELS: Record<RepoScope, string> = {
  all: "All",
  private: "Private",
  public: "Public",
  "backed-up": "Backed up",
  never: "Never",
};

interface FilterBarProps {
  query: string;
  scope: RepoScope;
  counts: Record<RepoScope, number>;
  onQuery: (value: string) => void;
  onScope: (scope: RepoScope) => void;
}

export function FilterBar({ query, scope, counts, onQuery, onScope }: FilterBarProps) {
  return (
    <div className="flex flex-wrap items-center gap-2">
      {REPO_SCOPES.map((item) => {
        const active = item === scope;
        return (
          <button
            key={item}
            type="button"
            aria-pressed={active}
            onClick={() => onScope(item)}
            className={cn(
              "inline-flex items-center gap-1.5 rounded-full border px-3.5 py-1.5 text-[12.5px] font-semibold transition-colors",
              "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-surface",
              active
                ? "border-ink bg-ink text-surface"
                : "border-line bg-raised text-ink-soft hover:bg-overlay hover:text-ink",
            )}
          >
            {LABELS[item]}
            <span
              className={cn(
                "tabular-nums",
                active ? "text-surface/70" : "text-ink-muted",
              )}
            >
              {counts[item]}
            </span>
          </button>
        );
      })}

      <div className="relative ml-auto">
        <Search
          className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-ink-muted"
          aria-hidden="true"
        />
        <input
          type="search"
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          placeholder="Find a repository..."
          aria-label="Filter repositories"
          className="h-9 w-56 rounded-control border border-line bg-raised pl-9 pr-3 text-[13px] text-ink placeholder:text-ink-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        />
      </div>
    </div>
  );
}
