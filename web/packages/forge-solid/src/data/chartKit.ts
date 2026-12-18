// Port of components/data/chartKit.js (Forge DS snapshot 1797569150-6948).
//
// Shared chart helpers: nice axis max (divides cleanly into thirds), width observer, series fills.
// Added for the ports (docs/design/forge-web.md, "Performance"): `resolveColour` and
// `watchTheme`, which the canvas layers of BarChart and ScatterPlot need to paint in theme colours.

import { type Accessor, createSignal, onCleanup, onMount } from "solid-js";
import type { SxStyle } from "../foundation/sx.ts";

const NICE = [1.2, 1.5, 2.4, 3, 4.5, 6, 7.5, 9, 12];

export function niceMax(v: number): number {
  if (!(v > 0)) return 1;
  const e = 10 ** Math.floor(Math.log10(v));
  const f = v / e;
  return (NICE.find((n) => n >= f - 1e-9) ?? 12) * e;
}

/** The element's width, kept current by a ResizeObserver. Pass the setter as the element's `ref`. */
export function useWidth(): [(el: HTMLElement) => void, Accessor<number>] {
  const [w, setW] = createSignal(0);
  let el: HTMLElement | undefined;
  onMount(() => {
    if (!el) return;
    setW(el.getBoundingClientRect().width);
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(([e]) => setW(e.contentRect.width));
    ro.observe(el);
    onCleanup(() => ro.disconnect());
  });
  return [(e) => (el = e), w];
}

// Running window: dark diagonal hatch over the series fill.
export const HATCH = "repeating-linear-gradient(135deg, rgba(0,0,0,0.45) 0 1.5px, transparent 1.5px 4px)";

export interface SeriesLike {
  colour?: string;
  color?: string;
  estimated?: boolean;
}

/** The series' CSS colour. */
export function seriesColour(s: SeriesLike): string {
  return s.colour || s.color || "";
}

// Estimated series: same hue at 40% over the ground, full-strength 1px outline.
export function seriesFill(s: SeriesLike): SxStyle {
  const c = seriesColour(s);
  return s.estimated
    ? { background: `color-mix(in oklch, ${c} 40%, transparent)`, boxShadow: `inset 0 0 0 1px ${c}` }
    : { background: c };
}

// Polyline stroke: miter joins, SVG falls back to bevel past miter limit 4 (~29° turn).
export const LINE = {
  fill: "none",
  "stroke-linejoin": "miter",
  "stroke-miterlimit": "4",
  "stroke-linecap": "butt",
} as const;

export type Point = [number, number | null];

// Min + max per pixel column (in index order) once a series has more than 2 points per column. null = gap, kept as a break.
export function reduceColumns(
  n: number,
  xv: (i: number) => number,
  vals: readonly (number | null | undefined)[],
  px: (x: number) => number,
  cols: number,
): Point[] {
  if (n <= cols * 2) {
    const o: Point[] = new Array(n);
    for (let i = 0; i < n; i++) o[i] = [xv(i), vals[i] ?? null];
    return o;
  }
  const out: Point[] = [];
  let col: number | null = null;
  let lo = -1;
  let hi = -1;
  let gap = false;
  const flush = () => {
    if (col == null) return;
    if (lo >= 0) {
      const a = Math.min(lo, hi);
      const b = Math.max(lo, hi);
      out.push([xv(a), vals[a] ?? null]);
      if (b !== a) out.push([xv(b), vals[b] ?? null]);
    }
    if (gap) out.push([xv(lo >= 0 ? hi : 0), null]);
  };
  for (let i = 0; i < n; i++) {
    const c = Math.floor(px(xv(i)));
    const v = vals[i];
    if (c !== col) {
      flush();
      col = c;
      lo = hi = -1;
      gap = false;
    }
    if (v == null) {
      gap = true;
      continue;
    }
    if (lo < 0 || v < (vals[lo] as number)) lo = i;
    if (hi < 0 || v > (vals[hi] as number)) hi = i;
  }
  flush();
  return out;
}

// Split [x, v|null] into pixel runs; a null breaks the line.
export function lineRuns(pts: readonly Point[], px: (x: number) => number, py: (v: number) => number): [number, number][][] {
  const runs: [number, number][][] = [];
  let cur: [number, number][] = [];
  for (const [x, v] of pts) {
    if (v == null) {
      if (cur.length) runs.push(cur);
      cur = [];
    } else cur.push([+px(x).toFixed(1), +py(v).toFixed(1)]);
  }
  if (cur.length) runs.push(cur);
  return runs;
}

// Time-axis ticks on whole local hours / days / Mondays / months; picks the finest unit that fits maxN labels.
const HR = 3600e3;
const DY = 864e5;
const TU: [number, number, "h" | "d" | "w" | "m"][] = [
  [HR, 1, "h"],
  [3 * HR, 3, "h"],
  [6 * HR, 6, "h"],
  [12 * HR, 12, "h"],
  [DY, 1, "d"],
  [2 * DY, 2, "d"],
  [7 * DY, 1, "w"],
  [14 * DY, 2, "w"],
  [30.4 * DY, 1, "m"],
  [91 * DY, 3, "m"],
  [365 * DY, 12, "m"],
];

export function timeTicks(x0: number, x1: number, maxN: number): { x: number; label: string }[] {
  const [, k, kind] = TU.find((t) => (x1 - x0) / t[0] <= maxN) || TU[TU.length - 1];
  const d = new Date(x0);
  const out: { x: number; label: string }[] = [];
  const step = () =>
    kind === "h"
      ? d.setHours(d.getHours() + k)
      : kind === "d"
        ? d.setDate(d.getDate() + k)
        : kind === "w"
          ? d.setDate(d.getDate() + 7 * k)
          : d.setMonth(d.getMonth() + k);
  if (kind === "h") {
    d.setMinutes(0, 0, 0);
    while (d.getHours() % k) d.setHours(d.getHours() + 1);
  } else {
    d.setHours(0, 0, 0, 0);
    if (kind === "w") d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
    if (kind === "m") {
      d.setDate(1);
      while (d.getMonth() % k) d.setMonth(d.getMonth() + 1);
    }
  }
  while (d.getTime() < x0) step();
  const md: Intl.DateTimeFormatOptions = { month: "short", day: "numeric" };
  while (d.getTime() <= x1) {
    const label =
      kind === "h"
        ? d.getHours()
          ? `${String(d.getHours()).padStart(2, "0")}:00`
          : d.toLocaleDateString("en", md)
        : kind === "m"
          ? d.getMonth()
            ? d.toLocaleDateString("en", { month: "short" })
            : String(d.getFullYear())
          : d.toLocaleDateString("en", md);
    out.push({ x: d.getTime(), label });
    step();
  }
  return out;
}

export function timeLong(v: number, span: number): string {
  return new Date(v).toLocaleString(
    "en",
    span < 14 * DY
      ? { weekday: "short", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", hour12: false }
      : { weekday: "short", month: "short", day: "numeric", year: "numeric" },
  );
}

export const DASH = (c: string): string => `repeating-linear-gradient(90deg, ${c} 0 3px, transparent 3px 5px)`;

export const chartMono: SxStyle = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-meta)",
  fontVariantNumeric: "tabular-nums",
};

export const chartTip: SxStyle = {
  position: "absolute",
  zIndex: "var(--z-tooltip)",
  pointerEvents: "none",
  padding: "6px 8px",
  borderRadius: "var(--radius)",
  background: "var(--surface-tooltip)",
  backdropFilter: "var(--blur-tooltip)",
  border: "1px solid rgba(0,0,0,0.7)",
  boxShadow: "var(--shadow-tooltip)",
  fontSize: "11px",
  color: "var(--ink-emph)",
  whiteSpace: "nowrap",
  boxSizing: "border-box",
};

/** A CSS colour (tokens, color-mix, oklch) as the computed value a canvas accepts, resolved where `host` sits. */
export function resolveColour(host: Element, css: string): string {
  const probe = document.createElement("span");
  probe.style.display = "none";
  probe.style.color = css;
  host.appendChild(probe);
  const c = getComputedStyle(probe).color;
  probe.remove();
  return c;
}

/**
 * Calls `cb` when the theme or density in force at `el` may have changed: an attribute write
 * on the document root or the nearest theme root. Canvas layers repaint on it; nothing rerenders.
 */
export function watchTheme(el: Element, cb: () => void): () => void {
  const mo = new MutationObserver(cb);
  const opts = { attributes: true, attributeFilter: ["data-theme", "data-theme-base", "data-density", "style", "class"] };
  mo.observe(document.documentElement, opts);
  const root = el.closest("[data-theme]");
  if (root && root !== document.documentElement) mo.observe(root, opts);
  return () => mo.disconnect();
}
