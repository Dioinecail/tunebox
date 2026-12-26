import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig, type Plugin } from "vite";

// A path on Windows starts with the drive, not with a slash.
const here = (path: string) => decodeURIComponent(new URL(path, import.meta.url).pathname).replace(/^\/(?=[a-z]:)/i, "");
const mine = (file?: string) => file?.replaceAll("\\", "/").includes("/src/lib/");

/** The page draws with the app's own code. What would talk to the program or its
 *  library is swapped for a stand-in, and choices are forgotten with the tab. */
const borrowed: Plugin = {
  name: "borrowed",
  enforce: "pre",
  resolveId(source, importer) {
    const name = /^(?:\.{1,2}\/)+(?:stores\/)?(bindings|covers|player)$/.exec(source)?.[1];
    if (name && mine(importer)) return here(`stubs/${name}.ts`);
  },
  transform(code, id) {
    if (mine(id) && code.includes("localStorage")) return { code: code.replaceAll("localStorage", "sessionStorage"), map: null };
  }
};

export default defineConfig({
  root: here("."),
  // The page is served from a folder: dioinecail.github.io/tunebox/
  base: "./",
  plugins: [borrowed, svelte({ configFile: false })],
  build: { outDir: here("dist"), emptyOutDir: true, target: "es2022", assetsInlineLimit: 0 },
  server: { host: "localhost", port: 4173, strictPort: true, fs: { allow: [here("..")] } }
});
