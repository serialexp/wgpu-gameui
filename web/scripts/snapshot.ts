// The upstream snapshot: `forge/upstream/` and its `SNAPSHOT.toml`, which
// records where the files came from and the sha256 of every one of them.
// See "Snapshot" in docs/design/forge-web.md.
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { parse, stringify } from "smol-toml";

export const SNAPSHOT_FILE = "SNAPSHOT.toml";

export interface Snapshot {
  /** The design system artifact the files were read from. */
  artifact: string;
  /** The artifact version every file was read at, e.g. `1797569150-6948`. */
  version: string;
  /** The day the snapshot was taken, `YYYY-MM-DD`. */
  date: string;
  /** Every file under the snapshot directory (posix path) → its sha256. */
  files: Record<string, string>;
}

/** Every file under `dir`, as sorted posix paths relative to it, without `SNAPSHOT.toml`. */
export function listFiles(dir: string): string[] {
  const out: string[] = [];
  const walk = (rel: string) => {
    for (const entry of readdirSync(join(dir, rel), { withFileTypes: true })) {
      const path = rel ? `${rel}/${entry.name}` : entry.name;
      if (entry.isDirectory()) walk(path);
      else if (path !== SNAPSHOT_FILE) out.push(path);
    }
  };
  walk("");
  return out.sort();
}

export function sha256(bytes: Uint8Array | string): string {
  return createHash("sha256").update(bytes).digest("hex");
}

export function readSnapshot(dir: string): Snapshot {
  const raw = parse(readFileSync(join(dir, SNAPSHOT_FILE), "utf8")) as Record<string, unknown>;
  const field = (name: string) => {
    const value = raw[name];
    if (typeof value !== "string") throw new Error(`${SNAPSHOT_FILE}: \`${name}\` must be a string`);
    return value;
  };
  const files = raw.files;
  if (typeof files !== "object" || files === null) throw new Error(`${SNAPSHOT_FILE}: no [files] table`);
  for (const [path, hash] of Object.entries(files)) {
    if (typeof hash !== "string") throw new Error(`${SNAPSHOT_FILE}: files."${path}" must be a string`);
  }
  return {
    artifact: field("artifact"),
    version: field("version"),
    date: field("date"),
    files: files as Record<string, string>,
  };
}

/** Write `SNAPSHOT.toml` for the files now in `dir`. */
export function writeSnapshot(dir: string, meta: Omit<Snapshot, "files">): Snapshot {
  const files: Record<string, string> = {};
  for (const path of listFiles(dir)) files[path] = sha256(readFileSync(join(dir, path)));
  const snapshot = { ...meta, files };
  const header =
    "# The Forge DS files this directory holds, and where they came from.\n" +
    "# Written by `pnpm snapshot:sync` (web/scripts/snapshot-sync.ts); do not edit by hand.\n" +
    "# The refresh procedure is in forge/README.md.\n\n";
  writeFileSync(join(dir, SNAPSHOT_FILE), header + stringify(snapshot) + "\n");
  return snapshot;
}

export interface SnapshotDrift {
  /** Listed in `SNAPSHOT.toml`, absent on disk. */
  missing: string[];
  /** On disk, not listed. */
  extra: string[];
  /** On disk with a different sha256 than listed. */
  changed: string[];
}

/** Compare the files in `dir` with its `SNAPSHOT.toml`. */
export function checkSnapshot(dir: string): SnapshotDrift {
  const { files } = readSnapshot(dir);
  const onDisk = listFiles(dir);
  const listed = new Set(Object.keys(files));
  const present = new Set(onDisk);
  return {
    missing: [...listed].filter((path) => !present.has(path)).sort(),
    extra: onDisk.filter((path) => !listed.has(path)),
    changed: onDisk.filter((path) => listed.has(path) && sha256(readFileSync(join(dir, path))) !== files[path]),
  };
}
