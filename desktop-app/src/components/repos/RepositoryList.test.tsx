import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { RepositoryList } from "@/components/repos/RepositoryList";

vi.mock("@/lib/repo-commands", () => ({
  listRepositories: vi.fn(() =>
    Promise.resolve([
      {
        githubId: 1,
        fullName: "acme/api",
        private: true,
        fork: false,
        archived: false,
        defaultBranch: "main",
        sizeKb: 2048,
        pushedAt: "2026-12-01T00:00:00Z",
        selected: false,
        lastError: null,
      },
      {
        githubId: 2,
        fullName: "acme/web",
        private: false,
        fork: false,
        archived: true,
        defaultBranch: "main",
        sizeKb: 512,
        pushedAt: null,
        selected: false,
        lastError: null,
      },
    ]),
  ),
  refreshRepositories: vi.fn(() => Promise.resolve([])),
}));

describe("RepositoryList", () => {
  it("renders the cached repositories", async () => {
    render(<RepositoryList />);

    expect(await screen.findByText("acme/api")).toBeInTheDocument();
    expect(screen.getByText("acme/web")).toBeInTheDocument();
    expect(screen.getByText("private")).toBeInTheDocument();
    expect(screen.getByText("archived")).toBeInTheDocument();
    expect(screen.getByText("2.0 MB")).toBeInTheDocument();
  });
});
