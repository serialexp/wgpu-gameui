// Summarise a V8 CPU profile (`Profiler.stop` over CDP, or a DevTools .cpuprofile) as the
// functions that took the most time: self time (in the function's own code) and total time
// (anywhere below it on the stack, each sample counted once per function however deep the
// recursion). Used by `BENCH_PROFILE` in bench/ (see bench/README.md).

export interface CallFrame {
  functionName: string;
  url: string;
  lineNumber: number;
  columnNumber: number;
}

export interface ProfileNode {
  id: number;
  callFrame: CallFrame;
  children?: number[];
}

export interface CpuProfile {
  nodes: ProfileNode[];
  startTime: number;
  endTime: number;
  samples?: number[];
  timeDeltas?: number[];
}

export interface FunctionTime {
  /** `name url:line` (url without origin or query, line 1-based). */
  key: string;
  /** Milliseconds in the function's own code. */
  self: number;
  /** Milliseconds with the function anywhere on the stack. */
  total: number;
}

/** A source map's mappings, decoded: per generated line, [column, source, line, column] runs. */
export interface DecodedMap {
  sources: string[];
  lines: Int32Array[];
}

const B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const B64_VALUE = new Map([...B64].map((c, i) => [c, i]));

/** Decode a v3 source map's `mappings` (base64 VLQ). Each line's runs are flat: 4 ints per run. */
export function decodeMap(map: { sources: string[]; mappings: string }): DecodedMap {
  const lines: Int32Array[] = [];
  let src = 0;
  let sLine = 0;
  let sCol = 0;
  for (const line of map.mappings.split(";")) {
    const runs: number[] = [];
    let gCol = 0;
    for (const seg of line.split(",")) {
      if (!seg) continue;
      const f: number[] = [];
      let value = 0;
      let shift = 0;
      for (const ch of seg) {
        const d = B64_VALUE.get(ch);
        if (d === undefined) throw new Error(`bad VLQ digit ${ch}`);
        value += (d & 31) << shift;
        if (d & 32) shift += 5;
        else {
          f.push(value & 1 ? -(value >>> 1) : value >>> 1);
          value = 0;
          shift = 0;
        }
      }
      gCol += f[0];
      if (f.length < 4) continue;
      src += f[1];
      sLine += f[2];
      sCol += f[3];
      runs.push(gCol, src, sLine, sCol);
    }
    lines.push(Int32Array.from(runs));
  }
  return { sources: map.sources, lines };
}

/** The original position of a 0-based generated line and column: the last run at or before it. */
export function originalPosition(m: DecodedMap, line: number, column: number): { source: string; line: number; column: number } | null {
  const runs = m.lines[line];
  if (!runs?.length) return null;
  let hit = -1;
  for (let i = 0; i < runs.length; i += 4) {
    if (runs[i] > column) break;
    hit = i;
  }
  if (hit < 0) hit = 0;
  return { source: m.sources[runs[hit + 1]], line: runs[hit + 2], column: runs[hit + 3] };
}

/** The inline source map at the end of a served module (`//# sourceMappingURL=data:…;base64,…`). */
export function inlineMap(code: string): DecodedMap | null {
  const m = /\/\/# sourceMappingURL=data:application\/json;(?:charset=utf-8;)?base64,([A-Za-z0-9+/=]+)\s*$/.exec(code);
  if (!m) return null;
  return decodeMap(JSON.parse(Buffer.from(m[1], "base64").toString("utf8")));
}

/**
 * Point each call frame at its original source through `maps` (by url): the line numbers V8
 * reports are of the code Vite served, which the Solid transform has rewritten. The url keeps its
 * path; only the line and column change. Frames without a map are left alone.
 */
export function remap(p: CpuProfile, maps: Map<string, DecodedMap>): CpuProfile {
  const nodes = p.nodes.map((n) => {
    const m = maps.get(n.callFrame.url);
    const o = m && originalPosition(m, n.callFrame.lineNumber, n.callFrame.columnNumber);
    return o ? { ...n, callFrame: { ...n.callFrame, lineNumber: o.line, columnNumber: o.column } } : n;
  });
  return { ...p, nodes };
}

/** V8's pseudo-frames that aren't work on the main thread. */
const IDLE = new Set(["(idle)", "(root)"]);

export function frameKey(f: CallFrame): string {
  const name = f.functionName || "(anonymous)";
  if (!f.url) return name;
  const url = f.url.replace(/^[a-z]+:\/\/[^/]+/, "").replace(/\?.*$/, "");
  return `${name} ${url}:${f.lineNumber + 1}`;
}

/** Self and total time per function, busiest first by self time. Idle time is left out. */
export function summarise(p: CpuProfile): FunctionTime[] {
  const parent = new Map<number, number>();
  const byId = new Map<number, ProfileNode>();
  for (const n of p.nodes) {
    byId.set(n.id, n);
    for (const c of n.children ?? []) parent.set(c, n.id);
  }
  const samples = p.samples ?? [];
  const deltas = p.timeDeltas ?? [];
  const self = new Map<string, number>();
  const total = new Map<string, number>();
  const seen = new Set<string>();
  for (let i = 0; i < samples.length; i++) {
    // A sample lasts until the next one (as DevTools counts it); the last until the profile ends.
    const us = i + 1 < deltas.length ? deltas[i + 1] : 0;
    if (us <= 0) continue;
    const leaf = byId.get(samples[i]);
    if (!leaf || IDLE.has(leaf.callFrame.functionName)) continue;
    const k = frameKey(leaf.callFrame);
    self.set(k, (self.get(k) ?? 0) + us);
    seen.clear();
    for (let id: number | undefined = leaf.id; id !== undefined; id = parent.get(id)) {
      const node = byId.get(id);
      if (!node || node.callFrame.functionName === "(root)") continue;
      const nk = frameKey(node.callFrame);
      if (seen.has(nk)) continue;
      seen.add(nk);
      total.set(nk, (total.get(nk) ?? 0) + us);
    }
  }
  const out: FunctionTime[] = [];
  for (const [key, t] of total) out.push({ key, self: (self.get(key) ?? 0) / 1000, total: t / 1000 });
  return out.sort((a, b) => b.self - a.self || b.total - a.total);
}

/** The `n` busiest functions by self time and by total time, as aligned text. */
export function report(fns: FunctionTime[], n = 25): string {
  const row = (f: FunctionTime) => `${f.self.toFixed(1).padStart(9)} ${f.total.toFixed(1).padStart(9)}  ${f.key}`;
  const head = `${"self ms".padStart(9)} ${"total ms".padStart(9)}  function`;
  const byTotal = [...fns].sort((a, b) => b.total - a.total);
  return [
    "by self time:",
    head,
    ...fns.slice(0, n).map(row),
    "",
    "by total time:",
    head,
    ...byTotal.slice(0, n).map(row),
  ].join("\n");
}
