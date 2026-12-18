import { defineConfig } from "vite";

// Todo se sirve desde el host: nada de CDN (AGENTS.md §6).
export default defineConfig({
  base: "/",
  build: { outDir: "dist", emptyOutDir: true, target: "es2020" },
});
