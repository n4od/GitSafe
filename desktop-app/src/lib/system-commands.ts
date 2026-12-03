import { call } from "@/lib/ipc";

/** Reveals a bundle in the OS file manager. */
export function revealPath(path: string): Promise<void> {
  return call("system_reveal", { path });
}
