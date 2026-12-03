import { openUrl } from "@tauri-apps/plugin-opener";
import type { AuthSnapshot } from "@/lib/bindings/AuthSnapshot";
import { call } from "@/lib/ipc";

export function getAuthSnapshot(): Promise<AuthSnapshot> {
  return call("auth_get_snapshot");
}

export function startSignIn(): Promise<AuthSnapshot> {
  return call("auth_start");
}

export function cancelSignIn(): Promise<AuthSnapshot> {
  return call("auth_cancel");
}

export function signOut(): Promise<AuthSnapshot> {
  return call("auth_sign_out");
}

export function refreshSession(): Promise<AuthSnapshot> {
  return call("auth_refresh");
}

/** Opens the GitHub verification page in the user's browser. */
export function openVerificationUri(uri: string): Promise<void> {
  return openUrl(uri);
}
