// Where the Forge files live, relative to this script's directory.
import { fileURLToPath } from "node:url";

/** `<repo>/forge/`: the snapshot, the manifest and the token map. */
export const FORGE_DIR = fileURLToPath(new URL("../../forge/", import.meta.url));
/** `<repo>/forge/upstream/`: the committed copy of the Forge DS project's files. */
export const UPSTREAM_DIR = fileURLToPath(new URL("../../forge/upstream/", import.meta.url));
/** `<repo>/forge/manifest.json`. */
export const MANIFEST_PATH = fileURLToPath(new URL("../../forge/manifest.json", import.meta.url));
