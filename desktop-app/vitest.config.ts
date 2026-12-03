import { fileURLToPath, URL } from "node:url";
import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],

  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },

  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./src/test/setup.ts"],
    include: ["src/**/*.test.{ts,tsx}"],
    restoreMocks: true,
    coverage: {
      provider: "v8",
      reporter: ["text", "lcov"],
      // Logic-bearing code only. Coverage thresholds land with the release
      // hardening milestone (M9) rather than gating the first scaffold.
      include: ["src/lib/**", "src/stores/**", "src/components/primitives/**"],
      exclude: ["src/lib/bindings/**", "src/**/*.test.*"],
    },
  },
});
