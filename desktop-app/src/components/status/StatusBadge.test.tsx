import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { StatusBadge } from "@/components/status/StatusBadge";

describe("StatusBadge", () => {
  it("renders the canonical label for a status", () => {
    render(<StatusBadge status="failed" />);
    expect(screen.getByText("Failed")).toBeInTheDocument();
  });

  it("renders a label for a running backup", () => {
    render(<StatusBadge status="running" />);
    expect(screen.getByText("Backing up")).toBeInTheDocument();
  });
});
