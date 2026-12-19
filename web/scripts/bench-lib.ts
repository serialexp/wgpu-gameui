// The logic behind `pnpm bench:record` and `pnpm bench:compare`: reading a run's per-bench results,
// the baseline file's shape, and the comparison. See bench/README.md.

/** One bench's numbers, in ms of main-thread time (bench/harness.tsx, `frameCost`). */
export interface BenchEntry {
  median: number;
  p75: number;
  min: number;
  /** Measured samples (warm-up runs excluded). */
  samples: number;
}

export interface BaselineMeta {
  recorded: string;
  commit: string;
  hostname: string;
  cpu: string;
  cpus: number;
  chromium: string;
  node: string;
  /** os.loadavg() when the run started: 1, 5 and 15 minutes. */
  loadavg: [number, number, number];
}

export interface Baseline {
  meta: BaselineMeta;
  benches: Record<string, BenchEntry>;
}

/** The part of vitest's `writeResult` file (tinybench statistics) a baseline keeps. */
export interface WrittenResult {
  latency: { p50: number; p75: number; min: number; samplesCount: number };
}

/** The 60 Hz frame every list operation must fit in (docs/design/forge-web.md, "Performance"). */
export const FRAME_BUDGET_MS = 1000 / 60;

/** A change smaller than this many ms is noise at the timer's 0.1 ms resolution, whatever its percent. */
export const NOISE_MS = 0.5;

/** A change of more than this fraction (and NOISE_MS) is called out. */
export const NOTABLE = 0.2;

const round = (x: number) => Math.round(x * 1000) / 1000;

export function entryOf(r: WrittenResult): BenchEntry {
  return { median: round(r.latency.p50), p75: round(r.latency.p75), min: round(r.latency.min), samples: r.latency.samplesCount };
}

/** Bench results by name from `bench/.latest/<name>.json` files, as [file name, parsed JSON] pairs. */
export function collect(files: Iterable<[string, unknown]>): Record<string, BenchEntry> {
  const out: Record<string, BenchEntry> = {};
  for (const [file, json] of files) {
    if (!file.endsWith(".json")) continue;
    const r = json as Partial<WrittenResult>;
    if (!r.latency || typeof r.latency.p50 !== "number") throw new Error(`${file}: not a vitest bench result`);
    out[file.slice(0, -".json".length)] = entryOf(r as WrittenResult);
  }
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)));
}

/** Warn when the machine is busy enough to skew the numbers: a 1-minute load above half the cores. */
export function loadWarning(loadavg: readonly number[], cpus: number): string | null {
  const [one] = loadavg;
  if (one <= cpus / 2) return null;
  return `load average ${one.toFixed(1)} on ${cpus} cores: other work is competing with the benchmarks, so expect inflated and noisy numbers`;
}

export interface CompareRow {
  name: string;
  base?: BenchEntry;
  now?: BenchEntry;
  /** now.median − base.median, ms. */
  delta?: number;
  /** delta / base.median. */
  ratio?: number;
  /** "slower" / "faster" when the change is notable; "new" / "gone" when one side is missing. */
  flag?: "slower" | "faster" | "new" | "gone";
  /** The current median is over one 60 Hz frame. */
  overBudget: boolean;
}

/**
 * Compare a run against the baseline, bench by bench. Benches the run didn't include (a filtered
 * run) are left out unless `includeGone` is set.
 */
export function compare(base: Record<string, BenchEntry>, now: Record<string, BenchEntry>, includeGone = false): CompareRow[] {
  const names = new Set([...Object.keys(now), ...(includeGone ? Object.keys(base) : [])]);
  const rows: CompareRow[] = [];
  for (const name of [...names].sort()) {
    const b = base[name];
    const n = now[name];
    if (!n) {
      rows.push({ name, base: b, flag: "gone", overBudget: false });
      continue;
    }
    if (!b) {
      rows.push({ name, now: n, flag: "new", overBudget: n.median > FRAME_BUDGET_MS });
      continue;
    }
    const delta = n.median - b.median;
    const ratio = b.median > 0 ? delta / b.median : 0;
    const notable = Math.abs(delta) >= NOISE_MS && Math.abs(ratio) > NOTABLE;
    rows.push({
      name,
      base: b,
      now: n,
      delta,
      ratio,
      flag: notable ? (delta > 0 ? "slower" : "faster") : undefined,
      overBudget: n.median > FRAME_BUDGET_MS,
    });
  }
  return rows;
}

const ms = (x: number | undefined) => (x === undefined ? "—" : x.toFixed(2));

/** The comparison as an aligned table, then a one-line tally. */
export function formatCompare(rows: CompareRow[]): string {
  const head = ["bench", "base median", "now median", "Δ ms", "Δ %", "now p75", ""];
  const body = rows.map((r) => [
    r.name,
    ms(r.base?.median),
    ms(r.now?.median),
    r.delta === undefined ? "" : `${r.delta >= 0 ? "+" : ""}${r.delta.toFixed(2)}`,
    r.ratio === undefined ? "" : `${r.ratio >= 0 ? "+" : ""}${(r.ratio * 100).toFixed(0)}%`,
    ms(r.now?.p75),
    [r.flag, r.overBudget ? "over budget" : undefined].filter(Boolean).join(", "),
  ]);
  const widths = head.map((h, i) => Math.max(h.length, ...body.map((row) => row[i].length)));
  const line = (cells: string[]) =>
    cells
      .map((c, i) => (i === 0 || i === cells.length - 1 ? c.padEnd(widths[i]) : c.padStart(widths[i])))
      .join("  ")
      .trimEnd();
  const count = (f: CompareRow["flag"]) => rows.filter((r) => r.flag === f).length;
  const over = rows.filter((r) => r.overBudget).length;
  const tally = `${rows.length} benches: ${count("slower")} slower, ${count("faster")} faster, ${count("new")} new, ${count("gone")} gone; ${over} over the ${FRAME_BUDGET_MS.toFixed(1)} ms budget`;
  return [line(head), ...body.map(line), "", tally].join("\n");
}
