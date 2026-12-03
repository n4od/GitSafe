import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import App from "@/App";

vi.mock("@/lib/ipc", () => ({
  call: vi.fn(() =>
    Promise.resolve({ app_version: "0.1.0", os: "windows", arch: "x86_64" }),
  ),
}));

describe("App", () => {
  it("renders the foundation shell and the build info from the core", async () => {
    render(<App />);

    expect(screen.getByText("GitSafe Desktop")).toBeInTheDocument();
    expect(await screen.findByText("0.1.0")).toBeInTheDocument();
  });
});
