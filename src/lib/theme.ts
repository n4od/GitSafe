/**
 * Theme helpers.
 *
 * The preference is one of three modes: follow the OS (`system`), or pin
 * `light` / `dark`. The resolved theme is written onto `<html data-theme>` and
 * drives both the CSS custom properties in `styles/tokens.css` and the `dark:`
 * utility variant.
 */

export type ThemeMode = "system" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";

const STORAGE_KEY = "gitsafe.theme";
const DARK_QUERY = "(prefers-color-scheme: dark)";

export function readThemeMode(): ThemeMode {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === "light" || stored === "dark" || stored === "system") {
      return stored;
    }
  } catch {
    // Storage can be unavailable; fall back to following the OS.
  }
  return "system";
}

export function writeThemeMode(mode: ThemeMode): void {
  try {
    localStorage.setItem(STORAGE_KEY, mode);
  } catch {
    // Non-fatal: the choice just will not survive a restart.
  }
}

export function systemPrefersDark(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia(DARK_QUERY).matches
  );
}

export function resolveTheme(mode: ThemeMode): ResolvedTheme {
  if (mode === "system") {
    return systemPrefersDark() ? "dark" : "light";
  }
  return mode;
}

/** Resolve `mode`, write the result onto the document, and return it. */
export function applyTheme(mode: ThemeMode): ResolvedTheme {
  const resolved = resolveTheme(mode);
  const root = document.documentElement;
  root.dataset.theme = resolved;
  root.style.colorScheme = resolved;
  return resolved;
}

export interface SystemThemeListener {
  unsubscribe: () => void;
}

/** Calls `onChange` when the OS theme flips. Returns an unsubscribe. */
export function watchSystemTheme(onChange: () => void): SystemThemeListener {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return { unsubscribe: () => {} };
  }
  const query = window.matchMedia(DARK_QUERY);
  const listener = () => {
    onChange();
  };
  query.addEventListener("change", listener);
  return {
    unsubscribe: () => {
      query.removeEventListener("change", listener);
    },
  };
}

/**
 * Best-effort sync of the native window chrome (title bar, scrollbars) to the
 * theme. Outside Tauri — tests, a plain Vite page — this is a no-op.
 */
export async function syncNativeTheme(mode: ThemeMode): Promise<void> {
  const bridge = (window as unknown as { __TAURI_INTERNALS__?: unknown })
    .__TAURI_INTERNALS__;
  if (!bridge) {
    return;
  }
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    // `null` lets the OS decide, which is what "system" means.
    await getCurrentWindow().setTheme(mode === "system" ? null : mode);
  } catch {
    // The webview CSS still matches; the native chrome is just cosmetic.
  }
}
