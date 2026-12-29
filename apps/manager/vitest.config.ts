import { fileURLToPath, URL } from "node:url";
import { defineConfig } from "vitest/config";

// Unit tests of the pure modules (filters, selection, the profile store, the catalogues) and of what a page draws as text; no browser needed.
const folder = (path: string) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  resolve: { alias: { "@icons": folder("./src-tauri/icons"), "@": folder("./src") } },
  test: { include: ["src/**/*.test.{ts,tsx}"], environment: "node" },
});
