import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { call } from "@/lib/ipc";

/** Reads the cached repositories (no network). */
export function listRepositories(): Promise<RepositoryView[]> {
  return call("repos_list");
}

/** Fetches every accessible repository from GitHub and refreshes the cache. */
export function refreshRepositories(): Promise<RepositoryView[]> {
  return call("repos_available");
}
