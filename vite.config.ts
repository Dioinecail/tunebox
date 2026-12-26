import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // Finished builds refuse fonts that are written into the styles, which small
  // files are by default.
  build: { assetsInlineLimit: file => file.endsWith(".woff2") ? false : undefined },
  server: { host: "localhost", port: 1420, strictPort: true },
});
