import type { UpdateInfo } from "@/lib/bindings/UpdateInfo";
import { call } from "@/lib/ipc";

/** The version the packaged app reports (the one the updater compares against). */
export function appVersion(): Promise<string> {
  return call("app_version");
}

/** Asks whether a newer release exists. */
export function checkForUpdate(): Promise<UpdateInfo | null> {
  return call("update_check");
}

/** The last check's answer, so the UI can catch up after subscribing. */
export function pendingUpdate(): Promise<UpdateInfo | null> {
  return call("update_pending");
}

/** Downloads and installs the newer release, then restarts. */
export function installUpdate(): Promise<void> {
  return call("update_install");
}
