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
      <div className="relative">
        <Search
          className="pointer-events-none absolute left-2 top-1/2 size-3.5 -translate-y-1/2 text-ink-muted"
          aria-hidden="true"
        />
        <input
          type="search"
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          placeholder="Filter repositories…"
          aria-label="Filter repositories"
          className="h-8 w-64 rounded-control bg-overlay pl-7 pr-2 text-xs text-ink placeholder:text-ink-muted focus-visible:outline-none"
        />
      </div>
      <div className="flex items-center gap-1">
        {REPO_SCOPES.map((item) => (
          <button
            key={item}
            type="button"
            onClick={() => onScope(item)}
            className={cn(
              "rounded-control px-2.5 py-1 text-[11px] font-medium transition-colors",
              item === scope
                ? "bg-accent/15 text-accent"
                : "text-ink-soft hover:bg-raised hover:text-ink",
            )}
          >
            {LABELS[item]} <span className="text-ink-muted">{counts[item]}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
