// Replace `forge/upstream/` with a freshly downloaded copy of the Forge DS
// project's files, and rewrite its SNAPSHOT.toml.
//
//   pnpm snapshot:sync --from <dir> --artifact <url> --version <v> [--date YYYY-MM-DD]
//
// `<dir>` holds the files at their paths under the artifact's `project/`
// folder (so `<dir>/tokens.css`, `<dir>/components/keys/Key.jsx`…). The old
// tree is removed completely, so files deleted or renamed upstream go away.
// The procedure that produces `<dir>` is in forge/README.md.
import { cpSync, existsSync, renameSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { UPSTREAM_DIR } from "./paths.ts";
import { listFiles, SNAPSHOT_FILE, writeSnapshot } from "./snapshot.ts";

const { values } = parseArgs({
  options: {
    from: { type: "string" },
    artifact: { type: "string" },
    version: { type: "string" },
    date: { type: "string" },
  },
});
const { from, artifact, version } = values;
if (!from || !artifact || !version) {
  console.error("usage: pnpm snapshot:sync --from <dir> --artifact <url> --version <v> [--date YYYY-MM-DD]");
  process.exit(2);
}
const date = values.date ?? new Date().toISOString().slice(0, 10);
const source = resolve(from);
if (listFiles(source).length === 0) throw new Error(`${source} has no files`);
if (existsSync(join(source, SNAPSHOT_FILE))) throw new Error(`${source} already has a ${SNAPSHOT_FILE}`);

// Build the new tree beside the old one, then swap, so a failed copy leaves
// the committed snapshot as it was.
const target = UPSTREAM_DIR.replace(/\/$/, "");
const staging = join(dirname(target), ".upstream-staging");
rmSync(staging, { recursive: true, force: true });
cpSync(source, staging, { recursive: true });
const snapshot = writeSnapshot(staging, { artifact, version, date });
rmSync(target, { recursive: true, force: true });
renameSync(staging, target);
console.log(`forge/upstream: ${Object.keys(snapshot.files).length} files at ${version}`);
