import { create } from "zustand";
import {
  applyTheme,
  readThemeMode,
  syncNativeTheme,
  watchSystemTheme,
  writeThemeMode,
  type ResolvedTheme,
  type ThemeMode,
} from "@/lib/theme";

interface ThemeState {
  /** The user's preference. */
  mode: ThemeMode;
  /** What that preference currently resolves to. */
  resolved: ResolvedTheme;
  setMode: (mode: ThemeMode) => void;
  hydrate: () => void;
}

export const useThemeStore = create<ThemeState>((set) => ({
  mode: "system",
  resolved: "light",
  setMode: (mode) => {
    writeThemeMode(mode);
    set({ mode, resolved: applyTheme(mode) });
    void syncNativeTheme(mode);
  },
  hydrate: () => {
    const mode = readThemeMode();
    set({ mode, resolved: applyTheme(mode) });
    void syncNativeTheme(mode);
  },
}));

let started = false;

/**
 * Apply the stored theme before first paint and keep following the OS while the
 * user has not pinned a mode. Called once from `main.tsx`.
 */
export function initTheme(): void {
  if (started) {
    return;
  }
  started = true;

  useThemeStore.getState().hydrate();

  watchSystemTheme(() => {
    if (useThemeStore.getState().mode !== "system") {
      return;
    }
    const resolved = applyTheme("system");
    useThemeStore.setState({ resolved });
  });
}
