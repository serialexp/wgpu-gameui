// Port of components/profiler/ZoneTimeline.jsx (Forge DS snapshot 1797569150-6948).
//
// Tracy-style zone timeline, drawn on one canvas. Ruler (absolute first tick, then +offsets) over a frame row
// (alternating bands, budget-toned 2px foot, "#id · ms" when it fits). One lane per thread: header row + one row per depth.
// Zones: hashed dark fill, 1px top light, label "name  1.24 ms" clipped to the box. Runs of sub-2px zones merge into one grey block.
// Wheel zooms at the cursor, trackpad x / shift-wheel pans, drag pans, shift-drag measures, click selects, double-click fits a zone,
// click a frame in the ruler to fit it, click a lane header to collapse it to depth 0.
//
// Deviations (scale: a capture holds millions of zones):
// - Two canvases: the hover outline, the selection and the measure are drawn on an overlay, so
//   moving the pointer repaints nothing but that layer. Upstream repaints every zone on each hover change.
// - A merged run of sub-pixel zones skips ahead by binary search (`depthRuns`) instead of visiting
//   every zone in it, so a zoomed-out depth costs O(pixels · log n), not O(zones in view). The
//   pixels are the same (see `depthRuns`).
// - A zone's self time (tooltip) comes from prefix sums over the next depth, O(log n), not a
//   walk over its children.
// - Tokens are re-read when the theme changes (watchTheme), so switching Forge ↔ Overlay repaints.

import { batch, createEffect, createMemo, createSignal, For, type JSX, mergeProps, onCleanup, onMount, Show } from "solid-js";
import { chartMono, chartTip, useWidth, watchTheme } from "../data/chartKit.ts";
import { sx } from "../foundation/sx.ts";
import { fmtMs, frameTone, niceStep, type ProfTokens, readTokens, zoneSlot } from "./profKit.ts";

export interface ProfZone {
  name: string;
  /** ms, same clock as frames. */
  start: number;
  end: number;
  /** Nesting depth, 0 = outermost. Zones at one depth must not overlap. */
  depth: number;
  /** Source location, shown in the tooltip, e.g. "engine/loop.rs:88". */
  src?: string;
  /** Idle / vsync / lock wait: drawn in the near-ground wait fill with dim label. */
  wait?: boolean;
  /** Override the hashed palette slot. */
  colour?: string;
}

export interface ProfThread {
  id?: string;
  name: string;
  note?: string;
  zones: ProfZone[];
}

export interface ProfView {
  start: number;
  end: number;
}

/** Tracy-style zone timeline on one canvas: time ruler + frame row, one lane per thread (header + one row per depth). Zones use a name-hashed dark palette (--prof-zone-0…7) and merge into grey blocks below 2px. Wheel zooms at the cursor, drag pans, shift-drag measures, click selects, double-click fits a zone, click a ruler frame to fit it, click a lane header to collapse. */
export interface ZoneTimelineProps {
  threads: ProfThread[];
  /** Frame marks, oldest first. */
  frames?: { start: number; end: number }[];
  /** Controlled view in ms. Share with FrameGraph via fractional frame indices. */
  view?: ProfView;
  defaultView?: ProfView;
  onViewChange?: (view: ProfView) => void;
  /** Controlled selected zone (object identity). */
  selected?: ProfZone | null;
  onSelect?: (zone: ProfZone | null, thread: { name: string } | null) => void;
  /** Row height per depth in px. Default 18. */
  laneHeight?: number;
  budget?: number;
  firstId?: number;
  /** Smallest view span in ms. Default 1e-4 (100 ns). */
  minSpan?: number;
}

const TICK = 16;
const FROW = 16;
const RULER = TICK + FROW;
const HEAD = 18;
const LGAP = 2;

/** First zone whose end is at or after `t` (zones of one depth, sorted, non-overlapping). */
function firstAt(arr: readonly ProfZone[], t: number, lo = 0): number {
  let hi = arr.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (arr[m].end < t) lo = m + 1;
    else hi = m;
  }
  return lo;
}
/** First zone whose start is at or after `t`. */
function firstStart(arr: readonly ProfZone[], t: number, lo = 0): number {
  let hi = arr.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (arr[m].start < t) lo = m + 1;
    else hi = m;
  }
  return lo;
}

/** First zone whose start is after `t`. */
function firstAfter(arr: readonly ProfZone[], t: number): number {
  let lo = 0;
  let hi = arr.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (arr[m].start <= t) lo = m + 1;
    else hi = m;
  }
  return lo;
}

/** What one depth row draws: zones ≥ 2px wide, and merged runs of narrower ones (x in px). */
export interface DepthVisitor {
  zone(z: ProfZone, x0: number, x1: number): void;
  run(a: number, b: number): void;
}

/**
 * Walk one depth's zones in the view [start, end] at `k` px per ms, as upstream's loop does: zones
 * under 2px merge into a run while each starts less than 2px after the run's end. Returns the
 * number of zones visited.
 *
 * The skip: once a narrow zone has joined (or opened) a run ending at px `b`, every zone after it
 * but the last that starts before `b + 0.999` lies inside the run (zones at a depth don't overlap,
 * and `b` is at most 1px past the narrow zone's end, so that span is under 2px wide): upstream
 * would merge each of them and only the last can extend the run past `b`. They are stepped over
 * with one binary search, so the pixels are upstream's.
 */
export function depthRuns(arr: readonly ProfZone[], start: number, end: number, k: number, visit: DepthVisitor): number {
  const X = (t: number) => (t - start) * k;
  let runA = 0;
  let runB = 0;
  let inRun = false;
  let visited = 0;
  const lim = firstAfter(arr, end);
  for (let j = firstAt(arr, start); j < lim; j++) {
    visited++;
    const z = arr[j];
    const x0 = X(z.start);
    const x1 = X(z.end);
    if (x1 - x0 < 2) {
      if (inRun && x0 - runB < 2) runB = Math.max(runB, x1, runA + 1);
      else {
        if (inRun) visit.run(runA, runB);
        inRun = true;
        runA = x0;
        runB = Math.max(x1, x0 + 1);
      }
      const jEnd = Math.min(lim, firstStart(arr, start + (runB + 0.999) / k, j + 1));
      if (jEnd - 2 > j) {
        runB = Math.max(runB, X(arr[jEnd - 2].end));
        j = jEnd - 2;
      }
      continue;
    }
    if (inRun) {
      visit.run(runA, runB);
      inRun = false;
    }
    visit.zone(z, x0, x1);
  }
  if (inRun) visit.run(runA, runB);
  return visited;
}

interface Lane {
  t: ProfThread;
  i: number;
  y: number;
  rows: number;
  h: number;
}
interface Hover {
  zone?: ProfZone;
  lane?: Lane;
  frame?: number;
  x: number;
  y: number;
}

export function ZoneTimeline(rawProps: ZoneTimelineProps): JSX.Element {
  const props = mergeProps(
    { threads: [] as ProfThread[], frames: [] as { start: number; end: number }[], laneHeight: 18, budget: 1000 / 60, firstId: 0, minSpan: 1e-4 },
    rawProps,
  );
  const [ref, w] = useWidth();
  let host!: HTMLDivElement;
  const [base, setBase] = createSignal<HTMLCanvasElement>();
  const [over, setOver] = createSignal<HTMLCanvasElement>();
  const [tok, setTok] = createSignal<ProfTokens | null>(null);
  const ext = createMemo((): [number, number] => {
    let a = Infinity;
    let b = -Infinity;
    for (const f of props.frames) {
      if (f.start < a) a = f.start;
      if (f.end > b) b = f.end;
    }
    for (const t of props.threads)
      for (const z of t.zones) {
        if (z.start < a) a = z.start;
        if (z.end > b) b = z.end;
      }
    return Number.isFinite(a) ? [a, b] : [0, 1];
  });
  const [ownView, setOwnView] = createSignal<ProfView>(props.defaultView || { start: ext()[0], end: ext()[1] });
  const v = () => props.view || ownView();
  const [ownSel, setOwnSel] = createSignal<ProfZone | null>(null);
  const sel = () => (props.selected !== undefined ? props.selected : ownSel());
  const [hov, setHov] = createSignal<Hover | null>(null);
  const [measure, setMeasure] = createSignal<{ a: number; b: number } | null>(null);
  const [collapsed, setCollapsed] = createSignal<Record<string, boolean>>({});
  // Per thread, per depth: zones sorted by start, and prefix sums of their durations (self time).
  const idx = createMemo(() =>
    props.threads.map((t) => {
      const by: ProfZone[][] = [];
      for (const z of t.zones) {
        let l = by[z.depth];
        if (!l) by[z.depth] = l = [];
        l.push(z);
      }
      for (let d = 0; d < by.length; d++) by[d] = (by[d] || []).sort((a, b) => a.start - b.start);
      return by;
    }),
  );
  const prefix = createMemo(() =>
    idx().map((by) =>
      by.map((arr) => {
        const p = new Float64Array(arr.length + 1);
        for (let i = 0; i < arr.length; i++) p[i + 1] = p[i] + (arr[i].end - arr[i].start);
        return p;
      }),
    ),
  );
  const owner = createMemo(() => {
    const m = new Map<ProfZone, number>();
    props.threads.forEach((t, i) => {
      for (const z of t.zones) m.set(z, i);
    });
    return m;
  });
  const laneKey = (t: ProfThread) => t.id ?? t.name;
  const lanes = createMemo(() => {
    let y = RULER;
    const out: Lane[] = [];
    const c = collapsed();
    const ix = idx();
    props.threads.forEach((t, i) => {
      const rows = c[laneKey(t)] ? Math.min(1, ix[i].length) : ix[i].length;
      const h = HEAD + rows * props.laneHeight + LGAP;
      out.push({ t, i, y, rows, h });
      y += h;
    });
    return { out, H: y };
  });
  const setView = (nv: ProfView) => {
    const e = ext();
    const full = e[1] - e[0];
    const span = Math.max(props.minSpan, Math.min(full, nv.end - nv.start));
    const s = Math.max(e[0], Math.min(e[1] - span, nv.start));
    const r = { start: s, end: s + span };
    if (!props.view) setOwnView(r);
    props.onViewChange?.(r);
  };
  const select = (z: ProfZone | null, t: ProfThread | null) => {
    if (props.selected === undefined) setOwnSel(z);
    props.onSelect?.(z, t);
  };
  const hit = (mx: number, my: number): { header: Lane } | { zone: ProfZone; lane: Lane } | null => {
    const vv = v();
    const k = w() / (vv.end - vv.start);
    const t = vv.start + mx / k;
    const tol = 2 / k;
    const L = lanes().out.find((l) => my >= l.y && my < l.y + l.h);
    if (!L) return null;
    if (my < L.y + HEAD) return { header: L };
    const d = Math.floor((my - L.y - HEAD) / props.laneHeight);
    if (d >= L.rows) return null;
    const arr = idx()[L.i][d] || [];
    let best: ProfZone | null = null;
    let bd = Infinity;
    for (let j = firstAt(arr, t - tol); j < arr.length && arr[j].start <= t + tol; j++) {
      const z = arr[j];
      const dd = t < z.start ? z.start - t : t > z.end ? t - z.end : 0;
      if (dd < bd) {
        bd = dd;
        best = z;
      }
    }
    return best ? { zone: best, lane: L } : null;
  };
  const selfTime = (z: ProfZone, L: Lane) => {
    const ch = idx()[L.i][z.depth + 1] || [];
    const p = prefix()[L.i][z.depth + 1];
    let s = z.end - z.start;
    const a = firstAt(ch, z.start);
    const b = firstStart(ch, z.end, a);
    if (p && b > a) {
      let inside = p[b] - p[a];
      if (ch[a].start < z.start) inside -= z.start - ch[a].start;
      if (ch[b - 1].end > z.end) inside -= ch[b - 1].end - z.end;
      s -= inside;
    }
    return Math.max(0, s);
  };
  const frameOf = (t: number) => {
    const fr = props.frames;
    let lo = 0;
    let hi = fr.length - 1;
    while (lo < hi) {
      const m = (lo + hi + 1) >> 1;
      if (fr[m].start <= t) lo = m;
      else hi = m - 1;
    }
    return fr[lo] && t <= fr[lo].end ? lo : -1;
  };

  createEffect(() => {
    if (w() > 0 && !tok()) setTok(readTokens(host));
  });
  onMount(() => {
    onCleanup(watchTheme(host, () => setTok(readTokens(host))));
    const wh = (e: WheelEvent) => {
      e.preventDefault();
      const vv = v();
      const ww = w();
      const r = host.getBoundingClientRect();
      const mx = e.clientX - r.left;
      const span = vv.end - vv.start;
      const unit = e.deltaMode === 1 ? 16 : 1;
      const dx = (e.shiftKey ? e.deltaY : e.deltaX) * unit;
      const dy = e.shiftKey ? 0 : e.deltaY * unit;
      if (Math.abs(dx) > Math.abs(dy)) {
        const d = (dx / ww) * span;
        setView({ start: vv.start + d, end: vv.end + d });
        return;
      }
      const ns = span * Math.exp(dy * 0.0016);
      const t = vv.start + (mx / ww) * span;
      setView({ start: t - (mx / ww) * ns, end: t - (mx / ww) * ns + ns });
    };
    host.addEventListener("wheel", wh, { passive: false });
    onCleanup(() => host.removeEventListener("wheel", wh));
  });

  const size = (c: HTMLCanvasElement, ww: number, H: number, dpr: number) => {
    const cw = Math.round(ww * dpr);
    const ch = Math.round(H * dpr);
    if (c.width !== cw) c.width = cw;
    if (c.height !== ch) c.height = ch;
    c.style.width = `${ww}px`;
    c.style.height = `${H}px`;
    const ctx = c.getContext("2d");
    ctx?.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx?.clearRect(0, 0, ww, H);
    return ctx;
  };

  // The base layer: lanes, ruler, frames, headers and zones.
  createEffect(() => {
    const c = base();
    const ww = w();
    const T = tok();
    if (!c || !ww || !T) return;
    const { out, H } = lanes();
    const ix = idx();
    const vv = v();
    const e0 = ext()[0];
    const fr = props.frames;
    const budget = props.budget;
    const firstId = props.firstId;
    const lh = props.laneHeight;
    const col = collapsed();
    const dpr = window.devicePixelRatio || 1;
    const ctx = size(c, ww, H, dpr);
    if (!ctx) return;
    const span = vv.end - vv.start;
    const k = ww / span;
    const X = (t: number) => (t - vv.start) * k;
    const sans = `11px ${T.fontSans}`;
    const mono = `10px ${T.fontMono}`;
    const monoS = `9px ${T.fontMono}`;
    ctx.textBaseline = "middle";
    out.forEach((L, i) => {
      ctx.fillStyle = i % 2 ? T.profLaneAlt : T.profLane;
      ctx.fillRect(0, L.y, ww, L.h);
      ctx.fillStyle = T.profLaneHeader;
      ctx.fillRect(0, L.y, ww, HEAD);
      ctx.fillStyle = "rgba(0,0,0,0.6)";
      ctx.fillRect(0, L.y + L.h - 1, ww, 1);
    });
    const step = niceStep(90 / k);
    const t0 = Math.ceil(vv.start / step) * step;
    ctx.fillStyle = T.profRuler;
    ctx.fillRect(0, 0, ww, RULER);
    ctx.fillStyle = "rgba(0,0,0,0.7)";
    ctx.fillRect(0, RULER - 1, ww, 1);
    for (let t = Math.ceil(vv.start / (step / 5)) * (step / 5); t <= vv.end; t += step / 5) {
      const x = Math.round(X(t)) + 0.5;
      ctx.fillStyle = "rgba(255,255,255,0.14)";
      ctx.fillRect(x, TICK - 4, 1, 4);
    }
    ctx.font = mono;
    for (let t = t0, j = 0; t <= vv.end; t += step, j++) {
      const x = Math.round(X(t)) + 0.5;
      ctx.fillStyle = T.profGrid;
      ctx.fillRect(x, RULER, 1, H - RULER);
      ctx.fillStyle = "rgba(255,255,255,0.3)";
      ctx.fillRect(x, TICK - 8, 1, 8);
      const rel = t - e0;
      const dec = Math.max(0, Math.min(9, Math.ceil(-Math.log10(step / 1000))));
      ctx.fillStyle = j ? T.inkDim : T.ink2;
      ctx.fillText(j ? `+${fmtMs(t - t0)}` : `${(rel / 1000).toFixed(dec)} s`, x + 4, TICK / 2);
    }
    const fi = Math.max(0, frameOf(vv.start));
    ctx.font = monoS;
    for (let i = fi; i < fr.length && fr[i].start <= vv.end; i++) {
      const f = fr[i];
      const x0 = X(f.start);
      const x1 = X(f.end);
      const d = f.end - f.start;
      ctx.fillStyle = (firstId + i) % 2 ? "rgba(255,255,255,0.03)" : "rgba(255,255,255,0.055)";
      ctx.fillRect(x0, TICK, x1 - x0, FROW - 1);
      ctx.fillStyle = d <= budget ? T.profFrameOk : d <= budget * 2 ? T.profFrameWarn : T.profFrameBad;
      ctx.fillRect(x0, RULER - 3, x1 - x0, 2);
      ctx.fillStyle = T.profFrameLine;
      ctx.fillRect(Math.round(x0), TICK, 1, H - TICK);
      const full = `#${firstId + i} · ${fmtMs(d)}`;
      const short = `#${firstId + i}`;
      const wd = x1 - x0;
      const lab = ctx.measureText(full).width + 10 < wd ? full : ctx.measureText(short).width + 10 < wd ? short : null;
      if (lab) {
        const lw = ctx.measureText(lab).width;
        const cx = Math.max(Math.max(0, x0) + lw / 2 + 5, Math.min(Math.min(ww, x1) - lw / 2 - 5, (x0 + x1) / 2));
        ctx.fillStyle = T.ink2;
        ctx.textAlign = "center";
        ctx.fillText(lab, cx, TICK + (FROW - 3) / 2);
        ctx.textAlign = "left";
      }
    }
    for (const L of out) {
      const c0 = col[laneKey(L.t)];
      const y = L.y + HEAD / 2;
      ctx.fillStyle = T.inkDim;
      ctx.beginPath();
      if (c0) {
        ctx.moveTo(8, y - 4);
        ctx.lineTo(12, y);
        ctx.lineTo(8, y + 4);
      } else {
        ctx.moveTo(6, y - 2);
        ctx.lineTo(14, y - 2);
        ctx.lineTo(10, y + 2);
      }
      ctx.fill();
      ctx.font = sans;
      ctx.fillStyle = T.inkRow;
      ctx.fillText(L.t.name, 20, y);
      const nw = ctx.measureText(L.t.name).width;
      ctx.font = mono;
      ctx.fillStyle = T.inkDim;
      ctx.fillText(`${L.t.zones.length.toLocaleString("en")} zones${L.t.note ? ` · ${L.t.note}` : ""}`, 30 + nw, y);
    }
    for (const L of out) {
      for (let d = 0; d < L.rows; d++) {
        const arr = ix[L.i][d] || [];
        const y = L.y + HEAD + d * lh;
        const h = lh - 1;
        depthRuns(arr, vv.start, vv.end, k, {
          run(a, b) {
            ctx.fillStyle = T.profZoneMerged;
            ctx.fillRect(a, y, Math.max(1, b - a), h);
            ctx.fillStyle = "rgba(255,255,255,0.07)";
            ctx.fillRect(a, y, Math.max(1, b - a), 1);
          },
          zone(z, x0, x1) {
            const zw = x1 - x0;
            const cx0 = Math.max(-2, x0);
            const cx1 = Math.min(ww + 2, x1);
            ctx.fillStyle = z.wait ? T.profZoneWait : z.colour || T.zones[zoneSlot(z.name)];
            ctx.fillRect(cx0, y, cx1 - cx0, h);
            ctx.fillStyle = "rgba(255,255,255,0.12)";
            ctx.fillRect(cx0, y, cx1 - cx0, 1);
            ctx.fillStyle = "rgba(0,0,0,0.45)";
            ctx.fillRect(Math.round(x1) - 1, y, 1, h);
            if (zw <= 18) return;
            const lx = Math.max(x0, 0) + 4;
            const room = Math.min(x1, ww) - lx - 4;
            if (room < 10) return;
            ctx.save();
            ctx.beginPath();
            ctx.rect(lx, y, room, h);
            ctx.clip();
            ctx.font = sans;
            const nwid = ctx.measureText(z.name).width;
            const ds = fmtMs(z.end - z.start);
            ctx.font = mono;
            const dwid = ctx.measureText(ds).width;
            ctx.font = sans;
            ctx.fillStyle = z.wait ? T.profZoneInkDim : T.profZoneInk;
            if (nwid <= room) {
              ctx.fillText(z.name, lx, y + h / 2 + 0.5);
              if (nwid + dwid + 8 <= room) {
                ctx.font = mono;
                ctx.fillStyle = T.profZoneInkDim;
                ctx.fillText(ds, lx + nwid + 6, y + h / 2 + 0.5);
              }
            } else {
              let s = z.name;
              while (s.length > 1 && ctx.measureText(`${s}…`).width > room) s = s.slice(0, -1);
              if (s.length > 1) ctx.fillText(`${s}…`, lx, y + h / 2 + 0.5);
            }
            ctx.restore();
          },
        });
      }
    }
  });

  // The overlay: hover outline, selection (outline + ruler foot) and the measure.
  createEffect(() => {
    const c = over();
    const ww = w();
    const T = tok();
    if (!c || !ww || !T) return;
    const { out, H } = lanes();
    const vv = v();
    const h = hov();
    const s = sel();
    const m = measure();
    const lh = props.laneHeight;
    const own = owner();
    const dpr = window.devicePixelRatio || 1;
    const ctx = size(c, ww, H, dpr);
    if (!ctx) return;
    const k = ww / (vv.end - vv.start);
    const X = (t: number) => (t - vv.start) * k;
    ctx.textBaseline = "middle";
    const outline = (z: ProfZone, colour: string, lw: number, glow?: boolean) => {
      const li = own.get(z);
      const L = li == null ? undefined : out[li];
      if (!L || z.depth >= L.rows) return;
      const y = L.y + HEAD + z.depth * lh;
      const x0 = Math.max(-2, X(z.start));
      const x1 = Math.min(ww + 2, Math.max(X(z.end), X(z.start) + 2));
      ctx.save();
      if (glow) {
        ctx.shadowColor = T.accentGlow;
        ctx.shadowBlur = 6;
      }
      ctx.strokeStyle = colour;
      ctx.lineWidth = lw;
      ctx.strokeRect(x0 + lw / 2, y + lw / 2, x1 - x0 - lw, lh - 1 - lw);
      ctx.restore();
    };
    if (h?.zone && h.zone !== s) outline(h.zone, "rgba(255,255,255,0.7)", 1);
    if (s) {
      outline(s, T.accent, 1.5, true);
      const a = X(s.start);
      const b = Math.max(X(s.end), a + 1);
      ctx.fillStyle = T.accent;
      ctx.fillRect(a, RULER - 3, b - a, 2);
    }
    if (m) {
      const a = X(Math.min(m.a, m.b));
      const b = X(Math.max(m.a, m.b));
      ctx.fillStyle = T.accentWash;
      ctx.fillRect(a, RULER, b - a, H - RULER);
      ctx.fillStyle = T.accent;
      ctx.fillRect(Math.round(a), RULER, 1, H - RULER);
      ctx.fillRect(Math.round(b), RULER, 1, H - RULER);
      const lab = fmtMs(Math.abs(m.b - m.a));
      ctx.font = `10px ${T.fontMono}`;
      const lw = ctx.measureText(lab).width + 10;
      const cx = Math.max(0, Math.min(ww - lw, (a + b) / 2 - lw / 2));
      ctx.fillStyle = T.accent;
      ctx.fillRect(cx, RULER + 3, lw, 14);
      ctx.fillStyle = "#041418";
      ctx.fillText(lab, cx + 5, RULER + 10);
    }
  });

  const down = (e: MouseEvent) => {
    if (e.button !== 0) return;
    const r = host.getBoundingClientRect();
    const x0 = e.clientX - r.left;
    const y0 = e.clientY - r.top;
    const v0 = v();
    const k = w() / (v0.end - v0.start);
    const shift = e.shiftKey;
    const ta = v0.start + x0 / k;
    let moved = false;
    const mv = (ev: MouseEvent) => {
      const dx = ev.clientX - r.left - x0;
      if (Math.abs(dx) > 3) moved = true;
      if (!moved) return;
      if (shift) setMeasure({ a: ta, b: v0.start + (ev.clientX - r.left) / k });
      else setView({ start: v0.start - dx / k, end: v0.end - dx / k });
    };
    const up = () => {
      window.removeEventListener("mousemove", mv);
      window.removeEventListener("mouseup", up);
      if (moved) return;
      if (y0 < RULER) {
        const fi = frameOf(ta);
        if (y0 >= TICK && fi >= 0) setView({ start: props.frames[fi].start, end: props.frames[fi].end });
        return;
      }
      const h = hit(x0, y0);
      batch(() => {
        setMeasure(null);
        if (h && "header" in h) {
          const id = laneKey(h.header.t);
          setCollapsed((c) => ({ ...c, [id]: !c[id] }));
          return;
        }
        select(h ? h.zone : null, h ? h.lane.t : null);
      });
    };
    window.addEventListener("mousemove", mv);
    window.addEventListener("mouseup", up);
  };
  const move = (e: MouseEvent) => {
    const r = host.getBoundingClientRect();
    const x = e.clientX - r.left;
    const y = e.clientY - r.top;
    const h = y >= RULER ? hit(x, y) : null;
    const vv = v();
    setHov(
      h && "zone" in h
        ? { zone: h.zone, lane: h.lane, x, y }
        : y < RULER && y >= TICK
          ? { frame: frameOf(vv.start + x / (w() / (vv.end - vv.start))), x, y }
          : null,
    );
  };
  const dbl = (e: MouseEvent) => {
    const r = host.getBoundingClientRect();
    const h = hit(e.clientX - r.left, e.clientY - r.top);
    if (h && "zone" in h) {
      const z = h.zone;
      const p = Math.max((z.end - z.start) * 0.08, props.minSpan);
      setView({ start: z.start - p, end: z.end + p });
    }
  };
  const tip = createMemo(() => {
    const h = hov();
    if (h?.zone && h.lane) {
      const z = h.zone;
      const d = z.end - z.start;
      const fi = frameOf(z.start);
      const fd = fi >= 0 ? props.frames[fi].end - props.frames[fi].start : 0;
      const rows: [string, string][] = [
        ["Time", fmtMs(d)],
        ["Self", fmtMs(selfTime(z, h.lane))],
      ];
      if (fd) rows.push(["Of frame", `${((d / fd) * 100).toFixed(1)}%`]);
      rows.push(["Thread", h.lane.t.name]);
      return { x: h.x, y: h.y, head: z.name, tone: undefined as string | undefined, rows, src: z.src };
    }
    if (h && h.frame != null && h.frame >= 0) {
      const f = props.frames[h.frame];
      const d = f.end - f.start;
      return {
        x: h.x,
        y: h.y,
        head: `Frame ${props.firstId + h.frame}`,
        tone: frameTone(d, props.budget) as string | undefined,
        rows: [
          ["Time", fmtMs(d)],
          ["Rate", `${(1000 / d).toFixed(1)} fps`],
        ] as [string, string][],
        src: "Click to fit frame" as string | undefined,
      };
    }
    return null;
  });

  return (
    <div
      ref={ref}
      style={sx({
        position: "relative",
        minWidth: 0,
        borderRadius: "var(--radius)",
        overflow: "hidden",
        boxShadow: "0 0 0 1px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.04)",
        background: "var(--prof-well)",
      })}
    >
      <div
        ref={host}
        onMouseDown={down}
        onMouseMove={move}
        onMouseLeave={() => setHov(null)}
        onDblClick={dbl}
        style={sx({ position: "relative", height: `${lanes().H}px`, cursor: hov()?.zone ? "pointer" : "grab", userSelect: "none" })}
      >
        <canvas ref={setBase} data-zt-base="" style={sx({ position: "absolute", left: 0, top: 0, display: "block" })} />
        <canvas
          ref={setOver}
          data-zt-overlay=""
          style={sx({ position: "absolute", left: 0, top: 0, display: "block", pointerEvents: "none" })}
        />
      </div>
      <Show when={tip()}>
        {(t) => (
          <div
            data-zt-tip=""
            style={sx(
              chartTip,
              {
                top: `${Math.min(lanes().H - 90, t().y + 14)}px`,
                minWidth: "170px",
                maxWidth: "320px",
                whiteSpace: "normal",
                display: "flex",
                flexDirection: "column",
                gap: "3px",
              },
              t().x < w() / 2 ? { left: `${t().x + 14}px` } : { right: `${w() - t().x + 14}px` },
            )}
          >
            <div style={sx({ color: t().tone || "var(--ink-max)", fontWeight: 500, marginBottom: "2px", overflowWrap: "anywhere" })}>
              {t().head}
            </div>
            <For each={t().rows}>
              {([a, b]) => (
                <div style={sx({ display: "flex", gap: "12px" })}>
                  <span style={sx({ color: "var(--ink-2)" })}>{a}</span>
                  <span style={sx(chartMono, { marginLeft: "auto", color: "var(--ink-value)" })}>{b}</span>
                </div>
              )}
            </For>
            <Show when={t().src}>
              <div style={sx(chartMono, { color: "var(--ink-dim)", marginTop: "2px" })}>{t().src}</div>
            </Show>
          </div>
        )}
      </Show>
    </div>
  );
}
