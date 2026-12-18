import { fileURLToPath } from "node:url";
import { defineConfig, searchForWorkspaceRoot } from "vite";
import solid from "vite-plugin-solid";

/** The shared manifest lives outside web/; the dev server may read that one file. */
export const MANIFEST = fileURLToPath(new URL("../../forge/manifest.json", import.meta.url));

export default defineConfig({
  plugins: [solid()],
  // The package ships .tsx source for the Solid transform.
  optimizeDeps: { exclude: ["@aeolun/forge-solid"] },
  server: { fs: { allow: [searchForWorkspaceRoot(process.cwd()), MANIFEST] } },
});
