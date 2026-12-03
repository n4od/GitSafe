import { open } from "@tauri-apps/plugin-dialog";
import type { SettingsView } from "@/lib/bindings/SettingsView";
import { call } from "@/lib/ipc";

export function getSettings(): Promise<SettingsView> {
  return call("settings_get");
}

export function saveSettings(settings: SettingsView): Promise<void> {
  return call("settings_save", { settings });
}

/** Opens the OS folder picker. Returns the chosen folder, or null if cancelled. */
export async function chooseFolder(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Choose a backup folder",
  });
  return typeof selected === "string" ? selected : null;
}
