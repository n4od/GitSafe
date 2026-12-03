import { open } from "@tauri-apps/plugin-dialog";
import { call } from "@/lib/ipc";

export function getDestination(): Promise<string> {
  return call("settings_destination");
}

export function setDestination(path: string): Promise<void> {
  return call("settings_set_destination", { path });
}

/** Opens the OS folder picker and stores the choice. Returns the new folder. */
export async function chooseDestination(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Choose a backup folder",
  });
  if (typeof selected !== "string") return null;
  await setDestination(selected);
  return selected;
}
