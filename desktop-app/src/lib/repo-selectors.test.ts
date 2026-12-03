import { describe, expect, it } from "vitest";
import type { RepositoryView } from "@/lib/bindings/RepositoryView";
import { countByScope, filterRepositories } from "@/lib/repo-selectors";

function repository(
  githubId: number,
  fullName: string,
  overrides: Partial<RepositoryView> = {},
): RepositoryView {
  return {
    githubId,
    fullName,
    private: false,
    fork: false,
    archived: false,
    defaultBranch: "main",
    sizeKb: 1,
    pushedAt: null,
    selected: false,
    lastError: null,
    lastBackupStatus: null,
    lastBackupAt: null,
    ...overrides,
  };
}

const REPOSITORIES: RepositoryView[] = [
  repository(1, "acme/private-api", { private: true, lastBackupStatus: "succeeded" }),
  repository(2, "acme/public-web"),
  repository(3, "other/tool", { lastBackupStatus: "failed" }),
];

describe("repository selectors", () => {
  it("filters by a case-insensitive name query", () => {
    const result = filterRepositories(REPOSITORIES, "API", "all");
    expect(result.map((item) => item.fullName)).toEqual(["acme/private-api"]);
  });

  it("filters by visibility", () => {
    expect(
      filterRepositories(REPOSITORIES, "", "private").map((item) => item.githubId),
    ).toEqual([1]);
    expect(filterRepositories(REPOSITORIES, "", "public")).toHaveLength(2);
  });

  it("separates backed-up from never-backed-up", () => {
    expect(
      filterRepositories(REPOSITORIES, "", "backed-up").map((item) => item.githubId),
    ).toEqual([1]);
    expect(
      filterRepositories(REPOSITORIES, "", "never").map((item) => item.githubId),
    ).toEqual([2]);
  });

  it("counts every scope", () => {
    expect(countByScope(REPOSITORIES)).toEqual({
      all: 3,
      private: 1,
      public: 2,
      "backed-up": 1,
      never: 1,
    });
  });
});
