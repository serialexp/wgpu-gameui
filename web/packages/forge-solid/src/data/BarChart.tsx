// Port of components/data/BarChart.jsx (Forge DS snapshot 1797569150-6948).
//
// Stacked vertical bars. Bars share width evenly (gap 3px, 1px past 40 bars), capped at maxBarWidth.
// Segment edges snap to whole px; a non-zero bar is never under 2px (drawn in its largest series).
// A lone outlier (> 3x the next tallest) is clipped with a break and its value labelled.
// Optional overlay: one value per bar on its own right-hand axis (same thirds), drawn as a line + dots through bar centres.
// X labels adapt: as many as fit at ~64px, anchored on the newest bar. Current bar: hatched + accent "now" tick.
//
// Deviation: scale (docs/design/forge-web.md, "Performance"). The bar geometry is one memo over the
// data and height. Past BAR_CANVAS_AT bars, the bars (and the overlay line) paint into one <canvas>
// instead of a few elements per bar, in colours resolved from the same CSS, with edges on whole
// device pixels. With more bars than pixel columns, a layer draws each column's tallest bar (and
// every running or clipped one; `layerBars`), as LineChart reduces its points. Two layers, every
// bar at full strength and every bar dimmed, are repainted on data, size, theme or legend-fade
// changes; a hover copies the dimmed one and repaints only the hovered column. Hover is an index
// from the pointer's x and the tooltip still covers every bar.

import { createEffect, createMemo, createSignal, For, Index, type JSX, mergeProps, onCleanup, onMount, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import {
  chartMono,
  chartTip,
  DASH,
  HATCH,
  LINE,
  niceMax,
  resolveColour,
  seriesColour,
  seriesFill,
  useWidth,
  watchTheme,
} from "./chartKit.ts";

export interface Bar {
  label: string;
  long_label?: string;
  longLabel?: string;
  /** One value per series, bottom-up. */
  segments: number[];
  /** Dashed cap line across this bar. */
  reference?: number | null;
  /** Window still running: hatched + accent "now" tick. */
  current?: boolean;
}

export interface BarSeries {
  name: string;
  colour: string;
  estimated?: boolean;
}

export interface BarOverlay {
  values: (number | null)[];
  /** Right axis max. Default niceMax of the values. Pass 1 for a 0–100% axis. */
  max?: number;
  format?: (v: number) => string;
  colour: string;
  color?: string;
  label: string;
}

/** Stacked vertical bar chart (usage per day / rate-limit window) with per-bar reference cap, current-window hatch, shared hover and tooltip. */
export interface BarChartProps {
  bars: Bar[];
  /** `colour` is categorical, e.g. oklch(0.68 0.1 <hue>) or var(--ink-glyph). `estimated` draws a 40% fill with full-colour outline. */
  series: BarSeries[];
  /** Axis + tooltip formatter, e.g. v => "1.2M". */
  format?: (v: number) => string;
  /** Plot height in px. Default 190. */
  height?: number;
  /** Controlled hovered bar index — share with a Table's `hovered`. */
  hovered?: number | null;
  onHover?: (index: number | null) => void;
  legend?: boolean;
  referenceLabel?: string;
  emptyLabel?: string;
  zeroLabel?: string;
  /** Default 56. */
  maxBarWidth?: number;
  /** Line + dots through bar centres on a right-hand axis (same thirds). null = no value, line breaks. Shown in tooltip + legend. */
  overlay?: BarOverlay | null;
}

/** Above this many bars, the bars paint into one canvas. */
export const BAR_CANVAS_AT = 300;

const XL = 16;
const PAD = 10;
const CAPS = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-caption)",
  letterSpacing: "var(--track-caption)",
  textTransform: "uppercase",
} as const;
const BREAK_MASK =
  "linear-gradient(to top, #000 calc(100% - 11px), transparent calc(100% - 11px), transparent calc(100% - 8px), #000 calc(100% - 8px))";

/** One bar's drawn geometry, px from the baseline. */
export interface Geo {
  segs: { si: number; y: number; h: number }[];
  h: number;
  clipped: boolean;
  r: number | null;
  t: number;
}

export function BarChart(rawProps: BarChartProps): JSX.Element {
  const props = mergeProps(
    {
      bars: [] as Bar[],
      series: [] as BarSeries[],
      format: (v: number) => String(Math.round(v)),
      height: 190,
      legend: true,
      referenceLabel: "cap (estimated)",
      emptyLabel: "No usage in this range",
      zeroLabel: "No usage in any bucket",
      maxBarWidth: 56,
    },
    rawProps,
  );
  const [ref, w] = useWidth();
  const [own, setOwn] = createSignal<number | null>(null);
  const [ptr, setPtr] = createSignal(false);
  const [hs, setHs] = createSignal<number | "ov" | null>(null);
  const hot = () => (props.hovered !== undefined ? props.hovered : own());
  const setHot = (i: number | null) => {
    const was = hot();
    if (props.hovered === undefined) setOwn(i);
    if (props.onHover && i !== was) props.onHover(i);
  };
  const n = () => props.bars.length;
  const scale = createMemo(() => {
    const totals = props.bars.map((b) => (b.segments || []).reduce((a, v) => a + (v || 0), 0));
    const peaks = props.bars.map((b, i) => Math.max(totals[i], b.reference || 0));
    const sorted = [...peaks].sort((a, b) => b - a);
    const outlier = n() >= 4 && sorted[1] > 0 && sorted[0] > 3 * sorted[1];
    const allZero = n() > 0 && !(sorted[0] > 0);
    const max = niceMax(outlier ? sorted[1] * 1.15 : sorted[0]);
    return { totals, outlier, allZero, max };
  });
  const ticks = createMemo(() =>
    [0, 1, 2, 3].map((k) => ({
      k,
      y: Math.round((props.height * k) / 3),
      label: scale().allZero ? (k ? "" : props.format(0)) : props.format((scale().max * k) / 3),
    })),
  );
  const ov = createMemo(() => (props.overlay?.values && n() ? props.overlay : null));
  const ovC = () => {
    const o = ov();
    return o ? o.colour || o.color || "var(--ink-max)" : "";
  };
  const ovFmt = (v: number) => (ov()?.format ?? ((x: number) => String(Math.round(x))))(v);
  const ovMax = createMemo(() => {
    const o = ov();
    return o ? (o.max ?? niceMax(Math.max(0, ...(o.values.filter((v) => v != null) as number[])))) : 1;
  });
  const ovTicks = createMemo(() =>
    ov()
      ? [1, 2, 3]
          .map((k) => ({ k, y: Math.round((props.height * k) / 3), label: ovFmt((ovMax() * k) / 3) }))
          .concat([{ k: 0, y: 0, label: ovFmt(0) }])
      : [],
  );
  // Memos: cx() runs per bar, so what it reads must not be recomputed per call.
  const rg = createMemo(() => (ov() ? Math.max(24, Math.max(...ovTicks().map((t) => String(t.label).length)) * 6 + 8) : 0));
  const gutter = createMemo(() => (n() ? Math.max(24, Math.max(...ticks().map((t) => String(t.label).length)) * 6 + 8) : 0));
  const plotW = () => Math.max(0, w() - gutter() - rg());
  const slot = createMemo(() => (n() ? plotW() / n() : 0));
  const bw = createMemo(() => Math.max(1, Math.min(slot() - (n() > 40 ? 1 : 3), props.maxBarWidth)));
  const cx = (i: number) => gutter() + (i + 0.5) * slot();
  const top = () => PAD + (scale().outlier ? 4 : 0);

  // Bar geometry: rebuilt when the data or height changes, never on hover.
  const geo = createMemo<Geo[]>(() => {
    const sc = props.height / scale().max;
    return props.bars.map((b, i) => {
      const t = scale().totals[i];
      const clipped = t * sc > props.height + 0.5;
      const s = clipped ? props.height / t : sc;
      let cum = 0;
      let prev = 0;
      let segs: Geo["segs"] = [];
      (b.segments || []).forEach((v, si) => {
        cum += v || 0;
        const y = Math.round(cum * s);
        if (y > prev) segs.push({ si, y: prev, h: y - prev });
        prev = y;
      });
      if (t > 0 && prev < 2) {
        const big = b.segments.indexOf(Math.max(...b.segments));
        segs = [{ si: big, y: 0, h: 2 }];
        prev = 2;
      }
      const r = b.reference != null ? Math.min(props.height, Math.round(b.reference * sc)) : null;
      return { segs, h: prev, clipped, r, t };
    });
  });
  const canvasMode = () => n() > BAR_CANVAS_AT;
  const xs = createMemo(() => {
    const maxLabels = Math.max(2, Math.floor(plotW() / 64));
    const step = Math.max(1, Math.ceil(n() / maxLabels));
    const out: number[] = [];
    for (let i = n() - 1; i >= 0; i -= step) out.unshift(i);
    return out;
  });
  const hasRef = () => props.bars.some((b) => b.reference != null);
  const hasCur = () => props.bars.some((b) => b.current);
  const move = (e: MouseEvent) => {
    if (!slot()) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const i = Math.floor((e.clientX - r.left) / slot());
    setPtr(true);
    setHot(i >= 0 && i < n() ? i : null);
  };
  const leave = () => {
    setPtr(false);
    setHot(null);
  };
  const caption = () => (!n() ? props.emptyLabel : scale().allZero ? props.zeroLabel : null);
  const tipIndex = () => {
    const h = hot();
    return ptr() && h != null && props.bars[h] ? h : null;
  };
  const ovPy = (v: number) => top() + props.height - Math.min(1, Math.max(0, v / ovMax())) * props.height;

  let box: HTMLDivElement | undefined;
  // A signal, not a let: the canvas mounts inside a Show, after this effect may first run.
  const [canvasEl, setCanvas] = createSignal<HTMLCanvasElement>();
  const [themeTick, setThemeTick] = createSignal(0);
  onMount(() => {
    if (!box) return;
    const stop = watchTheme(box, () => setThemeTick((t) => t + 1));
    onCleanup(stop);
  });
  // Canvas mode keeps two offscreen layers, every bar at full strength and every bar dimmed,
  // painted when the data, size, theme or legend fade change. A hover then copies one layer and
  // repaints only the hovered column (paintHover), so it costs the same at 10 000 bars as at 300.
  let input: PaintInput | null = null;
  let col: ((css: string) => string) | null = null;
  const full = document.createElement("canvas");
  const dimmed = document.createElement("canvas");
  let dimmedStale = true;
  const [layers, setLayers] = createSignal(0);
  createEffect(() => {
    const canvas = canvasEl();
    if (!canvasMode() || !canvas || !box || !w()) return;
    themeTick();
    const o = ov();
    const frame = { cx, gutter: gutter(), dpr: window.devicePixelRatio || 1, slot: slot() };
    input = {
      w: w(),
      height: top() + props.height + XL,
      base: top() + props.height,
      dpr: frame.dpr,
      geo: geo(),
      bars: props.bars,
      series: props.series,
      bw: bw(),
      slot: frame.slot,
      gutter: frame.gutter,
      cx,
      hs: hs(),
      overlay: o ? { values: o.values, colour: ovC(), py: ovPy } : null,
      drawn: layerBars(geo(), props.bars, frame),
      points: o ? layerPoints(o.values, n(), frame) : new Int32Array(0),
    };
    col = colourCache(box);
    paintLayer(full, col, input, 1);
    dimmedStale = true;
    setLayers((v) => v + 1);
  });
  createEffect(() => {
    layers();
    const h = hot();
    const canvas = canvasEl();
    if (!canvasMode() || !canvas || !input || !col) return;
    if (h == null || h < 0 || h >= input.geo.length) {
      const ctx = prepare(canvas, input);
      ctx?.setTransform(1, 0, 0, 1, 0, 0);
      ctx?.drawImage(full, 0, 0);
      return;
    }
    if (dimmedStale) {
      paintLayer(dimmed, col, input, DIM);
      dimmedStale = false;
    }
    paintHover(canvas, dimmed, col, input, h);
  });

  const setBox = (el: HTMLDivElement) => {
    box = el;
    ref(el);
  };

  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "8px", minWidth: 0 })}>
      <div ref={setBox} style={sx({ position: "relative", height: `${top() + props.height + XL}px`, userSelect: "none" })}>
        <For each={ticks()}>
          {(t) => (
            <>
              <span
                style={sx({
                  position: "absolute",
                  left: `${gutter()}px`,
                  right: `${rg()}px`,
                  bottom: `${XL + t.y}px`,
                  height: "1px",
                  background: t.k ? "rgba(255,255,255,0.05)" : "rgba(255,255,255,0.14)",
                  boxShadow: t.k ? "none" : "0 1px 0 rgba(0,0,0,0.5)",
                })}
              />
              {n() && t.label !== "" ? (
                <span
                  style={sx({
                    ...chartMono,
                    position: "absolute",
                    left: 0,
                    width: `${gutter() - 6}px`,
                    textAlign: "right",
                    bottom: `${XL + t.y - 6}px`,
                    lineHeight: "12px",
                    color: "var(--ink-dim)",
                  })}
                >
                  {t.label}
                </span>
              ) : null}
            </>
          )}
        </For>
        <For each={ovTicks()}>
          {(t) => (
            <span
              style={sx({
                ...chartMono,
                position: "absolute",
                left: `${w() - rg() + 6}px`,
                width: `${rg() - 6}px`,
                bottom: `${XL + t.y - 6}px`,
                lineHeight: "12px",
                color: ovC(),
                opacity: 0.85,
              })}
            >
              {t.label}
            </span>
          )}
        </For>
        <Show when={caption()}>
          <span
            style={sx({
              ...CAPS,
              position: "absolute",
              left: `${gutter()}px`,
              right: 0,
              top: `${top()}px`,
              height: `${props.height}px`,
              display: "flex",
              alignItems: "center",
              justifyContent: "center",
              color: "var(--ink-caption)",
            })}
          >
            {caption()}
          </span>
        </Show>
        <Show
          when={canvasMode()}
          fallback={
            <Index each={props.bars}>
              {(b, i) => {
                const g = () => geo()[i];
                const dim = () => hot() != null && hot() !== i;
                const left = () => cx(i) - bw() / 2;
                return (
                  <>
                    {g().h ? (
                      <div
                        data-bar=""
                        style={sx({
                          position: "absolute",
                          left: `${left()}px`,
                          width: `${bw()}px`,
                          bottom: `${XL}px`,
                          height: `${g().h}px`,
                          opacity: dim() ? 0.45 : 1,
                          WebkitMaskImage: g().clipped ? BREAK_MASK : undefined,
                          maskImage: g().clipped ? BREAK_MASK : undefined,
                        })}
                      >
                        <For each={g().segs}>
                          {(s) => (
                            <span
                              style={sx({
                                position: "absolute",
                                left: 0,
                                right: 0,
                                bottom: `${s.y}px`,
                                height: `${s.h}px`,
                                ...seriesFill(props.series[s.si] || {}),
                                opacity: hs() != null && hs() !== s.si ? 0.25 : 1,
                              })}
                            />
                          )}
                        </For>
                        {b().current ? <span style={sx({ position: "absolute", inset: 0, backgroundImage: HATCH })} /> : null}
                        <span
                          style={sx({ position: "absolute", left: 0, right: 0, top: 0, height: "1px", background: "rgba(255,255,255,0.22)" })}
                        />
                      </div>
                    ) : (
                      <span
                        data-bar=""
                        style={sx({
                          position: "absolute",
                          left: `${left()}px`,
                          width: `${bw()}px`,
                          bottom: `${XL}px`,
                          height: "1px",
                          background: "var(--ink-dim)",
                          opacity: dim() ? 0.45 : 1,
                        })}
                      />
                    )}
                    {g().r != null ? (
                      <span
                        style={sx({
                          position: "absolute",
                          left: `${left() - 2}px`,
                          width: `${bw() + 4}px`,
                          bottom: `${XL + (g().r ?? 0)}px`,
                          height: "1px",
                          background: DASH("var(--ink-value)"),
                          opacity: dim() ? 0.45 : 0.85,
                          boxShadow: "0 1px 0 rgba(0,0,0,0.55), 0 -1px 0 rgba(0,0,0,0.55)",
                        })}
                      />
                    ) : null}
                    {b().current ? (
                      <span
                        style={sx({
                          position: "absolute",
                          left: `${left()}px`,
                          width: `${bw()}px`,
                          bottom: `${XL - 3}px`,
                          height: "2px",
                          background: "var(--accent)",
                          boxShadow: "0 0 4px var(--accent-glow)",
                        })}
                      />
                    ) : null}
                  </>
                );
              }}
            </Index>
          }
        >
          <canvas
            ref={setCanvas}
            data-chart-canvas=""
            style={{ position: "absolute", left: "0", top: "0", width: `${w()}px`, height: `${top() + props.height + XL}px`, "pointer-events": "none" }}
          />
        </Show>
        <For each={geo().map((g, i) => (g.clipped ? i : -1)).filter((i) => i >= 0)}>
          {(i) => (
            <span
              style={sx({
                ...chartMono,
                fontSize: "var(--text-caption)",
                position: "absolute",
                left: `${cx(i)}px`,
                transform: "translateX(-50%)",
                top: "0px",
                lineHeight: "10px",
                color: "var(--ink-value)",
              })}
            >
              ▲ {props.format(geo()[i].t)}
            </span>
          )}
        </For>
        <Show when={ov() && w()}>
          <OverlayLine
            values={ov()?.values ?? []}
            colour={ovC()}
            n={n()}
            cx={cx}
            py={ovPy}
            hot={hot()}
            total={top() + props.height + XL}
            w={w()}
            opacity={hs() != null && hs() !== "ov" ? 0.25 : 1}
            onlyHot={canvasMode()}
          />
        </Show>
        <For each={xs()}>
          {(i) => {
            const c = () => cx(i);
            const edgeL = () => c() - gutter() < 28;
            const edgeR = () => w() - rg() - c() < 28;
            return (
              <span
                style={sx({
                  ...chartMono,
                  fontSize: "var(--text-caption)",
                  position: "absolute",
                  bottom: 0,
                  lineHeight: "12px",
                  left: edgeR() ? "auto" : `${edgeL() ? Math.max(gutter(), c() - bw() / 2) : c()}px`,
                  right: edgeR() ? `${Math.max(rg(), w() - c() - bw() / 2)}px` : "auto",
                  transform: edgeL() || edgeR() ? "none" : "translateX(-50%)",
                  whiteSpace: "nowrap",
                  color: props.bars[i]?.current ? "var(--accent)" : hot() === i ? "var(--ink-value)" : "var(--ink-dim)",
                })}
              >
                {props.bars[i]?.current ? "now" : props.bars[i]?.label}
              </span>
            );
          }}
        </For>
        <Show when={n()}>
          <div
            data-chart-hit=""
            onMouseMove={move}
            onMouseLeave={leave}
            style={sx({ position: "absolute", left: `${gutter()}px`, right: `${rg()}px`, top: 0, bottom: 0, cursor: "default" })}
          />
        </Show>
        <Show when={tipIndex() != null}>
          <BarTip
            b={props.bars[tipIndex() ?? 0]}
            t={geo()[tipIndex() ?? 0].t}
            series={props.series}
            format={props.format}
            referenceLabel={props.referenceLabel}
            ov={ov()}
            ovC={ovC()}
            ovFmt={ovFmt}
            ovV={ov() ? (ov()?.values[tipIndex() ?? 0] ?? null) : null}
            side={
              cx(tipIndex() ?? 0) < w() / 2
                ? { left: `${cx(tipIndex() ?? 0) + bw() / 2 + 8}px` }
                : { right: `${w() - cx(tipIndex() ?? 0) + bw() / 2 + 8}px` }
            }
          />
        </Show>
      </div>
      <Show when={props.legend && props.series.length}>
        <div style={sx({ display: "flex", flexWrap: "wrap", gap: "4px 14px", paddingLeft: `${gutter()}px` })}>
          <For each={props.series}>
            {(s, si) => (
              <span
                onMouseEnter={() => setHs(si())}
                onMouseLeave={() => setHs(null)}
                style={sx({
                  display: "flex",
                  alignItems: "center",
                  gap: "6px",
                  fontSize: "var(--text-row)",
                  color: hs() === si() ? "var(--ink-value)" : "var(--ink-2)",
                  cursor: "default",
                })}
              >
                <span style={sx({ width: "8px", height: "8px", borderRadius: "1px", flexShrink: 0, ...seriesFill(s) })} />
                {s.name}
                {s.estimated ? <span style={sx({ ...CAPS, color: "var(--ink-dim)" })}>est.</span> : null}
              </span>
            )}
          </For>
          {ov() ? (
            <span
              onMouseEnter={() => setHs("ov")}
              onMouseLeave={() => setHs(null)}
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "6px",
                fontSize: "var(--text-row)",
                color: hs() === "ov" ? "var(--ink-value)" : "var(--ink-2)",
                cursor: "default",
              })}
            >
              <span style={sx({ position: "relative", width: "14px", height: "8px", display: "flex", alignItems: "center", flexShrink: 0 })}>
                <span style={sx({ width: "14px", height: "2px", background: ovC() })} />
                <span
                  style={sx({
                    position: "absolute",
                    left: "4px",
                    top: "1px",
                    width: "6px",
                    height: "6px",
                    borderRadius: "50%",
                    background: ovC(),
                    boxShadow: "0 0 0 1px rgba(0,0,0,0.75)",
                  })}
                />
              </span>
              {ov()?.label}
              <span style={sx({ ...CAPS, color: "var(--ink-dim)" })}>right axis</span>
            </span>
          ) : null}
          {hasRef() ? (
            <span style={sx({ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" })}>
              <span style={sx({ width: "12px", height: "1px", background: DASH("var(--ink-value)") })} />
              {props.referenceLabel}
            </span>
          ) : null}
          {hasCur() ? (
            <span style={sx({ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" })}>
              <span
                style={sx({ width: "8px", height: "8px", borderRadius: "1px", background: "var(--ink-glyph)", backgroundImage: HATCH })}
              />
              current window
            </span>
          ) : null}
        </div>
      </Show>
    </div>
  );
}

function OverlayLine(props: {
  values: (number | null)[];
  colour: string;
  n: number;
  cx: (i: number) => number;
  py: (v: number) => number;
  hot: number | null;
  total: number;
  w: number;
  opacity: number;
  /** Canvas mode: the canvas draws the line and dots; only the hovered marker is drawn here. */
  onlyHot: boolean;
}): JSX.Element {
  // Canvas mode draws the line itself; only the hovered marker is built here.
  const runs = createMemo(() => {
    const out: [number, number, number][][] = [];
    if (props.onlyHot) return out;
    let cur: [number, number, number][] = [];
    props.values.slice(0, props.n).forEach((v, i) => {
      if (v == null) {
        if (cur.length) out.push(cur);
        cur = [];
      } else cur.push([+props.cx(i).toFixed(1), +props.py(v).toFixed(1), i]);
    });
    if (cur.length) out.push(cur);
    return out;
  });
  const hotPoint = (): [number, number] | null => {
    const h = props.hot;
    const v = h != null && h < props.n ? props.values[h] : null;
    return h != null && v != null ? [+props.cx(h).toFixed(1), +props.py(v).toFixed(1)] : null;
  };
  return (
    <svg
      width={props.w}
      height={props.total}
      style={{ position: "absolute", left: "0", top: "0", overflow: "visible", "pointer-events": "none" }}
      opacity={props.opacity}
    >
      <Show when={!props.onlyHot}>
        <For each={runs().filter((r) => r.length > 1)}>
          {(r) => {
            const d = `M${r.map((p) => `${p[0]},${p[1]}`).join("L")}`;
            return (
              <>
                <path d={d} {...LINE} stroke="rgba(0,0,0,0.6)" stroke-width="3.5" />
                <path d={d} {...LINE} stroke={props.colour} stroke-width="1.5" />
              </>
            );
          }}
        </For>
        <For each={runs().flat()}>
          {(p) => (
            <Show when={p[2] !== props.hot}>
              <circle cx={p[0]} cy={p[1]} r="2.5" fill={props.colour} stroke="rgba(0,0,0,0.75)" stroke-width="1" />
            </Show>
          )}
        </For>
      </Show>
      <Show when={hotPoint()}>
        {(p) => (
          <g>
            <circle cx={p()[0]} cy={p()[1]} r="4.5" fill="none" stroke="var(--ink-value)" stroke-width="1" />
            <circle cx={p()[0]} cy={p()[1]} r="3.5" fill={props.colour} stroke="rgba(0,0,0,0.8)" stroke-width="1" />
          </g>
        )}
      </Show>
    </svg>
  );
}

function BarTip(props: {
  b: Bar;
  t: number;
  series: BarSeries[];
  format: (v: number) => string;
  referenceLabel: string;
  side: SxStyle;
  ov: BarOverlay | null;
  ovC: string;
  ovFmt: (v: number) => string;
  ovV: number | null;
}): JSX.Element {
  const row: SxStyle = { display: "flex", alignItems: "center", gap: "8px" };
  const val: SxStyle = { ...chartMono, marginLeft: "auto", paddingLeft: "14px", color: "var(--ink-value)" };
  return (
    <div style={sx({ ...chartTip, ...props.side, top: "0px", minWidth: "160px", display: "flex", flexDirection: "column", gap: "3px" })}>
      <div style={sx({ ...row, marginBottom: "2px" })}>
        <span style={sx({ color: "var(--ink-max)", fontWeight: 500 })}>{props.b.long_label || props.b.longLabel || props.b.label}</span>
        {props.b.current ? <span style={sx({ ...CAPS, color: "var(--accent)", marginLeft: "auto" })}>running</span> : null}
      </div>
      <For each={props.series.map((s, si) => ({ s, si })).reverse()}>
        {({ s, si }) => {
          const v = () => (props.b.segments || [])[si] || 0;
          return (
            <div style={sx({ ...row, opacity: v() ? 1 : 0.5 })}>
              <span style={sx({ width: "7px", height: "7px", borderRadius: "1px", ...seriesFill(s) })} />
              <span style={sx({ color: "var(--ink-2)" })}>
                {s.name}
                {s.estimated ? " (est.)" : ""}
              </span>
              <span style={sx(val)}>{props.format(v())}</span>
            </div>
          );
        }}
      </For>
      <div style={sx({ height: "1px", margin: "2px -8px", background: "rgba(0,0,0,0.5)", boxShadow: "0 1px 0 rgba(255,255,255,0.06)" })} />
      <div style={sx(row)}>
        <span style={sx({ color: "var(--ink-emph)" })}>Total</span>
        <span style={sx({ ...val, color: "var(--ink-max)" })}>{props.format(props.t)}</span>
      </div>
      {props.b.reference != null ? (
        <div style={sx(row)}>
          <span style={sx({ width: "10px", height: "1px", background: DASH("var(--ink-value)") })} />
          <span style={sx({ color: "var(--ink-2)" })}>{props.referenceLabel}</span>
          <span style={sx({ ...val, color: props.t > (props.b.reference ?? 0) ? "var(--warn-meta)" : "var(--ink-value)" })}>
            {props.format(props.b.reference ?? 0)} · {Math.round((props.t / (props.b.reference ?? 1)) * 100)}%
          </span>
        </div>
      ) : null}
      {props.ov ? (
        <div style={sx({ ...row, opacity: props.ovV == null ? 0.5 : 1 })}>
          <span style={sx({ width: "10px", height: "2px", background: props.ovC })} />
          <span style={sx({ color: "var(--ink-2)" })}>{props.ov.label}</span>
          <span style={sx({ ...val, color: props.ovC })}>{props.ovV == null ? "—" : props.ovFmt(props.ovV)}</span>
        </div>
      ) : null}
    </div>
  );
}

interface PaintInput {
  /** CSS px. */
  w: number;
  height: number;
  base: number;
  dpr: number;
  geo: Geo[];
  bars: Bar[];
  series: BarSeries[];
  bw: number;
  slot: number;
  gutter: number;
  cx: (i: number) => number;
  hs: number | "ov" | null;
  overlay: { values: (number | null)[]; colour: string; py: (v: number) => number } | null;
  /** Bars the layers draw, ascending (see `layerBars`). */
  drawn: Int32Array;
  /** Overlay points the layers draw, ascending (see `layerPoints`). */
  points: Int32Array;
}

/** A dimmed bar's opacity (the DOM path's, for every bar but the hovered one). */
const DIM = 0.45;

/** The device-pixel column bar or point `i` falls in. */
const columnOf = (p: { cx: (i: number) => number; gutter: number; dpr: number }, i: number) =>
  Math.floor((p.cx(i) - p.gutter) * p.dpr);

/**
 * The bars a canvas layer draws. While every bar has a device-pixel column of its own, all of
 * them. With more bars than columns (they are then 1px wide and overlap), the tallest of each
 * column, as LineChart keeps each column's extremes, plus every running or clipped bar, so the
 * envelope, the "now" bar and the break survive. Hover and the tooltip still use every bar.
 */
export function layerBars(
  geo: readonly Geo[],
  bars: readonly Bar[],
  p: { cx: (i: number) => number; gutter: number; dpr: number; slot: number },
): Int32Array {
  const n = geo.length;
  if (p.slot * p.dpr >= 1) return Int32Array.from({ length: n }, (_, i) => i);
  const keep = new Uint8Array(n);
  let col = Number.NaN;
  let best = -1;
  for (let i = 0; i < n; i++) {
    const c = columnOf(p, i);
    if (c !== col) {
      if (best >= 0) keep[best] = 1;
      col = c;
      best = i;
    } else if (geo[i].h > geo[best].h) best = i;
    if (bars[i].current || geo[i].clipped) keep[i] = 1;
  }
  if (best >= 0) keep[best] = 1;
  return collect(keep);
}

/** The overlay points a canvas layer draws: all, or each column's lowest and highest (and its gaps' edges). */
export function layerPoints(
  values: readonly (number | null)[],
  n: number,
  p: { cx: (i: number) => number; gutter: number; dpr: number; slot: number },
): Int32Array {
  const m = Math.min(n, values.length);
  if (p.slot * p.dpr >= 1) return Int32Array.from({ length: m }, (_, i) => i);
  const keep = new Uint8Array(m);
  let col = Number.NaN;
  let lo = -1;
  let hi = -1;
  const flush = () => {
    if (lo >= 0) keep[lo] = keep[hi] = 1;
  };
  for (let i = 0; i < m; i++) {
    const c = columnOf(p, i);
    if (c !== col) {
      flush();
      col = c;
      lo = hi = -1;
    }
    const v = values[i];
    if (v == null) {
      // A gap breaks the line: keep the points either side of it.
      if (i > 0 && values[i - 1] != null) keep[i - 1] = 1;
      if (i + 1 < m && values[i + 1] != null) keep[i + 1] = 1;
      keep[i] = 1;
      continue;
    }
    if (lo < 0 || v < (values[lo] as number)) lo = i;
    if (hi < 0 || v > (values[hi] as number)) hi = i;
  }
  flush();
  return collect(keep);
}

function collect(keep: Uint8Array): Int32Array {
  let k = 0;
  for (let i = 0; i < keep.length; i++) k += keep[i];
  const out = new Int32Array(k);
  k = 0;
  for (let i = 0; i < keep.length; i++) if (keep[i]) out[k++] = i;
  return out;
}

/** Entries of the ascending `idx` within [from, to). */
function within(idx: Int32Array, from: number, to: number): Int32Array {
  return idx.subarray(first(idx, from), first(idx, to));
}

/** CSS colours resolved where the chart sits, each once per paint. */
function colourCache(host: HTMLElement): (css: string) => string {
  const colours = new Map<string, string>();
  return (css) => {
    let c = colours.get(css);
    if (c == null) {
      c = resolveColour(host, css);
      colours.set(css, c);
    }
    return c;
  };
}

/** A canvas the size of the chart in device pixels, its context scaled to CSS px and cleared. */
function prepare(canvas: HTMLCanvasElement, p: PaintInput): CanvasRenderingContext2D | null {
  const W = Math.round(p.w * p.dpr);
  const H = Math.round(p.height * p.dpr);
  if (canvas.width !== W) canvas.width = W;
  if (canvas.height !== H) canvas.height = H;
  const ctx = canvas.getContext("2d");
  if (!ctx) return null;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, W, H);
  ctx.setTransform(p.dpr, 0, 0, p.dpr, 0, 0);
  return ctx;
}

/**
 * Bars `idx` at opacity `dim`: the segments, hatch, highlight, break, reference caps and
 * running tick the DOM path draws per bar. Each kind of mark is one path per colour, so a
 * paint costs a few dozen canvas calls rather than several per bar.
 */
function paintBars(
  ctx: CanvasRenderingContext2D,
  col: (css: string) => string,
  p: PaintInput,
  idx: ArrayLike<number>,
  dim: number,
): void {
  const n = idx.length;
  if (!n) return;
  // Edges on whole device pixels, as layout snaps the DOM path's boxes: crisp, and rasterised
  // without coverage antialiasing, which made the 1px bars of a dense layer cost several times more.
  const bw = Math.max(1, Math.round(p.bw * p.dpr)) / p.dpr;
  const half = p.bw / 2;
  const left = (i: number) => Math.round((p.cx(i) - half) * p.dpr) / p.dpr;
  p.series.forEach((ser, si) => {
    const path = new Path2D();
    const edge = ser.estimated ? new Path2D() : null;
    let any = false;
    for (let k = 0; k < n; k++) {
      const i = idx[k];
      for (const s of p.geo[i].segs)
        if (s.si === si) {
          const y = p.base - s.y - s.h;
          path.rect(left(i), y, bw, s.h);
          edge?.rect(left(i) + 0.5, y + 0.5, Math.max(0, bw - 1), Math.max(0, s.h - 1));
          any = true;
        }
    }
    if (!any) return;
    const c = seriesColour(ser);
    ctx.globalAlpha = dim * (p.hs != null && p.hs !== si ? 0.25 : 1);
    // Estimated: the hue at 40% with a full-strength 1px inset outline (seriesFill).
    ctx.fillStyle = col(edge ? `color-mix(in oklch, ${c} 40%, transparent)` : c);
    ctx.fill(path);
    if (edge) {
      ctx.strokeStyle = col(c);
      ctx.lineWidth = 1;
      ctx.stroke(edge);
    }
  });
  ctx.globalAlpha = dim;
  let hatch: CanvasPattern | null | undefined;
  const tops = new Path2D();
  const empty = new Path2D();
  const caps = new Path2D();
  const dashes = new Path2D();
  let anyEmpty = false;
  let anyCap = false;
  for (let k = 0; k < n; k++) {
    const i = idx[k];
    const g = p.geo[i];
    const x = left(i);
    if (g.h) {
      if (p.bars[i].current) {
        hatch ??= hatchPattern(ctx);
        if (hatch) {
          ctx.fillStyle = hatch;
          ctx.fillRect(x, p.base - g.h, bw, g.h);
        }
      }
      tops.rect(x, p.base - g.h, bw, 1);
    } else {
      empty.rect(x, p.base - 1, bw, 1);
      anyEmpty = true;
    }
    if (g.r != null) {
      // Reference cap: a dashed 1px line (3 on, 2 off) between two 55% black rules, 2px past the bar.
      anyCap = true;
      const x0 = x - 2;
      const x1 = x0 + bw + 4;
      const y = p.base - g.r - 1;
      caps.rect(x0, y - 1, x1 - x0, 1);
      caps.rect(x0, y + 1, x1 - x0, 1);
      for (let d = x0; d < x1; d += 5) dashes.rect(d, y, Math.min(3, x1 - d), 1);
    }
  }
  ctx.fillStyle = "rgba(255,255,255,0.22)";
  ctx.fill(tops);
  // The clipped outlier's break: 3px of nothing, 8px below its top.
  for (let k = 0; k < n; k++) {
    const i = idx[k];
    if (p.geo[i].clipped) ctx.clearRect(left(i), p.base - p.geo[i].h + 8, bw, 3);
  }
  if (anyEmpty) {
    ctx.fillStyle = col("var(--ink-dim)");
    ctx.fill(empty);
  }
  if (anyCap) {
    ctx.globalAlpha = dim < 1 ? DIM : 0.85;
    ctx.fillStyle = "rgba(0,0,0,0.55)";
    ctx.fill(caps);
    ctx.fillStyle = col("var(--ink-value)");
    ctx.fill(dashes);
  }
  // The running window's accent tick under the bar, never dimmed, with its glow.
  ctx.globalAlpha = 1;
  for (let k = 0; k < n; k++) {
    const i = idx[k];
    if (!p.bars[i].current) continue;
    ctx.save();
    ctx.shadowColor = col("var(--accent-glow)");
    ctx.shadowBlur = 4 * p.dpr;
    ctx.fillStyle = col("var(--accent)");
    ctx.fillRect(left(i), p.base + 1, bw, 2);
    ctx.restore();
  }
}

/** The overlay line through points `idx` and their dots, skipping `skip`'s (the hovered marker is an element). */
function paintOverlay(
  ctx: CanvasRenderingContext2D,
  col: (css: string) => string,
  p: PaintInput,
  idx: ArrayLike<number>,
  skip: number | null,
): void {
  const o = p.overlay;
  if (!o || !idx.length) return;
  ctx.globalAlpha = p.hs != null && p.hs !== "ov" ? 0.25 : 1;
  const colour = col(o.colour);
  const line = new Path2D();
  const dots = new Path2D();
  let open = false;
  for (let k = 0; k < idx.length; k++) {
    const i = idx[k];
    const v = o.values[i];
    if (v == null) {
      open = false;
      continue;
    }
    const x = p.cx(i);
    const y = o.py(v);
    if (open) line.lineTo(x, y);
    else line.moveTo(x, y);
    open = true;
    if (i === skip) continue;
    dots.moveTo(x + 2.5, y);
    dots.arc(x, y, 2.5, 0, Math.PI * 2);
  }
  ctx.lineJoin = "miter";
  ctx.miterLimit = 4;
  ctx.strokeStyle = "rgba(0,0,0,0.6)";
  ctx.lineWidth = 3.5;
  ctx.stroke(line);
  ctx.strokeStyle = colour;
  ctx.lineWidth = 1.5;
  ctx.stroke(line);
  ctx.fillStyle = colour;
  ctx.fill(dots);
  ctx.strokeStyle = "rgba(0,0,0,0.75)";
  ctx.lineWidth = 1;
  ctx.stroke(dots);
  ctx.globalAlpha = 1;
}

/** A whole layer: the drawn bars at opacity `dim`, then the overlay. */
function paintLayer(canvas: HTMLCanvasElement, col: (css: string) => string, p: PaintInput, dim: number): void {
  const ctx = prepare(canvas, p);
  if (!ctx) return;
  paintBars(ctx, col, p, p.drawn, dim);
  paintOverlay(ctx, col, p, p.points, null);
}

/**
 * The hovered frame from the dimmed layer: copy it, then repaint only the hovered bar's column —
 * its dimmed neighbours, the bar at full strength on top, and the overlay through the column —
 * under a clip, so a hover costs one copy and a handful of bars whatever the bar count.
 */
function paintHover(
  canvas: HTMLCanvasElement,
  dimmed: HTMLCanvasElement,
  col: (css: string) => string,
  p: PaintInput,
  hot: number,
): void {
  const ctx = prepare(canvas, p);
  if (!ctx) return;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.drawImage(dimmed, 0, 0);
  ctx.setTransform(p.dpr, 0, 0, p.dpr, 0, 0);
  // The column: the bar, its 2px cap overhang and its overlay dot, plus a pixel of antialiasing.
  const reach = Math.max(p.bw / 2 + 3, 5);
  const x0 = p.cx(hot) - reach;
  const x1 = p.cx(hot) + reach;
  // Bars and dots whose marks reach into the column (a bar spans bw/2 + 2, a dot 3.5).
  const pad = Math.max(p.bw / 2 + 2, 4);
  const lo = Math.max(0, Math.floor((x0 - pad - p.gutter) / p.slot) - 1);
  const hi = Math.min(p.geo.length, Math.ceil((x1 + pad - p.gutter) / p.slot) + 1);
  ctx.save();
  ctx.beginPath();
  ctx.rect(x0, 0, x1 - x0, p.height);
  ctx.clip();
  ctx.clearRect(x0, 0, x1 - x0, p.height);
  const near = Array.from(within(p.drawn, lo, hi)).filter((i) => i !== hot);
  paintBars(ctx, col, p, near, DIM);
  paintBars(ctx, col, p, [hot], 1);
  // One drawn point either side, so the line enters and leaves the column as it does in the layer.
  const from = Math.max(0, first(p.points, lo) - 1);
  const to = Math.min(p.points.length, first(p.points, hi) + 1);
  paintOverlay(ctx, col, p, p.points.subarray(from, to), hot);
  ctx.restore();
}

/** The first position in the ascending `idx` holding a value >= `v`. */
function first(idx: Int32Array, v: number): number {
  let lo = 0;
  let hi = idx.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (idx[m] < v) lo = m + 1;
    else hi = m;
  }
  return lo;
}

/** The DS's HATCH (135°, 1.5px dark line every 4px) as a canvas pattern. */
function hatchPattern(ctx: CanvasRenderingContext2D): CanvasPattern | null {
  const tile = document.createElement("canvas");
  tile.width = 4;
  tile.height = 4;
  const t = tile.getContext("2d");
  if (!t) return null;
  t.strokeStyle = "rgba(0,0,0,0.45)";
  t.lineWidth = 1.5;
  for (const off of [-4, 0, 4]) {
    t.beginPath();
    t.moveTo(off, 4);
    t.lineTo(off + 4, 0);
    t.stroke();
  }
  return ctx.createPattern(tile, "repeat");
}
