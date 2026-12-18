import { copyFile, cp, mkdir, writeFile } from "node:fs/promises";
import { dedupeSolid } from "@aeolun/forge-solid/esbuild";
import { build } from "esbuild";
import { solidPlugin } from "esbuild-plugin-solid";

// Modeller Studio's config (voxel bin-tools/voxbuild/www/esbuild.config.mjs,
// its non-watch half), plus what the package asks of an esbuild consumer:
// `dedupeSolid()` (one solid-js in the bundle) and its assets/ copied beside
// the bundle. The metafile is for the test's one-solid-js check.

const opts = {
  entryPoints: ["src/index.tsx"],
  bundle: true,
  outfile: "dist/app.js",
  format: "esm",
  target: "es2022",
  minify: true,
  plugins: [dedupeSolid(), solidPlugin()],
  loader: { ".css": "text" },
  metafile: true,
};

await mkdir("dist", { recursive: true });
await copyFile("index.html", "dist/index.html");
// The CSS strings point their fonts at the base the app passes: serve the
// package's assets/ there.
await cp("node_modules/@aeolun/forge-solid/assets", "dist/forge-assets", { recursive: true, dereference: true });
const result = await build(opts);
await writeFile("dist/meta.json", JSON.stringify(result.metafile, null, 2));
console.log("Built dist/app.js");
