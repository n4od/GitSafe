import { afterEach, describe, expect, it, vi } from "vitest";
import { resolveTheme } from "@/lib/theme";

function stubPrefersDark(dark: boolean): void {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: dark,
    media: query,
    onchange: null,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => false,
  }));
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("resolveTheme", () => {
  it("pins an explicit mode regardless of the OS", () => {
    stubPrefersDark(true);
    expect(resolveTheme("light")).toBe("light");
    expect(resolveTheme("dark")).toBe("dark");
  });

  it("follows the OS preference in system mode", () => {
    stubPrefersDark(true);
    expect(resolveTheme("system")).toBe("dark");

    stubPrefersDark(false);
    expect(resolveTheme("system")).toBe("light");
  });
});
