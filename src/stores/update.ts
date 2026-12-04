import { create } from "zustand";
import type { UpdateInfo } from "@/lib/bindings/UpdateInfo";
import type { UpdateProgress } from "@/lib/bindings/UpdateProgress";
import { toGitSafeError } from "@/lib/errors";
import { appVersion, checkForUpdate, installUpdate } from "@/lib/update-commands";
import { toast } from "@/stores/toasts";

/**
 * The five states the update UI cares about, as one value rather than a pile of
 * booleans. `idle` is the ordinary case and needs no message.
 */
export type UpdatePhase = "idle" | "checking" | "current" | "available" | "installing";

interface UpdateState {
  /** The version this build reports, read from the packaged app. */
  version: string | null;
  phase: UpdatePhase;
  /** A newer release, when `phase` is `available`. */
  available: UpdateInfo | null;
  /** Download progress while `phase` is `installing`. */
  progress: UpdateProgress | null;
  /** True once the download is verified and the installer is taking over. */
  installing: boolean;
  error: string | null;
  retryable: boolean;

  loadVersion: () => Promise<void>;
  announce: (info: UpdateInfo) => void;
  reportProgress: (progress: UpdateProgress) => void;
  markInstalling: () => void;
  check: () => Promise<void>;
  install: () => Promise<void>;
}

export const useUpdateStore = create<UpdateState>((set, get) => ({
  version: null,
  phase: "idle",
  available: null,
  progress: null,
  installing: false,
  error: null,
  retryable: false,

  loadVersion: async () => {
    try {
      set({ version: await appVersion() });
    } catch {
      // The version line is information, not function.
    }
  },

  announce: (info) => {
    const { available, phase } = get();
    // The event and the catch-up read can both deliver the same update,
    // depending on which wins. Tell the user once.
    if (phase === "available" && available?.version === info.version) return;
    set({ phase: "available", available: info, error: null });
    toast("info", `Version ${info.version} is available`, "Open Settings to install it.");
  },

  reportProgress: (progress) => {
    // Ignore a late chunk from an attempt that already ended.
    if (get().phase !== "installing") return;
    set({ progress });
  },

  markInstalling: () => {
    if (get().phase !== "installing") return;
    set({ installing: true });
  },

  check: async () => {
    set({ phase: "checking", error: null, retryable: false });
    try {
      const found = await checkForUpdate();
      if (found) {
        get().announce(found);
        return;
      }
      set({ phase: "current", available: null });
      toast("success", "You are up to date");
    } catch (cause) {
      const error = toGitSafeError(cause);
      set({
        phase: "idle",
        available: null,
        error: error.message,
        retryable: error.retryable,
      });
    }
  },

  install: async () => {
    set({ phase: "installing", error: null, progress: null, installing: false });
    try {
      await installUpdate();
      // Reaching here means the process did not go away, which is not what a
      // successful install looks like: on Windows the installer takes the app
      // down during the call, and elsewhere the backend restarts it. Put the
      // offer back rather than pretend something happened.
      set({ phase: "available", progress: null, installing: false });
    } catch (cause) {
      const error = toGitSafeError(cause);
      set({
        phase: "available",
        error: error.message,
        retryable: error.retryable,
        progress: null,
        installing: false,
      });
    }
  },
}));
