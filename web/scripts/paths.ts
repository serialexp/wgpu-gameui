// Where the Forge files live, relative to this script's directory.
import { fileURLToPath } from "node:url";

/** `<repo>/forge/`: the snapshot, the manifest and the token map. */
export const FORGE_DIR = fileURLToPath(new URL("../../forge/", import.meta.url));
/** `<repo>/forge/upstream/`: the committed copy of the Forge DS project's files. */
export const UPSTREAM_DIR = fileURLToPath(new URL("../../forge/upstream/", import.meta.url));
/** `<repo>/web/packages/forge-solid/`: the package. */
export const PACKAGE_DIR = fileURLToPath(new URL("../packages/forge-solid/", import.meta.url));
/** `<repo>/web/packages/forge-solid/src/generated/css.ts`: the CSS as strings. */
export const CSS_MODULE_PATH = fileURLToPath(
  new URL("../packages/forge-solid/src/generated/css.ts", import.meta.url),
);
/** `<repo>/web/packages/forge-solid/src/`: the ported components. */
export const PACKAGE_SRC_DIR = fileURLToPath(
  new URL("../packages/forge-solid/src/", import.meta.url),
);
/** `<repo>/crates/core/test_output/widget_gallery/coverage.json`: the Rust
 *  gallery's coverage report, written by its (ignored, GPU) test run. */
export const RUST_COVERAGE_PATH = fileURLToPath(
  new URL("../../crates/core/test_output/widget_gallery/coverage.json", import.meta.url),
);
/** `<repo>/web/gallery/src/stories/`: the web gallery's stories. */
export const STORIES_DIR = fileURLToPath(new URL("../gallery/src/stories/", import.meta.url));
/** `<repo>/web/gallery/public/rust/`: the Rust report and images, for the coverage page. */
export const GALLERY_RUST_DIR = fileURLToPath(new URL("../gallery/public/rust/", import.meta.url));
/** `<repo>/forge/manifest.json`. */
export const MANIFEST_PATH = fileURLToPath(new URL("../../forge/manifest.json", import.meta.url));
/** `<repo>/web/`: the web workspace (where `pnpm bench` runs). */
export const WEB_DIR = fileURLToPath(new URL("../", import.meta.url));
/** `<repo>/web/bench/.latest/`: the last bench run's per-bench results (gitignored). */
export const BENCH_LATEST_DIR = fileURLToPath(new URL("../bench/.latest/", import.meta.url));
/** `<repo>/web/bench/baseline.json`: the recorded baseline `pnpm bench:compare` reads. */
export const BENCH_BASELINE_PATH = fileURLToPath(new URL("../bench/baseline.json", import.meta.url));
/** `<repo>/web/pending.json`: manifest ids not ported yet (the completion gate). */
export const PENDING_PATH = fileURLToPath(new URL("../pending.json", import.meta.url));
/** `<repo>/test_output/web_gallery/`: `pnpm shot`'s images (gitignored). */
export const SHOTS_DIR = fileURLToPath(new URL("../../test_output/web_gallery/", import.meta.url));
