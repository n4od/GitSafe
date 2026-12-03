import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { AuthSnapshot } from "@/lib/bindings/AuthSnapshot";
import { getAuthSnapshot } from "@/lib/auth-commands";
import { useAuthStore } from "@/stores/auth";

/**
 * Connects the auth store to the backend exactly once, for the whole tree:
 * reads the current snapshot on mount, then follows `auth://state` events.
 */
export function useAuthBridge(): void {
  const setSnapshot = useAuthStore((store) => store.setSnapshot);

  useEffect(() => {
    let active = true;

    void getAuthSnapshot()
      .then((snapshot) => {
        if (active) setSnapshot(snapshot);
      })
      .catch((error: unknown) => {
        console.error("auth snapshot failed", error);
      });

    const unlisten = listen<AuthSnapshot>("auth://state", (event) => {
      setSnapshot(event.payload);
    });

    return () => {
      active = false;
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, [setSnapshot]);
}
