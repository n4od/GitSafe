import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { UpdateInfo } from "@/lib/bindings/UpdateInfo";
import type { UpdateProgress } from "@/lib/bindings/UpdateProgress";
import { pendingUpdate } from "@/lib/update-commands";
import { useUpdateStore } from "@/stores/update";

export const UPDATE_AVAILABLE_EVENT = "update://available";
export const UPDATE_PROGRESS_EVENT = "update://progress";
export const UPDATE_INSTALLING_EVENT = "update://installing";

/**
 * Connects the updater's events to the store. Mounted once, at the root.
 *
 * Subscribe first, then catch up: a check that finished while the listener was
 * being registered would otherwise be dropped and the user never told.
 */
export function useUpdateBridge(): void {
  const announce = useUpdateStore((store) => store.announce);
  const reportProgress = useUpdateStore((store) => store.reportProgress);
  const markInstalling = useUpdateStore((store) => store.markInstalling);

  useEffect(() => {
    let active = true;
    const stops: Array<() => void> = [];

    const connect = async () => {
      const subscriptions = await Promise.allSettled([
        listen<UpdateInfo>(UPDATE_AVAILABLE_EVENT, (event) => {
          if (active) announce(event.payload);
        }),
        listen<UpdateProgress>(UPDATE_PROGRESS_EVENT, (event) => {
          if (active) reportProgress(event.payload);
        }),
        listen(UPDATE_INSTALLING_EVENT, () => {
          if (active) markInstalling();
        }),
      ]);

      for (const result of subscriptions) {
        if (result.status === "fulfilled") {
          if (active) stops.push(result.value);
          else result.value();
        } else {
          console.error("could not subscribe to an update event", result.reason);
        }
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
      for (const stop of stops) stop();
    };
  }, [announce, reportProgress, markInstalling]);
}
