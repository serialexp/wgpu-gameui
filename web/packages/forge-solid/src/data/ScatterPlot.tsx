// Port of components/data/ScatterPlot.jsx (Forge DS snapshot 1797569150-6948).
//
// Small scatter in a sunken well. y runs 0..nice(max); x is 0..1 or a time span (min..max).
// Minimal axes: y max top-left and 0 bottom-left inside the well; optional x span labels underneath.
// Flagged points draw amber and sit above the fit points. Hover snaps to the nearest point within 10px.
//
// Deviation: scale (docs/design/forge-web.md, "Performance"). Point positions go into a 10px grid once per
// data or size change, and hover looks only at the cells within reach instead of scanning every
// point. Past SCATTER_CANVAS_AT points they paint into one <canvas> (repainted on theme changes);
// the hovered point is drawn over it as an element.

import { createEffect, createMemo, createSignal, For, Index, type JSX, mergeProps, onCleanup, onMount, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { chartMono, chartTip, DASH, niceMax, resolveColour, useWidth, watchTheme } from "./chartKit.ts";

export interface ScatterPoint {
  x: number;
  y: number;
  flagged?: boolean;
  tip?: JSX.Element;
}

/** Small scatter in a sunken well: fit points, amber flagged points, dashed median, hover tooltip, empty state. */
export interface ScatterPlotProps {
  /** x is 0..1 or a timestamp; `tip` is shown under the value on hover (e.g. when observed). */
  points: ScatterPoint[];
  reference_y?: number | null;
  referenceY?: number | null;
  referenceLabel?: string;
  /** Fit point colour. */
  colour?: string;
  /** Well height. Default 110. */
  height?: number;
  format?: (v: number) => string;
  /** Span labels under the well, e.g. ["14 d ago", "now"]. */
  xLabels?: JSX.Element[];
  /** Below this count the empty state shows. Default 3. */
  minPoints?: number;
  emptyLabel?: string;
  emptyHint?: string;
  flaggedLabel?: string;
}

/** Above this many points, the points paint into one canvas. */
export const SCATTER_CANVAS_AT = 400;
/** Hover reach, px (upstream's squared bound of 100). */
const REACH = 10;
const PAD = 8;
const YL = 14; // y-label column kept clear of points

/** Points bucketed by pixel cell, for nearest-point queries that look only at nearby cells. */
export interface PointGrid {
  /** The nearest point strictly within `reach` px of (x, y), lowest index on a tie; null if none. */
  nearest(x: number, y: number, reach: number): number | null;
  /** Points the last `nearest` call measured (instrumentation for the scale tests). */
  visited: number;
}

export function createPointGrid(xs: ArrayLike<number>, ys: ArrayLike<number>, cell: number): PointGrid {
  const cells = new Map<number, number[]>();
  const keyOf = (cx: number, cy: number) => cx * 1048576 + cy;
  for (let i = 0; i < xs.length; i++) {
    const k = keyOf(Math.floor(xs[i] / cell), Math.floor(ys[i] / cell));
    const list = cells.get(k);
    if (list) list.push(i);
    else cells.set(k, [i]);
  }
  const grid: PointGrid = {
    visited: 0,
    nearest(x, y, reach) {
      let best: number | null = null;
      let bd = reach * reach;
      let visited = 0;
      const c0 = Math.floor((x - reach) / cell);
      const c1 = Math.floor((x + reach) / cell);
      const r0 = Math.floor((y - reach) / cell);
      const r1 = Math.floor((y + reach) / cell);
      for (let cx = c0; cx <= c1; cx++)
        for (let cy = r0; cy <= r1; cy++) {
          const list = cells.get(keyOf(cx, cy));
          if (!list) continue;
          for (const i of list) {
            visited++;
            const d = (xs[i] - x) ** 2 + (ys[i] - y) ** 2;
            if (d < bd || (d === bd && best != null && i < best)) {
              bd = d;
              best = i;
            }
          }
        }
      grid.visited = visited;
      return best;
    },
  };
  return grid;
}

/** CSS px square a canvas dot is drawn in: the 5px dot and its 1px ring, with a pixel to spare. */
const DOT_BOX = 8;

/** A canvas dot as the DOM draws one: a 5px disc in `fill` inside a 1px ring at 75% black. */
function dotSprite(fill: string, dpr: number): HTMLCanvasElement | null {
  const c = document.createElement("canvas");
  c.width = c.height = Math.ceil(DOT_BOX * dpr);
  const g = c.getContext("2d");
  if (!g) return null;
  g.scale(dpr, dpr);
  const m = DOT_BOX / 2;
  g.fillStyle = fill;
  g.beginPath();
  g.arc(m, m, 2.5, 0, Math.PI * 2);
  g.fill();
  g.strokeStyle = "rgba(0,0,0,0.75)";
  g.lineWidth = 1;
  g.beginPath();
  g.arc(m, m, 3, 0, Math.PI * 2);
  g.stroke();
  return c;
}

/** A dot's covered pixels: offsets in the sprite and premultiplied RGBA (0..1), four per pixel. */
interface Stamp {
  dx: Int16Array;
  dy: Int16Array;
  rgba: Float32Array;
}

function dotStamp(fill: string, dpr: number): Stamp | null {
  const sprite = dotSprite(fill, dpr);
  const g = sprite?.getContext("2d");
  if (!sprite || !g) return null;
  const s = sprite.width;
  const px = g.getImageData(0, 0, s, s).data;
  const keep: number[] = [];
  for (let k = 0; k < s * s; k++) if (px[k * 4 + 3]) keep.push(k);
  const dx = new Int16Array(keep.length);
  const dy = new Int16Array(keep.length);
  const rgba = new Float32Array(keep.length * 4);
  keep.forEach((k, j) => {
    const a = px[k * 4 + 3] / 255;
    dx[j] = k % s;
    dy[j] = Math.floor(k / s);
    rgba[j * 4] = (px[k * 4] / 255) * a;
    rgba[j * 4 + 1] = (px[k * 4 + 1] / 255) * a;
    rgba[j * 4 + 2] = (px[k * 4 + 2] / 255) * a;
    rgba[j * 4 + 3] = a;
  });
  return { dx, dy, rgba };
}

/** `st` composited source-over at device pixel (x, y) into the premultiplied `acc`, clipped to W×H. */
function stamp(acc: Float32Array, W: number, H: number, st: Stamp, x: number, y: number): void {
  const { dx, dy, rgba } = st;
  for (let j = 0; j < dx.length; j++) {
    const px = x + dx[j];
    const py = y + dy[j];
    if (px < 0 || py < 0 || px >= W || py >= H) continue;
    const o = (py * W + px) * 4;
    const c = j * 4;
    const keep = 1 - rgba[c + 3];
    acc[o] = rgba[c] + acc[o] * keep;
    acc[o + 1] = rgba[c + 1] + acc[o + 1] * keep;
    acc[o + 2] = rgba[c + 2] + acc[o + 2] * keep;
    acc[o + 3] = rgba[c + 3] + acc[o + 3] * keep;
  }
}

/** The premultiplied buffer as canvas pixels, every alpha scaled by `alpha`. */
function unpremultiply(acc: Float32Array, W: number, H: number, alpha: number): ImageData {
  const img = new ImageData(W, H);
  const out = img.data;
  for (let o = 0; o < out.length; o += 4) {
    const a = acc[o + 3];
    if (a <= 0) continue;
    out[o] = (acc[o] / a) * 255;
    out[o + 1] = (acc[o + 1] / a) * 255;
    out[o + 2] = (acc[o + 2] / a) * 255;
    out[o + 3] = a * alpha * 255;
  }
  return img;
}

export function ScatterPlot(rawProps: ScatterPlotProps): JSX.Element {
  const props = mergeProps(
    {
      points: [] as ScatterPoint[],
      referenceLabel: "median",
      colour: "oklch(0.68 0.1 200)",
      height: 110,
      format: (v: number) => String(v),
      minPoints: 3,
      emptyLabel: "Not enough readings yet",
      flaggedLabel: "excluded from fit",
    },
    rawProps,
  );
  const [ref, w] = useWidth();
  const [hot, setHot] = createSignal<number | null>(null);
  const ry = () => props.reference_y ?? props.referenceY ?? null;
  const frame = createMemo(() => {
    const pts = props.points;
    let ymax = 0;
    let unit = true;
    let lo = Number.POSITIVE_INFINITY;
    let hi = Number.NEGATIVE_INFINITY;
    for (const p of pts) {
      if (p.y > ymax) ymax = p.y;
      if (!(p.x >= 0 && p.x <= 1)) unit = false;
      if (p.x < lo) lo = p.x;
      if (p.x > hi) hi = p.x;
    }
    const r = ry();
    if (r != null && r > ymax) ymax = r;
    return { max: niceMax(ymax * 1.08), x0: unit ? 0 : lo, x1: unit ? 1 : hi };
  });
  const px = (x: number) => {
    const { x0, x1 } = frame();
    return PAD + YL + (x1 > x0 ? (x - x0) / (x1 - x0) : 0.5) * Math.max(0, w() - PAD * 2 - YL * 2);
  };
  const py = (y: number) => props.height - PAD - (y / frame().max) * (props.height - PAD * 2);
  const enough = () => props.points.length >= props.minPoints;
  const canvasMode = () => props.points.length > SCATTER_CANVAS_AT;
  // Pixel positions and the hover grid: once per data or size change.
  const placed = createMemo(() => {
    const n = props.points.length;
    const xs = new Float64Array(n);
    const ys = new Float64Array(n);
    props.points.forEach((p, i) => {
      xs[i] = px(p.x);
      ys[i] = py(p.y);
    });
    return { xs, ys, grid: createPointGrid(xs, ys, REACH) };
  });
  const order = createMemo(() =>
    props.points.map((_, i) => i).sort((a, b) => (props.points[a].flagged ? 1 : 0) - (props.points[b].flagged ? 1 : 0)),
  );
  const move = (e: MouseEvent) => {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    setHot(placed().grid.nearest(e.clientX - r.left, e.clientY - r.top, REACH));
  };
  const hp = () => {
    const h = hot();
    return h != null ? props.points[h] : null;
  };
  const plate: SxStyle = {
    background: "var(--well-deep)",
    padding: "0 3px",
    borderRadius: "1px",
    zIndex: 2,
    pointerEvents: "none",
    boxShadow: "0 0 0 1px rgba(0,0,0,0.35)",
  };
  const axis: SxStyle = {
    ...chartMono,
    ...plate,
    fontSize: "var(--text-caption)",
    position: "absolute",
    left: "3px",
    lineHeight: "10px",
    color: "var(--ink-dim)",
  };
  const dotStyle = (p: ScatterPoint, h: boolean): SxStyle => {
    const s = h ? 7 : 5;
    return {
      position: "absolute",
      left: `${px(p.x) - s / 2}px`,
      top: `${py(p.y) - s / 2}px`,
      width: `${s}px`,
      height: `${s}px`,
      borderRadius: "50%",
      background: p.flagged ? "var(--warn-meta)" : props.colour,
      boxShadow: h ? "0 0 0 1px rgba(0,0,0,0.8), 0 0 0 2px var(--ink-value)" : "0 0 0 1px rgba(0,0,0,0.75)",
      opacity: enough() ? 1 : 0.5,
    };
  };

  let box: HTMLDivElement | undefined;
  // A signal, not a let: the canvas mounts inside a Show, after this effect may first run.
  const [canvasEl, setCanvas] = createSignal<HTMLCanvasElement>();
  const [themeTick, setThemeTick] = createSignal(0);
  onMount(() => {
    if (!box) return;
    const stop = watchTheme(box, () => setThemeTick((t) => t + 1));
    onCleanup(stop);
  });
  createEffect(() => {
    const canvas = canvasEl();
    if (!canvasMode() || !canvas || !box || !w()) return;
    themeTick();
    const { xs, ys } = placed();
    const dpr = window.devicePixelRatio || 1;
    const W = Math.round(w() * dpr);
    const H = Math.round(props.height * dpr);
    if (canvas.width !== W) canvas.width = W;
    if (canvas.height !== H) canvas.height = H;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    // One dot per colour rasterised once by the canvas, then composited per point on whole device
    // pixels (as the DOM snaps its dots) into a buffer written in one putImageData: a drawImage
    // per point costs about 1.3 µs of call overhead, four times the blend itself.
    const fit = dotStamp(resolveColour(box, props.colour), dpr);
    const flagged = dotStamp(resolveColour(box, "var(--warn-meta)"), dpr);
    if (!fit || !flagged) return;
    const acc = new Float32Array(W * H * 4);
    const r = DOT_BOX / 2;
    for (const i of order())
      stamp(acc, W, H, props.points[i].flagged ? flagged : fit, Math.round((xs[i] - r) * dpr), Math.round((ys[i] - r) * dpr));
    ctx.putImageData(unpremultiply(acc, W, H, enough() ? 1 : 0.5), 0, 0);
  });

  const setBox = (el: HTMLDivElement) => {
    box = el;
    ref(el);
  };

  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "4px", minWidth: 0 })}>
      <div
        ref={setBox}
        onMouseMove={(e) => enough() && move(e)}
        onMouseLeave={() => setHot(null)}
        style={sx({
          position: "relative",
          height: `${props.height}px`,
          borderRadius: "var(--radius)",
          background: "var(--well-deep)",
          border: "1px solid var(--well-border)",
          boxShadow: "var(--well-inset)",
          boxSizing: "border-box",
          userSelect: "none",
        })}
      >
        <Show when={enough()}>
          <span style={sx({ ...axis, top: "4px" })}>{props.format(frame().max)}</span>
          <span style={sx({ ...axis, bottom: "4px" })}>0</span>
        </Show>
        <Show when={ry() != null && enough()}>
          <span
            style={sx({
              position: "absolute",
              left: `${PAD + YL}px`,
              right: `${PAD + YL}px`,
              top: `${py(ry() ?? 0)}px`,
              height: "1px",
              background: DASH("var(--ink-glyph)"),
            })}
          />
          <span
            style={sx({
              ...chartMono,
              fontSize: "var(--text-caption)",
              ...plate,
              position: "absolute",
              right: "3px",
              top: `${py(ry() ?? 0) - 5}px`,
              lineHeight: "10px",
              color: "var(--ink-glyph)",
            })}
          >
            {props.referenceLabel} {props.format(ry() ?? 0)}
          </span>
        </Show>
        <Show when={w()}>
          <Show
            when={canvasMode()}
            fallback={
              <Index each={order()}>{(i) => <span data-point="" style={sx(dotStyle(props.points[i()], hot() === i()))} />}</Index>
            }
          >
            <canvas
              ref={setCanvas}
              data-chart-canvas=""
              style={{ position: "absolute", left: "0", top: "0", width: `${w()}px`, height: `${props.height}px`, "pointer-events": "none" }}
            />
            <Show when={hp()}>{(p) => <span data-point="" style={sx(dotStyle(p(), true))} />}</Show>
          </Show>
        </Show>
        <Show when={!enough()}>
          <div
            style={sx({
              position: "absolute",
              inset: 0,
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              gap: "4px",
              textAlign: "center",
              padding: "0 12px",
            })}
          >
            <span
              style={sx({
                fontFamily: "var(--font-mono)",
                fontSize: "var(--text-caption)",
                letterSpacing: "var(--track-caption)",
                textTransform: "uppercase",
                color: "var(--ink-caption)",
              })}
            >
              {props.emptyLabel}
            </span>
            <span style={sx({ ...chartMono, color: "var(--ink-dim)" })}>
              {props.emptyHint || `${props.points.length} of ${props.minPoints} readings`}
            </span>
          </div>
        </Show>
        <Show when={hp()}>
          {(p) => (
            <div
              style={sx({
                ...chartTip,
                top: `${Math.max(0, py(p().y) - 8)}px`,
                transform: "translateY(-100%)",
                ...(px(p().x) < w() / 2 ? { left: `${px(p().x) - 8}px` } : { right: `${w() - px(p().x) - 8}px` }),
              })}
            >
              <div style={sx({ display: "flex", gap: "8px", alignItems: "baseline" })}>
                <span style={sx({ ...chartMono, color: "var(--ink-max)" })}>{props.format(p().y)}</span>
                {p().flagged ? (
                  <span
                    style={sx({
                      fontFamily: "var(--font-mono)",
                      fontSize: "var(--text-caption)",
                      letterSpacing: "var(--track-caption)",
                      textTransform: "uppercase",
                      color: "var(--warn-meta)",
                    })}
                  >
                    {props.flaggedLabel}
                  </span>
                ) : null}
              </div>
              {p().tip ? <div style={sx({ color: "var(--ink-2)", marginTop: "2px" })}>{p().tip}</div> : null}
            </div>
          )}
        </Show>
      </div>
      {props.xLabels ? (
        <div
          style={sx({
            ...chartMono,
            fontSize: "var(--text-caption)",
            display: "flex",
            justifyContent: "space-between",
            color: "var(--ink-dim)",
            padding: "0 2px",
          })}
        >
          <For each={props.xLabels}>{(l) => <span>{l}</span>}</For>
        </div>
      ) : null}
    </div>
  );
}
