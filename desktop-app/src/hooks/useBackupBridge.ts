import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { BackupFinished } from "@/lib/bindings/BackupFinished";
import type { BackupProgress } from "@/lib/bindings/BackupProgress";
import { useBackupStore } from "@/stores/backups";
import { toast } from "@/stores/toasts";

/**
 * Connects backup progress and completion events to the store and to toasts.
 * Mounted once, at the root.
 */
export function useBackupBridge(): void {
  const setPhase = useBackupStore((store) => store.setPhase);
  const clear = useBackupStore((store) => store.clear);

  useEffect(() => {
    const progress = listen<BackupProgress>("backup://progress", (event) => {
      setPhase(event.payload.githubId, event.payload.phase);
    });

    const finished = listen<BackupFinished>("backup://finished", (event) => {
      const result = event.payload;
      clear(result.githubId);

      switch (result.status) {
        case "succeeded":
          toast(
            "success",
            "Backup complete",
            `${result.bundleName ?? "bundle"} · ${formatSize(result.sizeBytes)}`,
          );
          break;
        case "failed":
          toast("error", "Backup failed", result.error ?? "Unknown error");
          break;
        case "cancelled":
          toast("info", "Backup cancelled");
          break;
        case "skipped":
          toast("info", "Backup skipped", "No changes since the last backup.");
          break;
        default:
          break;
      }
    });

    return () => {
      void progress.then((stop) => stop());
      void finished.then((stop) => stop());
    };
  }, [setPhase, clear]);
}

function formatSize(bytes: number): string {
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${bytes} B`;
}
