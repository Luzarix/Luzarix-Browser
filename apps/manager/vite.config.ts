import { fileURLToPath, URL } from "node:url";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The logo is the program's icon: `ci/program_build.py` names the folder it takes the icons from (`ci/brand.py`).
const icons = process.env.LB_ICONS ?? fileURLToPath(new URL("./src-tauri/icons", import.meta.url));

// Tauri serves the build from `dist`; in development it loads the dev server on a fixed port.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: { "@icons": icons, "@": fileURLToPath(new URL("./src", import.meta.url)) } },
  clearScreen: false,
  server: { port: 1440, strictPort: true },
  build: { target: "chrome120", outDir: "dist", emptyOutDir: true },
});
