// Port of components/profiler/FrameGraph.jsx (Forge DS snapshot 1797569150-6948).
//
// Tracy-style frame graph: one 4px bar per frame (1px gap), newest at the right, tone by budget (ok ≤ 1×, warn ≤ 2×, bad).
// Bars past `max` clip with a bright cap. Dashed refs at 1× and 2× budget. Wheel scrolls back through history; "Live" snaps to newest.
// `range` [a, b) in fractional frame indices = the span the timeline is showing → accent wash. Drag selects frames → onRangeChange.
//
// Deviations (scale; a live profiler appends a frame every frame to a history of any length):
// - The bars are one slot per visible column (<Index>), so a new frame restyles the slots in place
//   instead of moving every keyed bar.
// - The summary's p99 is a selection (quickselect) over the window or selection, O(n), not a sort;
//   avg, worst and the over-budget count are one pass. A selection of the whole history stays cheap.

import { createEffect, createMemo, createSignal, Index, type JSX, mergeProps, on, onCleanup, onMount, Show } from "solid-js";
import { chartMono, chartTip, useWidth } from "../data/chartKit.ts";
import { sx, type SxStyle } from "../foundation/sx.ts";
import { fmtMs, frameTone } from "./profKit.ts";

/** Tracy-style frame graph: one 4px bar per frame, newest right, toned by budget (ok ≤ 1×, warn ≤ 2×, bad). Dashed 1×/2× budget refs, clipped bars get a bright cap. Wheel scrolls history, "Live" snaps back. Drag selects a frame range. Summary row: avg, p99, worst, over-budget count for the selection (or the visible window). */
export interface FrameGraphProps {
  /** Frame durations in ms, oldest first. */
  frames: number[];
  /** Frame budget in ms. Default 1000/60. */
  budget?: number;
  /** Bar scale ceiling in ms; taller bars clip. Default 3 × budget. */
  max?: number;
  /** [a, b) in fractional frame indices — the span the linked ZoneTimeline is showing. Drawn as an accent wash; the graph scrolls to keep it visible. */
  range?: [number, number];
  /** Drag or click on bars: [first, last + 1). */
  onRangeChange?: (range: [number, number]) => void;
  /** Controlled hovered frame index. */
  hovered?: number | null;
  onHover?: (index: number | null) => void;
  /** Frame number of index 0, for labels. */
  firstId?: number;
  /** Plot height in px. Default 56. */
  height?: number;
  /** Stats row above the bars. Default true. */
  summary?: boolean;
}

const BAR = 4;
const GAP = 1;
const COL = BAR + GAP;
const caps: SxStyle = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-caption)",
  letterSpacing: "var(--track-caption)",
  textTransform: "uppercase",
};

export interface FrameStats {
  a: number;
  b: number;
  avg: number;
  p99: number;
  worst: number;
  over: number;
}

/** The k-th smallest of `s[0..n)` (reorders `s`). Hoare-partition quickselect, median-of-three pivot. */
function select(s: Float64Array, n: number, k: number): number {
  let lo = 0;
  let hi = n - 1;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    const a = s[lo];
    const b = s[mid];
    const c = s[hi];
    const pivot = a < b ? (b < c ? b : a < c ? c : a) : a < c ? a : b < c ? c : b;
    let i = lo;
    let j = hi;
    while (i <= j) {
      while (s[i] < pivot) i++;
      while (s[j] > pivot) j--;
      if (i <= j) {
        const t = s[i];
        s[i] = s[j];
        s[j] = t;
        i++;
        j--;
      }
    }
    if (k <= j) hi = j;
    else if (k >= i) lo = i;
    else return s[k];
  }
  return s[k];
}

let scratch = new Float64Array(0);

/** avg, p99 (upstream's index: ⌊n·0.99⌋ of the sorted durations), worst and the over-budget count of frames[a, b). */
export function frameStats(frames: readonly number[], a: number, b: number, budget: number): FrameStats | null {
  const n = b - a;
  if (n <= 0) return null;
  if (scratch.length < n) scratch = new Float64Array(Math.max(n, scratch.length * 2));
  let sum = 0;
  let worst = -Infinity;
  let over = 0;
  for (let i = 0; i < n; i++) {
    const v = frames[a + i];
    scratch[i] = v;
    sum += v;
    if (v > worst) worst = v;
    if (v > budget) over++;
  }
  const p99 = select(scratch, n, Math.min(n - 1, Math.floor(n * 0.99)));
  return { a, b, avg: sum / n, p99, worst, over };
}

export function FrameGraph(rawProps: FrameGraphProps): JSX.Element {
  const props = mergeProps({ frames: [] as number[], budget: 1000 / 60, firstId: 0, height: 56, summary: true }, rawProps);
  const [ref, w] = useWidth();
  let box!: HTMLDivElement;
  const [own, setOwn] = createSignal<number | null>(null);
  const [off, setOff] = createSignal(0);
  const [drag, setDrag] = createSignal<{ a: number; b: number } | null>(null);
  const hot = () => (props.hovered !== undefined ? props.hovered : own());
  const setHot = (i: number | null) => {
    const prev = hot();
    if (props.hovered === undefined) setOwn(i);
    if (props.onHover && i !== prev) props.onHover(i);
  };
  const n = () => props.frames.length;
  const cols = () => Math.max(1, Math.floor((w() + GAP) / COL));
  const o = () => Math.max(0, Math.min(off(), n() - cols()));
  const first = () => Math.max(0, n() - cols() - o());
  const last = () => Math.min(n(), first() + cols());
  const top = () => props.max || props.budget * 3;
  const py = (v: number) => Math.round(Math.min(1, v / top()) * props.height);
  const idxAt = (cx: number) => Math.max(first(), Math.min(last() - 1, first() + Math.floor(cx / COL)));

  // Memos, so the effect follows the range's values (upstream's deps), not each new range array:
  // a wheel scroll away from an unchanged range must stay put.
  const ra = createMemo(() => props.range?.[0]);
  const rb = createMemo(() => props.range?.[1]);
  createEffect(
    on([ra, rb, w, n], () => {
      const r = props.range;
      if (!r || !w()) return;
      const [a, b] = r;
      if (b <= first() || a >= last()) setOff(Math.max(0, n() - cols() - Math.max(0, Math.floor((a + b) / 2 - cols() / 2))));
    }),
  );
  onMount(() => {
    const wh = (e: WheelEvent) => {
      e.preventDefault();
      const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? -e.deltaX : e.deltaY;
      const lim = n() - cols();
      setOff((v) => Math.max(0, Math.min(lim, Math.max(0, Math.min(v, lim)) + Math.sign(d) * Math.max(1, Math.round(Math.abs(d) / 12)))));
    };
    box.addEventListener("wheel", wh, { passive: false });
    onCleanup(() => box.removeEventListener("wheel", wh));
  });
  const down = (e: MouseEvent) => {
    if (!n() || e.button !== 0) return;
    const r = box.getBoundingClientRect();
    const a = idxAt(e.clientX - r.left);
    setDrag({ a, b: a });
    const mv = (ev: MouseEvent) => {
      const b = idxAt(ev.clientX - r.left);
      setDrag({ a, b });
      setHot(b);
    };
    const up = (ev: MouseEvent) => {
      window.removeEventListener("mousemove", mv);
      window.removeEventListener("mouseup", up);
      const b = idxAt(ev.clientX - r.left);
      setDrag(null);
      props.onRangeChange?.([Math.min(a, b), Math.max(a, b) + 1]);
    };
    window.addEventListener("mousemove", mv);
    window.addEventListener("mouseup", up);
  };
  const move = (e: MouseEvent) => {
    if (!n()) return;
    const r = box.getBoundingClientRect();
    setHot(idxAt(e.clientX - r.left));
  };
  const leave = () => {
    if (!drag()) setHot(null);
  };
  const shown = (): [number, number] | undefined => {
    const d = drag();
    return d ? [Math.min(d.a, d.b), Math.max(d.a, d.b) + 1] : props.range;
  };
  const wash = () => {
    const s = shown();
    return s && w() ? { l: Math.max(0, (s[0] - first()) * COL), r: Math.min(cols() * COL - GAP, (s[1] - first()) * COL - GAP) } : null;
  };
  const isSel = () => !!(props.range && props.range[1] - props.range[0] >= 2);
  const stats = createMemo(() => {
    const r = props.range;
    const [a, b] =
      r && r[1] - r[0] >= 2 ? [Math.max(0, Math.floor(r[0])), Math.min(n(), Math.ceil(r[1]))] : [first(), last()];
    return frameStats(props.frames, a, b, props.budget);
  });
  const refs = () => [props.budget, props.budget * 2].filter((v) => v < top());
  const hx = () => {
    const h = hot();
    return h != null && h >= first() && h < last() ? (h - first()) * COL : null;
  };
  const bars = createMemo(() => props.frames.slice(first(), last()));
  const live = () => o() === 0;
  const hotFrame = () => props.frames[hot() as number];

  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "6px", minWidth: 0 })}>
      <Show when={props.summary && stats()}>
        {(s) => (
          <div style={sx({ display: "flex", alignItems: "baseline", gap: "14px", flexWrap: "wrap" }, chartMono, { color: "var(--ink-2)" })}>
            <span style={sx(caps, { color: "var(--ink-caption)" })}>
              {isSel() ? "Selection" : "Frames"} {props.firstId + s().a}–{props.firstId + s().b - 1}
            </span>
            <span>
              avg <span style={sx({ color: "var(--ink-value)" })}>{fmtMs(s().avg)}</span>
            </span>
            <span>
              p99 <span style={sx({ color: frameTone(s().p99, props.budget) })}>{fmtMs(s().p99)}</span>
            </span>
            <span>
              worst <span style={sx({ color: frameTone(s().worst, props.budget) })}>{fmtMs(s().worst)}</span>
            </span>
            <span>
              <Show when={s().over} fallback="all in budget">
                <span style={sx({ color: "var(--prof-frame-warn)" })}>{s().over} over budget</span>
              </Show>
            </span>
            <button
              type="button"
              onClick={() => setOff(0)}
              disabled={live()}
              style={sx(caps, {
                marginLeft: "auto",
                background: "none",
                border: 0,
                padding: 0,
                cursor: live() ? "default" : "pointer",
                display: "flex",
                alignItems: "center",
                gap: "5px",
                color: live() ? "var(--accent)" : "var(--ink-2)",
              })}
            >
              <span
                style={sx({
                  width: "5px",
                  height: "5px",
                  borderRadius: "50%",
                  background: live() ? "var(--accent)" : "var(--ink-dim)",
                  boxShadow: live() ? "0 0 5px var(--accent-glow)" : "none",
                })}
              />
              {live() ? "Live" : "Back to live"}
            </button>
          </div>
        )}
      </Show>
      <div
        ref={ref}
        style={sx({
          position: "relative",
          height: `${props.height}px`,
          background: "var(--prof-well)",
          borderRadius: "var(--radius)",
          boxShadow: "inset 0 1px 2px rgba(0,0,0,0.6), 0 0 0 1px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.04)",
          overflow: "hidden",
          userSelect: "none",
        })}
      >
        <Show when={wash() && (wash() as { l: number; r: number }).r > (wash() as { l: number; r: number }).l}>
          <span
            data-fg-wash=""
            style={sx({
              position: "absolute",
              top: 0,
              bottom: 0,
              left: `${wash()?.l}px`,
              width: `${(wash()?.r ?? 0) - (wash()?.l ?? 0)}px`,
              background: "var(--accent-wash)",
              boxShadow: "inset 1px 0 0 var(--accent), inset -1px 0 0 var(--accent)",
            })}
          />
        </Show>
        <Index each={bars()}>
          {(v, k) => {
            const i = () => first() + k;
            const clip = () => v() > top();
            const on = () => hot() === i();
            return (
              <span
                data-fg-bar=""
                style={sx({
                  position: "absolute",
                  left: `${k * COL}px`,
                  bottom: 0,
                  width: `${BAR}px`,
                  height: `${Math.max(1, py(v()))}px`,
                  background: frameTone(v(), props.budget),
                  opacity: on() ? 1 : 0.82,
                  boxShadow: clip() ? "inset 0 2px 0 rgba(255,255,255,0.85)" : on() ? "0 0 0 1px var(--ink-value)" : "none",
                })}
              />
            );
          }}
        </Index>
        <Index each={refs()}>
          {(v) => (
            <>
              <span
                style={sx({
                  position: "absolute",
                  left: 0,
                  right: 0,
                  bottom: `${py(v())}px`,
                  height: "1px",
                  background: "repeating-linear-gradient(90deg, rgba(255,255,255,0.32) 0 3px, transparent 3px 6px)",
                  pointerEvents: "none",
                })}
              />
              <span
                style={sx(chartMono, {
                  fontSize: "var(--text-caption)",
                  position: "absolute",
                  left: "4px",
                  bottom: `${py(v()) + 2}px`,
                  lineHeight: "10px",
                  color: "var(--ink-2)",
                  textShadow: "0 0 3px #000, 0 0 2px #000",
                  pointerEvents: "none",
                })}
              >
                {fmtMs(v())} · {Math.round(1000 / v())} fps
              </span>
            </>
          )}
        </Index>
        <Show when={hx() != null}>
          <span
            style={sx({
              position: "absolute",
              left: `${(hx() as number) + 1.5}px`,
              top: 0,
              bottom: 0,
              width: "1px",
              background: "rgba(255,255,255,0.14)",
              pointerEvents: "none",
            })}
          />
        </Show>
        <div
          ref={box}
          onMouseDown={down}
          onMouseMove={move}
          onMouseLeave={leave}
          style={sx({ position: "absolute", inset: 0, cursor: "col-resize" })}
        />
      </div>
      <Show when={hx() != null && !drag()}>
        <div style={sx({ position: "relative", height: 0 })}>
          <div
            data-fg-tip=""
            style={sx(
              chartTip,
              {
                top: `-${props.height + 6}px`,
                transform: "translateY(-100%)",
                display: "flex",
                flexDirection: "column",
                gap: "3px",
              },
              (hx() as number) < w() / 2 ? { left: `${hx()}px` } : { right: `${w() - (hx() as number) - BAR}px` },
            )}
          >
            <div style={sx({ display: "flex", gap: "10px" })}>
              <span style={sx({ color: "var(--ink-max)", fontWeight: 500 })}>Frame {props.firstId + (hot() as number)}</span>
              <span style={sx(chartMono, { marginLeft: "auto", color: frameTone(hotFrame(), props.budget) })}>{fmtMs(hotFrame())}</span>
            </div>
            <div style={sx(chartMono, { color: "var(--ink-2)" })}>
              {(1000 / hotFrame()).toFixed(1)} fps ·{" "}
              {hotFrame() > props.budget ? `+${fmtMs(hotFrame() - props.budget)} over` : `${fmtMs(props.budget - hotFrame())} headroom`}
            </div>
          </div>
        </div>
      </Show>
    </div>
  );
}
