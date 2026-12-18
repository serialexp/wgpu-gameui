// The coverage index: every Forge component, covered or not in the Rust
// gallery and the web gallery.
//   pnpm coverage
// Prints the table, and hands the gallery's coverage page the Rust report and
// its images (gallery/public/rust/, git-ignored).
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { coverage, formatTable, type RustReport } from "./coverage-model.ts";
import type { Manifest } from "./manifest-lib.ts";
import { GALLERY_RUST_DIR, MANIFEST_PATH, RUST_COVERAGE_PATH } from "./paths.ts";
import { readStories } from "./stories-lib.ts";

const manifest: Manifest = JSON.parse(readFileSync(MANIFEST_PATH, "utf8"));
const found = existsSync(RUST_COVERAGE_PATH);
const report: RustReport | undefined = found ? JSON.parse(readFileSync(RUST_COVERAGE_PATH, "utf8")) : undefined;
const modified = found ? statSync(RUST_COVERAGE_PATH).mtime.toISOString() : undefined;
const result = coverage(manifest, report, modified, readStories(), `no ${RUST_COVERAGE_PATH}`);
process.stdout.write(formatTable(result));

rmSync(GALLERY_RUST_DIR, { recursive: true, force: true });
if (report) {
  mkdirSync(GALLERY_RUST_DIR, { recursive: true });
  writeFileSync(join(GALLERY_RUST_DIR, "report.json"), JSON.stringify({ report, modified }));
  const images = new Set(Object.values(report.ids).flatMap((entry) => entry.images));
  for (const image of images) {
    const from = join(dirname(RUST_COVERAGE_PATH), image);
    if (!existsSync(from)) continue;
    const to = join(GALLERY_RUST_DIR, image);
    mkdirSync(dirname(to), { recursive: true });
    copyFileSync(from, to);
  }
  console.error(`copied the Rust report and ${images.size} images to ${GALLERY_RUST_DIR}`);
}
