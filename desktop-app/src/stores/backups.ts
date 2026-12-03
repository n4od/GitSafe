import { create } from "zustand";

interface BackupStore {
  /** In-flight phase per repository id. Absent means nothing is running. */
  phases: Record<number, string>;
  setPhase: (githubId: number, phase: string) => void;
  clear: (githubId: number) => void;
}

export const useBackupStore = create<BackupStore>((set) => ({
  phases: {},

  setPhase: (githubId, phase) =>
    set((state) => ({ phases: { ...state.phases, [githubId]: phase } })),

  clear: (githubId) =>
    set((state) => {
      const phases = { ...state.phases };
      delete phases[githubId];
      return { phases };
    }),
}));
