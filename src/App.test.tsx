import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import App from "@/App";

vi.mock("@/lib/ipc", () => ({
  call: vi.fn(() =>
    Promise.resolve({ app_version: "0.1.0", os: "windows", arch: "x86_64" }),
  ),
}));

vi.mock("@/lib/auth-commands", () => ({
  getAuthSnapshot: () =>
    Promise.resolve({ configured: true, state: { phase: "signedOut" } }),
  startSignIn: vi.fn(),
  cancelSignIn: vi.fn(),
  signOut: vi.fn(),
  refreshSession: vi.fn(),
  openVerificationUri: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

describe("App", () => {
  it("renders the shell and the sign-in panel", async () => {
    render(<App />);

    expect(screen.getByText("GitSafe Desktop")).toBeInTheDocument();
    expect(
      await screen.findByRole("button", { name: /sign in with github/i }),
    ).toBeInTheDocument();
  });
});
