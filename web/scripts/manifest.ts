// Regenerate forge/manifest.json from the snapshot in forge/upstream/.
//   pnpm manifest
import { writeFileSync } from "node:fs";
import { buildManifest, serializeManifest } from "./manifest-lib.ts";
import { MANIFEST_PATH, UPSTREAM_DIR } from "./paths.ts";

const manifest = buildManifest(UPSTREAM_DIR);
writeFileSync(MANIFEST_PATH, serializeManifest(manifest));
console.log(
  `forge/manifest.json: ${manifest.components.length} components in ${manifest.categories.length} categories ` +
    `(snapshot ${manifest.snapshot}, digest ${manifest.digest.slice(0, 12)})`,
);
