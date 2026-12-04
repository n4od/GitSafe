import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { UpdateInfo } from "@/lib/bindings/UpdateInfo";
import { pendingUpdate } from "@/lib/update-commands";
import { useUpdateStore } from "@/stores/update";

export const UPDATE_AVAILABLE_EVENT = "update://available";

/**
 * Connects the launch update check to the store. Mounted once, at the root.
 *
 * Subscribe first, then catch up: a check that finished while the listener was
 * being registered would otherwise be dropped and the user never told.
 */
export function useUpdateBridge(): void {
  const announce = useUpdateStore((store) => store.announce);

  useEffect(() => {
    let active = true;
    let stop: (() => void) | undefined;

    const connect = async () => {
      try {
        const unsubscribe = await listen<UpdateInfo>(UPDATE_AVAILABLE_EVENT, (event) => {
          if (active) announce(event.payload);
        });
        if (active) stop = unsubscribe;
        else unsubscribe();
      } catch (error) {
        console.error("could not subscribe to update events", error);
      }

      try {
        const found = await pendingUpdate();
        if (active && found) announce(found);
      } catch (error) {
        // Not fatal: a manual check still works. Losing the startup notice is
        // the only cost.
        console.error("could not read the last update check", error);
      }
    };

    void connect();
    return () => {
      active = false;
      stop?.();
    };
  }, [announce]);
}
