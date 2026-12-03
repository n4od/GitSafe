import { useCallback, useEffect, useState } from "react";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { listRepositories, refreshRepositories } from "@/lib/repo-commands";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : "Could not load repositories.";
}

/**
 * Reads the cached repositories on mount and refreshes them from GitHub on
 * demand. An empty cache (a fresh install or first sign-in) is filled
 * automatically, so the dashboard is never empty just because Refresh was not
 * pressed.
 */
export function useRepos(enabled: boolean) {
  const [repositories, setRepositories] = useState<RepositoryView[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!enabled) return;

    let active = true;

    void listRepositories()
      .then((cached) => {
        if (!active) return;
        setRepositories(cached);
        setError(null);
        if (cached.length > 0) return;

        // Empty cache: fetch from GitHub without waiting for a click.
        setLoading(true);
        return refreshRepositories()
          .then((fresh) => {
            if (active) setRepositories(fresh);
          })
          .catch((cause: unknown) => {
            if (active) setError(messageOf(cause));
          })
          .finally(() => {
            if (active) setLoading(false);
          });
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
