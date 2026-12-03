import { describe, expect, it } from "vitest";
import { formatRelative } from "@/lib/format";

const NOW = new Date("2026-12-03T12:00:00.000Z");
const ago = (ms: number) => new Date(NOW.getTime() - ms).toISOString();

describe("formatRelative", () => {
  it("says just now under a minute", () => {
    expect(formatRelative(ago(5_000), NOW)).toBe("just now");
  });

  it("formats minutes, hours and days", () => {
    expect(formatRelative(ago(5 * 60_000), NOW)).toBe("5m ago");
    expect(formatRelative(ago(2 * 3_600_000), NOW)).toBe("2h ago");
    expect(formatRelative(ago(3 * 86_400_000), NOW)).toBe("3d ago");
  });

  it("describes future timestamps", () => {
    expect(formatRelative(new Date(NOW.getTime() + 90 * 60_000).toISOString(), NOW)).toBe(
      "in 1h",
    );
  });

  it("falls back to an absolute date beyond a month, and for bad input", () => {
    expect(formatRelative(ago(90 * 86_400_000), NOW)).not.toContain("ago");
    expect(formatRelative("not-a-date", NOW)).toBe("not-a-date");
  });
});
