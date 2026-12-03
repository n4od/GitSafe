import { create } from "zustand";
import type { AuthSession } from "@/lib/bindings/AuthSession";
import type { AuthSnapshot } from "@/lib/bindings/AuthSnapshot";

interface AuthStore {
  snapshot: AuthSnapshot | null;
  setSnapshot: (snapshot: AuthSnapshot) => void;
}

/** Auth state is pushed from Rust over `auth://state`; the store just holds it. */
export const useAuthStore = create<AuthStore>((set) => ({
  snapshot: null,
  setSnapshot: (snapshot) => set({ snapshot }),
}));

/** The signed-in user, or `null`. */
export function useSession(): AuthSession | null {
  return useAuthStore((store) => {
    const state = store.snapshot?.state;
    if (state && state.phase === "authorized") return state.session;
    return null;
  });
}
