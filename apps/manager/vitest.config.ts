import { fileURLToPath, URL } from "node:url";
import { defineConfig } from "vitest/config";

// Unit tests of the pure modules (filters, selection, the profile store, the catalogues) and of what a page draws as text; no browser needed.
export default defineConfig({
  resolve: { alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) } },
  test: { include: ["src/**/*.test.{ts,tsx}"], environment: "node" },
});
