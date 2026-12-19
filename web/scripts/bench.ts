// Run the browser benchmarks and record or compare their baseline. See bench/README.md.
//   pnpm bench:record                 run every bench, rewrite bench/baseline.json
//   pnpm bench:compare [filters…]     run the benches (vitest filters), report deltas vs the baseline
//   pnpm bench:compare --no-run       compare the last run's bench/.latest/ instead of running
// Comparing only reports: it never fails on a slower number.

import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import os from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";
import { type Baseline, type BaselineMeta, collect, compare, formatCompare, loadWarning } from "./bench-lib.ts";
import { BENCH_BASELINE_PATH, BENCH_LATEST_DIR, WEB_DIR } from "./paths.ts";

const [mode, ...rest] = process.argv.slice(2);
if (mode !== "record" && mode !== "compare") {
  console.error("usage: node scripts/bench.ts record | compare [--no-run] [vitest filters…]");
  process.exit(2);
}
const noRun = rest.includes("--no-run");
const filters = rest.filter((a) => a !== "--no-run");
if (mode === "record" && (filters.length || noRun)) {
  console.error("bench:record runs every bench, so the baseline comes from one run on one machine state; it takes no filters");
  process.exit(2);
}

const loadavg = os.loadavg() as [number, number, number];
const warning = loadWarning(loadavg, os.cpus().length);
if (warning) console.warn(`warning: ${warning}`);

if (!noRun) {
  // A fresh directory, so a renamed or deleted bench can't linger in the results.
  rmSync(BENCH_LATEST_DIR, { recursive: true, force: true });
  const run = spawnSync("pnpm", ["exec", "vitest", "bench", "--project", "perf*", "--run", ...filters], { cwd: WEB_DIR, stdio: "inherit" });
  if (run.status !== 0) process.exit(run.status ?? 1);
}

const files = existsSync(BENCH_LATEST_DIR) ? readdirSync(BENCH_LATEST_DIR).filter((f) => f.endsWith(".json")) : [];
const now = collect(files.map((f) => [f, JSON.parse(readFileSync(join(BENCH_LATEST_DIR, f), "utf8"))] as [string, unknown]));
if (!Object.keys(now).length) {
  console.error("no bench results in bench/.latest/");
  process.exit(1);
}

if (mode === "record") {
  const baseline: Baseline = { meta: await meta(), benches: now };
  writeFileSync(BENCH_BASELINE_PATH, `${JSON.stringify(baseline, null, 2)}\n`);
  console.log(`recorded ${Object.keys(now).length} benches to bench/baseline.json`);
  if (warning) console.warn(`warning: recorded under load — ${warning}`);
} else {
  if (!existsSync(BENCH_BASELINE_PATH)) {
    console.error("no bench/baseline.json yet: run pnpm bench:record");
    process.exit(1);
  }
  const base = JSON.parse(readFileSync(BENCH_BASELINE_PATH, "utf8")) as Baseline;
  const m = base.meta;
  console.log(`baseline: ${m.recorded} at ${m.commit} on ${m.hostname} (${m.cpu}, Chromium ${m.chromium}, load ${m.loadavg[0].toFixed(1)})`);
  if (m.hostname !== os.hostname()) console.warn(`warning: the baseline was recorded on ${m.hostname}, this is ${os.hostname()}: the numbers aren't comparable`);
  console.log(formatCompare(compare(base.benches, now, filters.length === 0)));
}

async function meta(): Promise<BaselineMeta> {
  const browser = await chromium.launch();
  const version = browser.version();
  await browser.close();
  const git = (...args: string[]) => execFileSync("git", args, { cwd: WEB_DIR, encoding: "utf8" }).trim();
  const dirty = git("status", "--porcelain", "--", ".") !== "";
  return {
    recorded: new Date().toISOString(),
    commit: `${git("rev-parse", "--short", "HEAD")}${dirty ? "+dirty" : ""}`,
    hostname: os.hostname(),
    cpu: os.cpus()[0]?.model.trim() ?? "unknown",
    cpus: os.cpus().length,
    chromium: version,
    node: process.version,
    loadavg,
  };
}
