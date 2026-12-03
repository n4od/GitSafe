import { describe, expect, it } from "vitest";
import {
  ALL_BACKUP_STATUSES,
  BACKUP_STATUS,
  isTerminal,
  statusMeta,
  worstOf,
} from "@/lib/backup-status";

describe("backup status vocabulary", () => {
  it("covers every status exactly once", () => {
    expect(new Set(ALL_BACKUP_STATUSES).size).toBe(ALL_BACKUP_STATUSES.length);
    expect([...ALL_BACKUP_STATUSES].sort()).toEqual(Object.keys(BACKUP_STATUS).sort());
  });

  it("gives every status a label and a tone", () => {
    for (const status of ALL_BACKUP_STATUSES) {
      const meta = statusMeta(status);
      expect(meta.label.length).toBeGreaterThan(0);
      expect(meta.tone.length).toBeGreaterThan(0);
    }
  });

  it("marks only finished states terminal", () => {
    expect(isTerminal("never")).toBe(false);
    expect(isTerminal("queued")).toBe(false);
    expect(isTerminal("running")).toBe(false);
    expect(isTerminal("succeeded")).toBe(true);
    expect(isTerminal("failed")).toBe(true);
    expect(isTerminal("cancelled")).toBe(true);
    expect(isTerminal("skipped")).toBe(true);
  });

  it("picks the most attention-worthy status", () => {
    expect(worstOf([])).toBe("never");
    expect(worstOf(["succeeded", "never"])).toBe("never");
    expect(worstOf(["succeeded", "running"])).toBe("running");
    expect(worstOf(["running", "failed", "succeeded"])).toBe("failed");
    expect(worstOf(["succeeded"])).toBe("succeeded");
  });
});
