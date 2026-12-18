import { defineConfig, type Plugin } from "vite";
import solid from "vite-plugin-solid";

// agent-ui/web's config (web/vite.config.ts) less its dev-server proxy, plus
// what the package asks of a Vite consumer (`optimizeDeps.exclude`, so the
// Solid transform sees its .tsx) and a report of the bundled modules.

if (process.env.VITEST) process.env.NODE_ENV = "test";

/** Writes dist/modules.json: every module id in the bundle. */
function reportModules(): Plugin {
  return {
    name: "report-modules",
    apply: "build",
    generateBundle(_options, bundle) {
      const ids = Object.values(bundle).flatMap((chunk) => (chunk.type === "chunk" ? chunk.moduleIds : []));
      this.emitFile({ type: "asset", fileName: "modules.json", source: JSON.stringify(ids, null, 2) });
    },
  };
}

export default defineConfig({
  plugins: [solid(), reportModules()],
  optimizeDeps: { exclude: ["@aeolun/forge-solid"] },
});
