import { useCallback, useEffect, useState } from "react";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { listRepositories, refreshRepositories } from "@/lib/repo-commands";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "Could not load repositories.";
}

/**
 * Reads the cached repositories on mount and refreshes them from GitHub on
 * demand. Nothing hits the network until `refresh` is called.
 */
export function useRepos(enabled: boolean) {
  const [repositories, setRepositories] = useState<RepositoryView[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!enabled) return;

    let active = true;
    void listRepositories()
      .then((items) => {
        if (!active) return;
        setRepositories(items);
        setError(null);
      })
      .catch((cause: unknown) => {
        if (active) setError(messageOf(cause));
      });

    return () => {
      active = false;
    };
  }, [enabled]);

  const refresh = useCallback(async () => {
    if (!enabled) return;
    setLoading(true);
    try {
      setRepositories(await refreshRepositories());
      setError(null);
    } catch (cause) {
      setError(messageOf(cause));
    } finally {
      setLoading(false);
    }
  }, [enabled]);

  return { repositories, loading, error, refresh };
}
