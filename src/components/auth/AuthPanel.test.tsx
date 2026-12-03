import { afterEach, describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { AuthPanel } from "@/components/auth/AuthPanel";
import type { AuthSnapshot } from "@/lib/bindings/AuthSnapshot";
import { useAuthStore } from "@/stores/auth";

vi.mock("@/lib/auth-commands", () => ({
  getAuthSnapshot: vi.fn(),
  startSignIn: vi.fn(() =>
    Promise.resolve({ configured: true, state: { phase: "signedOut" } }),
  ),
  cancelSignIn: vi.fn(() =>
    Promise.resolve({ configured: true, state: { phase: "signedOut" } }),
  ),
  signOut: vi.fn(),
  refreshSession: vi.fn(),
  openVerificationUri: vi.fn(() => Promise.resolve()),
}));

function setSnapshot(snapshot: AuthSnapshot): void {
  useAuthStore.setState({ snapshot });
}

afterEach(() => {
  useAuthStore.setState({ snapshot: null });
});

describe("AuthPanel", () => {
  it("asks for configuration when no client id is set", () => {
    setSnapshot({ configured: false, state: { phase: "signedOut" } });
    render(<AuthPanel />);

    expect(screen.getByText(/sign-in is not configured/i)).toBeInTheDocument();
  });

  it("offers sign-in when signed out and configured", () => {
    setSnapshot({ configured: true, state: { phase: "signedOut" } });
    render(<AuthPanel />);

    expect(
      screen.getByRole("button", { name: /sign in with github/i }),
    ).toBeInTheDocument();
  });

  it("shows the device code while awaiting the user", () => {
    setSnapshot({
      configured: true,
      state: {
        phase: "awaitingUser",
        userCode: "ABCD-1234",
        verificationUri: "https://github.com/login/device",
        expiresAt: new Date(Date.now() + 60_000).toISOString(),
      },
    });
    render(<AuthPanel />);

    expect(screen.getByText("ABCD-1234")).toBeInTheDocument();
  });

  it("shows the failure message with a retry", () => {
    setSnapshot({
      configured: true,
      state: { phase: "failed", code: "config", message: "no good" },
    });
    render(<AuthPanel />);

    expect(screen.getByText("no good")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /try again/i })).toBeInTheDocument();
  });
});
