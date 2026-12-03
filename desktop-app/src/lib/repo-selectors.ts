import type { RepositoryView } from "@/lib/bindings/RepositoryView";

export type RepoScope = "all" | "private" | "public" | "backed-up" | "never";

export const REPO_SCOPES: readonly RepoScope[] = [
  "all",
  "private",
  "public",
  "backed-up",
  "never",
];

/** Applies the free-text query and the scope tab to the repository list. */
export function filterRepositories(
  repositories: readonly RepositoryView[],
  query: string,
  scope: RepoScope,
): RepositoryView[] {
  const needle = query.trim().toLowerCase();

  return repositories.filter((repository) => {
    if (needle && !repository.fullName.toLowerCase().includes(needle)) {
      return false;
    }

    switch (scope) {
      case "private":
        return repository.private;
      case "public":
        return !repository.private;
      case "backed-up":
        return repository.lastBackupStatus === "succeeded";
      case "never":
        return repository.lastBackupStatus === null;
      default:
        return true;
    }
  });
}

export function countByScope(
  repositories: readonly RepositoryView[],
): Record<RepoScope, number> {
  return {
    all: repositories.length,
    private: repositories.filter((repository) => repository.private).length,
    public: repositories.filter((repository) => !repository.private).length,
    "backed-up": repositories.filter(
      (repository) => repository.lastBackupStatus === "succeeded",
    ).length,
    never: repositories.filter((repository) => repository.lastBackupStatus === null)
      .length,
  };
}
