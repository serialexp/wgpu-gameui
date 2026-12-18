// Port of components/data/LineChart.jsx (Forge DS snapshot 1797569150-6948).
//
// Multi-series line chart. Same frame as BarChart: thirds gridlines on a nice max, left gutter, x-label thinning
// anchored on the newest point, legend fade, side tooltip. x is index or a sorted f64 (time); values may be null (gap).
// Lines: 1.5px over a 3.5px dark halo, miter joins with bevel fallback (miter limit 4). Area: fade 24% -> 0 down to 0.
// time: x is epoch ms; labels snap to whole hours/days/weeks/months. current: running point (true = last) -> hollow dot, accent "now".
// Large series are reduced to a min + max per pixel column before drawing.
//
// Scale (docs/design/forge-web.md, "Performance"): the reduced runs and their path strings are
// one memo over the data and the frame, so hovering — which only moves the guide, the markers
// and the tooltip — never rebuilds a path. The nearest point is a binary search on x.

import { createMemo, createSignal, createUniqueId, For, Index, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import {
  chartMono,
  chartTip,
  DASH,
  LINE,
  lineRuns,
  niceMax,
  reduceColumns,
  seriesColour,
  timeLong,
  timeTicks,
  useWidth,
} from "./chartKit.ts";

export interface LineSeries {
  name: string;
  colour: string;
  values: (number | null)[];
  dots?: boolean;
  area?: boolean;
  estimated?: boolean;
}

/** Multi-series line chart sharing BarChart's frame: thirds gridlines on a nice max, adaptive x labels, legend fade, side tooltip, snap-to-nearest-x hover with a vertical guide. */
export interface LineChartProps {
  /** Shared x values, sorted ascending (index or epoch ms as f64). Omit to use the index. */
  x?: number[];
  /** `values` align with `x`; null breaks the line. `area` fades the colour down to 0. `estimated` dashes the line. `dots` marks each point (auto-hidden past 1 point / 4px). */
  series: LineSeries[];
  /** x is epoch ms: axis labels snap to whole hours / days / Mondays / months (finest that fits ~64px each); tooltip shows the date. Ignored if `labels` is set. */
  time?: boolean;
  /** Running point (true = last index): hollow dot on every series, accent "now" label + baseline tick, "running" in the tooltip. */
  current?: boolean | number;
  /** Per-point x labels (thinned to fit, anchored on the newest). Otherwise xFormat(x). */
  labels?: string[];
  /** Tooltip header per point. */
  longLabels?: string[];
  xFormat?: (x: number) => string;
  /** Y axis + tooltip formatter. */
  format?: (v: number) => string;
  /** Plot height in px. Default 190. */
  height?: number;
  /** Controlled hovered index — share with a Table. */
  hovered?: number | null;
  onHover?: (index: number | null) => void;
  legend?: boolean;
  /** Dashed horizontal line, labelled on the right. */
  referenceY?: number;
  referenceLabel?: string;
  emptyLabel?: string;
  zeroLabel?: string;
}

const XL = 16;
const PAD = 10;
const INS = 4;
const CAPS = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-caption)",
  letterSpacing: "var(--track-caption)",
  textTransform: "uppercase",
} as const;

interface Drawn {
  area: string[];
  lines: string[];
  singles: [number, number][];
}

export function LineChart(rawProps: LineChartProps): JSX.Element {
  const props = mergeProps(
    {
      series: [] as LineSeries[],
      xFormat: (v: number) => String(v),
      format: (v: number) => String(Math.round(v)),
      height: 190,
      legend: true,
      referenceLabel: "limit",
      time: false,
      emptyLabel: "No data in this range",
      zeroLabel: "All values are zero",
    },
    rawProps,
  );
  const [ref, w] = useWidth();
  const uid = `lc${createUniqueId().replace(/[^a-z0-9]/gi, "")}`;
  const [own, setOwn] = createSignal<number | null>(null);
  const [ptr, setPtr] = createSignal(false);
  const [hs, setHs] = createSignal<number | null>(null);
  const hot = () => (props.hovered !== undefined ? props.hovered : own());
  const setHot = (i: number | null) => {
    const was = hot();
    if (props.hovered === undefined) setOwn(i);
    if (props.onHover && i !== was) props.onHover(i);
  };

  const n = createMemo(() => Math.max(props.x ? props.x.length : 0, 0, ...props.series.map((s) => (s.values || []).length)));
  const xv = (i: number) => (props.x ? props.x[i] : i);
  const stats = createMemo(() => {
    let vmax = 0;
    let any = false;
    for (const s of props.series)
      for (const v of s.values || [])
        if (v != null) {
          any = true;
          if (v > vmax) vmax = v;
        }
    return { vmax, any, allZero: any && !(vmax > 0) };
  });
  const any = () => stats().any;
  const max = createMemo(() => niceMax(Math.max(stats().vmax, props.referenceY || 0)));
  const ticks = createMemo(() =>
    [0, 1, 2, 3].map((k) => ({
      k,
      y: Math.round((props.height * k) / 3),
      label: stats().allZero ? (k ? "" : props.format(0)) : props.format((max() * k) / 3),
    })),
  );
  const gutter = createMemo(() => (any() ? Math.max(24, Math.max(...ticks().map((t) => String(t.label).length)) * 6 + 8) : 0));
  const plotW = () => Math.max(0, w() - gutter() - INS * 2);
  const x0 = () => (n() ? xv(0) : 0);
  const x1 = () => (n() ? xv(n() - 1) : 1);
  const px = (v: number) => gutter() + INS + (x1() > x0() ? (v - x0()) / (x1() - x0()) : 0.5) * plotW();
  const top = PAD;
  const base = () => top + props.height;
  const py = (v: number) => base() - Math.min(1, v / max()) * props.height;

  // The reduced runs and path strings: rebuilt on data, width or scale changes, never on hover.
  const drawn = createMemo<Drawn[]>(() => {
    if (!w()) return [];
    const cols = Math.ceil(plotW());
    const b = base();
    return props.series.map((s) => {
      const runs = lineRuns(reduceColumns(n(), xv, s.values || [], px, cols), px, py);
      const multi = runs.filter((r) => r.length > 1);
      const pathOf = (r: [number, number][]) => `M${r.map((p) => p.join(",")).join("L")}`;
      return {
        area: s.area ? multi.map((r) => `M${r[0][0]},${b}L${r.map((p) => p.join(",")).join("L")}L${r[r.length - 1][0]},${b}Z`) : [],
        lines: multi.map(pathOf),
        singles: runs.filter((r) => r.length === 1).map((r) => r[0]),
      };
    });
  });

  const maxLabels = () => Math.max(2, Math.floor(plotW() / 64));
  const lab = (i: number) => (props.labels ? props.labels[i] : props.xFormat(xv(i)));
  const tipLab = (i: number) =>
    props.longLabels
      ? props.longLabels[i]
      : props.labels
        ? props.labels[i]
        : props.time
          ? timeLong(xv(i), x1() - x0())
          : props.xFormat(xv(i));
  const cur = () =>
    props.current === true
      ? n() - 1
      : typeof props.current === "number" && props.current < n()
        ? props.current
        : null;
  const xt = createMemo(() => {
    let out: { p: number; label: string; i?: number; now?: boolean }[] = [];
    if (!any() || !w()) return out;
    if (props.time && !props.labels) out = timeTicks(x0(), x1(), maxLabels()).map((t) => ({ p: px(t.x), label: t.label }));
    else {
      const step = Math.max(1, Math.ceil(n() / maxLabels()));
      for (let i = n() - 1; i >= 0; i -= step) out.unshift({ p: px(xv(i)), label: lab(i), i });
    }
    const c = cur();
    if (c != null) {
      const cp = px(xv(c));
      out = out.filter((t) => t.i !== c && Math.abs(t.p - cp) >= 44);
      out.push({ p: cp, label: "now", i: c, now: true });
    }
    return out;
  });
  const near = (mx: number) => {
    const t = x0() + ((mx - gutter() - INS) / (plotW() || 1)) * (x1() - x0());
    let lo = 0;
    let hi = n() - 1;
    while (hi - lo > 1) {
      const m = (lo + hi) >> 1;
      if (xv(m) < t) lo = m;
      else hi = m;
    }
    return Math.abs(xv(lo) - t) <= Math.abs(xv(hi) - t) ? lo : hi;
  };
  const move = (e: MouseEvent) => {
    if (!n()) return;
    const host = (e.currentTarget as HTMLElement).parentNode as HTMLElement;
    const r = host.getBoundingClientRect();
    setPtr(true);
    setHot(near(e.clientX - r.left));
  };
  const leave = () => {
    setPtr(false);
    setHot(null);
  };
  const caption = () => (!any() ? props.emptyLabel : stats().allZero ? props.zeroLabel : null);
  const fade = (si: number) => (hs() != null && hs() !== si ? 0.25 : 1);
  const hotIn = () => {
    const h = hot();
    return h != null && h < n() ? h : null;
  };
  const gx = () => {
    const h = hotIn();
    return h != null ? px(xv(h)) : null;
  };
  const dotsOK = () => n() <= plotW() / 4;
  const valueAt = (s: LineSeries, i: number | null) => (i == null ? null : ((s.values || [])[i] ?? null));

  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "8px", minWidth: 0 })}>
      <div ref={ref} style={sx({ position: "relative", height: `${top + props.height + XL}px`, userSelect: "none" })}>
        <For each={ticks()}>
          {(t) => (
            <>
              <span
                style={sx({
                  position: "absolute",
                  left: `${gutter()}px`,
                  right: 0,
                  bottom: `${XL + t.y}px`,
                  height: "1px",
                  background: t.k ? "rgba(255,255,255,0.05)" : "rgba(255,255,255,0.14)",
                  boxShadow: t.k ? "none" : "0 1px 0 rgba(0,0,0,0.5)",
                })}
              />
              {any() && t.label !== "" ? (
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
        <Show when={caption()}>
          <span
            style={sx({
              ...CAPS,
              position: "absolute",
              left: `${gutter()}px`,
              right: 0,
              top: `${top}px`,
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
        <Show when={props.referenceY != null && any()}>
          <span
            style={sx({
              position: "absolute",
              left: `${gutter()}px`,
              right: 0,
              top: `${Math.round(py(props.referenceY ?? 0))}px`,
              height: "1px",
              background: DASH("var(--ink-value)"),
              opacity: 0.7,
            })}
          />
          <span
            style={sx({
              ...chartMono,
              fontSize: "var(--text-caption)",
              position: "absolute",
              right: "0px",
              top: `${Math.round(py(props.referenceY ?? 0)) - 12}px`,
              lineHeight: "10px",
              color: "var(--ink-value)",
              background: "var(--surface-app)",
              padding: "0 0 0 4px",
            })}
          >
            {props.referenceLabel} {props.format(props.referenceY ?? 0)}
          </span>
        </Show>
        <Show when={gx() != null && ptr()}>
          <span
            style={sx({
              position: "absolute",
              left: `${Math.round(gx() ?? 0)}px`,
              top: `${top}px`,
              height: `${props.height}px`,
              width: "1px",
              background: "rgba(255,255,255,0.18)",
            })}
          />
        </Show>
        <Show when={w() && any()}>
          <svg
            width={w()}
            height={top + props.height + XL}
            style={{ position: "absolute", left: "0", top: "0", overflow: "visible", "pointer-events": "none" }}
          >
            <defs>
              <Index each={props.series}>
                {(s, si) =>
                  s().area ? (
                    <linearGradient id={`${uid}g${si}`} x1="0" y1="0" x2="0" y2="1">
                      <stop offset="0" stop-color={seriesColour(s())} stop-opacity={s().estimated ? 0.12 : 0.24} />
                      <stop offset="1" stop-color={seriesColour(s())} stop-opacity="0" />
                    </linearGradient>
                  ) : null
                }
              </Index>
            </defs>
            <Index each={props.series}>
              {(s, si) => {
                const c = () => seriesColour(s());
                const dash = () => (s().estimated ? "4 3" : undefined);
                const dr = () => drawn()[si] ?? { area: [], lines: [], singles: [] };
                return (
                  <g opacity={fade(si)}>
                    <For each={dr().area}>{(p) => <path d={p} fill={`url(#${uid}g${si})`} />}</For>
                    <For each={dr().lines}>
                      {(p) => (
                        <>
                          <path d={p} {...LINE} stroke="rgba(0,0,0,0.55)" stroke-width="3.5" stroke-dasharray={dash()} />
                          <path d={p} {...LINE} stroke={c()} stroke-width="1.5" stroke-dasharray={dash()} />
                        </>
                      )}
                    </For>
                    <For each={dr().singles}>
                      {(p) => <circle cx={p[0]} cy={p[1]} r="2" fill={c()} stroke="rgba(0,0,0,0.75)" stroke-width="1" />}
                    </For>
                    <Show when={s().dots && dotsOK()}>
                      <Index each={s().values || []}>
                        {(v, i) =>
                          v() == null ? null : (
                            <circle
                              cx={px(xv(i))}
                              cy={py(v() as number)}
                              r="2.5"
                              fill={c()}
                              stroke="rgba(0,0,0,0.75)"
                              stroke-width="1"
                            />
                          )
                        }
                      </Index>
                    </Show>
                  </g>
                );
              }}
            </Index>
            <Show when={gx() != null}>
              <Index each={props.series}>
                {(s, si) => (
                  <Show when={valueAt(s(), hotIn()) != null}>
                    <g opacity={fade(si)}>
                      <circle cx={gx() ?? 0} cy={py(valueAt(s(), hotIn()) ?? 0)} r="4.5" fill="none" stroke="var(--ink-value)" stroke-width="1" />
                      <circle
                        cx={gx() ?? 0}
                        cy={py(valueAt(s(), hotIn()) ?? 0)}
                        r="3.5"
                        fill={seriesColour(s())}
                        stroke="rgba(0,0,0,0.8)"
                        stroke-width="1"
                      />
                    </g>
                  </Show>
                )}
              </Index>
            </Show>
            <Show when={cur() != null && cur() !== hot()}>
              <Index each={props.series}>
                {(s, si) => (
                  <Show when={valueAt(s(), cur()) != null}>
                    <g opacity={fade(si)}>
                      <circle cx={px(xv(cur() ?? 0))} cy={py(valueAt(s(), cur()) ?? 0)} r="4.5" fill="rgba(0,0,0,0.6)" />
                      <circle
                        cx={px(xv(cur() ?? 0))}
                        cy={py(valueAt(s(), cur()) ?? 0)}
                        r="3"
                        fill="var(--surface-app)"
                        stroke={seriesColour(s())}
                        stroke-width="1.5"
                      />
                    </g>
                  </Show>
                )}
              </Index>
            </Show>
          </svg>
        </Show>
        <Show when={cur() != null && any()}>
          <span
            style={sx({
              position: "absolute",
              left: `${Math.round(px(xv(cur() ?? 0))) - 6}px`,
              width: "12px",
              bottom: `${XL - 3}px`,
              height: "2px",
              background: "var(--accent)",
              boxShadow: "0 0 4px var(--accent-glow)",
            })}
          />
        </Show>
        <For each={xt()}>
          {(t) => {
            const edgeL = () => t.p - gutter() < 28;
            const edgeR = () => w() - t.p < 28;
            return (
              <span
                style={sx({
                  ...chartMono,
                  fontSize: "var(--text-caption)",
                  position: "absolute",
                  bottom: 0,
                  lineHeight: "12px",
                  left: edgeR() ? "auto" : `${edgeL() ? gutter() : t.p}px`,
                  right: edgeR() ? "0px" : "auto",
                  transform: edgeL() || edgeR() ? "none" : "translateX(-50%)",
                  whiteSpace: "nowrap",
                  color: t.now ? "var(--accent)" : t.i != null && hot() === t.i ? "var(--ink-value)" : "var(--ink-dim)",
                })}
              >
                {t.label}
              </span>
            );
          }}
        </For>
        <Show when={n() && any()}>
          <div
            data-chart-hit=""
            onMouseMove={move}
            onMouseLeave={leave}
            style={sx({ position: "absolute", left: `${gutter()}px`, right: 0, top: 0, bottom: 0, cursor: "default" })}
          />
        </Show>
        <Show when={ptr() && hotIn() != null}>
          <div
            style={sx({
              ...chartTip,
              top: "0px",
              minWidth: "150px",
              display: "flex",
              flexDirection: "column",
              gap: "3px",
              ...((gx() ?? 0) < w() / 2 ? { left: `${(gx() ?? 0) + 10}px` } : { right: `${w() - (gx() ?? 0) + 10}px` }),
            })}
          >
            <div style={sx({ display: "flex", alignItems: "center", gap: "8px", marginBottom: "2px" })}>
              <span style={sx({ color: "var(--ink-max)", fontWeight: 500 })}>{tipLab(hotIn() ?? 0)}</span>
              {hotIn() === cur() ? <span style={sx({ ...CAPS, color: "var(--accent)", marginLeft: "auto" })}>running</span> : null}
            </div>
            <For each={props.series.map((s, si) => ({ s, si })).reverse()}>
              {({ s }) => {
                const v = () => valueAt(s, hotIn());
                return (
                  <div style={sx({ display: "flex", alignItems: "center", gap: "8px", opacity: v() == null ? 0.5 : 1 })}>
                    <span
                      style={sx({
                        width: "10px",
                        height: "2px",
                        flexShrink: 0,
                        background: s.estimated ? DASH(seriesColour(s)) : seriesColour(s),
                      })}
                    />
                    <span style={sx({ color: "var(--ink-2)" })}>
                      {s.name}
                      {s.estimated ? " (est.)" : ""}
                    </span>
                    <span style={sx({ ...chartMono, marginLeft: "auto", paddingLeft: "14px", color: "var(--ink-value)" })}>
                      {v() == null ? "—" : props.format(v() as number)}
                    </span>
                  </div>
                );
              }}
            </For>
          </div>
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
                <LineSwatch colour={seriesColour(s)} dashed={s.estimated} dot={s.dots} />
                {s.name}
                {s.estimated ? <span style={sx({ ...CAPS, color: "var(--ink-dim)" })}>est.</span> : null}
              </span>
            )}
          </For>
          {props.referenceY != null && any() ? (
            <span style={sx({ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" })}>
              <span style={sx({ width: "12px", height: "1px", background: DASH("var(--ink-value)") })} />
              {props.referenceLabel}
            </span>
          ) : null}
          {cur() != null && any() ? (
            <span style={sx({ display: "flex", alignItems: "center", gap: "6px", fontSize: "var(--text-row)", color: "var(--ink-2)" })}>
              <span
                style={sx({ width: "6px", height: "6px", borderRadius: "50%", boxShadow: "inset 0 0 0 1.5px var(--ink-glyph)" })}
              />
              current window · provisional
            </span>
          ) : null}
        </div>
      </Show>
    </div>
  );
}

/** The legend's line sample: solid or dashed, with an optional dot. */
export function LineSwatch(props: { colour: string; dashed?: boolean; dot?: boolean }): JSX.Element {
  return (
    <span style={sx({ position: "relative", width: "14px", height: "8px", flexShrink: 0, display: "flex", alignItems: "center" })}>
      <span style={sx({ width: "14px", height: "2px", background: props.dashed ? DASH(props.colour) : props.colour })} />
      {props.dot ? (
        <span
          style={sx({
            position: "absolute",
            left: "4px",
            top: "1px",
            width: "6px",
            height: "6px",
            borderRadius: "50%",
            background: props.colour,
            boxShadow: "0 0 0 1px rgba(0,0,0,0.75)",
          })}
        />
      ) : null}
    </span>
  );
}
