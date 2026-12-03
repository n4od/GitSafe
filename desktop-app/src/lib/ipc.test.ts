import { describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { GitSafeError } from "@/lib/errors";
import { call } from "@/lib/ipc";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const invokeMock = vi.mocked(invoke);

describe("call", () => {
  it("returns the command result", async () => {
    invokeMock.mockResolvedValueOnce({ ok: true });
    await expect(call("system_info")).resolves.toEqual({ ok: true });
  });

  it("wraps a backend error payload in a GitSafeError", async () => {
    invokeMock.mockRejectedValueOnce({
      code: "not_found",
      message: "missing",
      retryable: false,
    });

    await expect(call("nope")).rejects.toBeInstanceOf(GitSafeError);
  });
});
