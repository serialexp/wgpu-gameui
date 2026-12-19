// Port of components/timeline/Timeline.jsx (Forge DS snapshot 1797569150-6948).
//
// Keyframe dope sheet for a bottom dock: transport · ruler with playhead, range and markers · one lane per track.
// tracks = [{ id, label, depth?, group?, color?, muted?, locked?, keys?: [{ t, interp?: "ease"|"linear"|"hold" }] }]
// Group rows summarise the keys of the deeper rows under them. Controlled tracks; frame/playing may be controlled or not.
// Markers: M adds one at the playhead and opens its name; drag a flag to move it (snaps to frames); click jumps there;
// double-click renames; Delete removes the selected one.
//
// Deviations (scale: a rig has thousands of tracks, a baked clip a key on every frame):
// - Track rows are windowed (foundation/virtual.ts) inside the scrolling box; rows are keyed by
//   track id, so an edit restyles the rows it touched instead of remounting every row.
// - A row mounts only the keys within the visible frames (plus OVERSCAN px each side), found by
//   binary search; below 1 px per frame, keys landing on the same pixel keep only the one upstream
//   would show on top (the last, or the last selected).
// - Marquee selection visits the rows under the marquee and, in each, the keys inside it by binary
//   search; upstream tests every key of every row on each mousemove.
// - Previous/next key bisect each track's sorted keys (upstream sorts every key time of every
//   track on each press); key drags take their bounds in one pass (upstream spreads every selected
//   key into Math.min, which overflows past ~100k keys). A drag repaints only the selected keys.
// - Key arrays that arrive out of order are sorted (a copy) for display; edits keep upstream's sorting.
// - Rows are reused while their track and keys are, and a group's summary keys are rebuilt only when
//   a child's keys changed, so an edit to one track costs that track, not the whole rig. A drop
//   applies the edit and the new selection in one batch.

import { batch, createEffect, createMemo, createSignal, For, Index, type JSX, mergeProps, on, onCleanup, onMount, Show, untrack } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { createVirtualWindow, OVERSCAN, uniformOffsets } from "../foundation/virtual.ts";
import { NumberField } from "../forms/NumberField.tsx";
import { Key } from "../keys/Key.tsx";
import { ringStyle, useFocusRing } from "../layout/focus.ts";

export interface TimelineKey {
  /** Frame. */
  t: number;
  /** Diamond = ease (default) · circle = linear · square = hold (draws a bar to the next key). */
  interp?: "ease" | "linear" | "hold";
}

export interface TimelineTrack {
  id: string;
  label: string;
  /** Indent level. Rows deeper than a group belong to it. */
  depth?: number;
  /** Collapsible header row. Without its own `keys` it shows a summary of its children's keys. */
  group?: boolean;
  /** 3px swatch beside the label, e.g. an axis tint. */
  color?: string;
  muted?: boolean;
  /** Keys can be selected but not moved, added or deleted. */
  locked?: boolean;
  keys?: TimelineKey[];
}

export interface TimelineMarker {
  t: number;
  label: string;
}

/** Keyframe dope sheet: transport bar · ruler with playhead, play range and markers · one lane per track. Scrub the ruler, drag keys (snaps to frames), marquee-select, double-click a lane to add a key, Ctrl/⌘+wheel to zoom. */
export interface TimelineProps {
  tracks: TimelineTrack[];
  /** Fires with the whole updated track list after a move, add, delete, mute or lock. */
  onChange?: (tracks: TimelineTrack[]) => void;
  /** Last frame. Default 240. */
  length?: number;
  fps?: number;
  /** Controlled playhead. Omit to let the timeline own it. */
  frame?: number;
  onFrame?: (frame: number) => void;
  playing?: boolean;
  onPlay?: (playing: boolean) => void;
  /** Play range [in, out]. Outside is shaded; playback loops inside it. */
  range?: [number, number];
  /** Makes the range ends draggable on the ruler. */
  onRange?: (range: [number, number]) => void;
  /** Initial loop toggle. Default true. */
  loop?: boolean;
  /** Named frames, drawn as amber flags with a dashed line through the lanes. */
  markers?: TimelineMarker[];
  /** Makes markers editable: M / "+ Marker" adds one at the playhead (name field opens), drag a flag to move, double-click to rename, Delete removes the selected one. Without it markers are read-only and a click just jumps there. */
  onMarkers?: (markers: TimelineMarker[]) => void;
  /** Px. Omit to fill the parent. */
  height?: number;
  headerWidth?: number;
  /** Initial pixels per frame (0.5–40). Default 6. */
  zoom?: number;
}

const ROW = 20;
const RULER = 24;
const LPAD = 10;
const STEPS = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000];
const LABEL_BG = "#13171a";
const LABEL_BG_GROUP = "#171b1f";
const pad = (n: number) => String(n).padStart(2, "0");
export const timecode = (f: number, fps: number): string => {
  const s = Math.floor(f / fps);
  return `${pad(Math.floor(s / 60))}:${pad(s % 60)}:${pad(f % fps)}`;
};
const kid = (tr: string, t: number) => `${tr}:${t}`;
const split = (s: string) => {
  const i = s.lastIndexOf(":");
  return { tr: s.slice(0, i), t: +s.slice(i + 1) };
};
const mono: SxStyle = { fontFamily: "var(--font-mono)" };

/** First index whose key frame is ≥ t (keys sorted by t). */
function lowerKey(keys: readonly TimelineKey[], t: number): number {
  let lo = 0;
  let hi = keys.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (keys[m].t < t) lo = m + 1;
    else hi = m;
  }
  return lo;
}
/** First index whose key frame is > t (keys sorted by t). */
function upperKey(keys: readonly TimelineKey[], t: number): number {
  let lo = 0;
  let hi = keys.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (keys[m].t <= t) lo = m + 1;
    else hi = m;
  }
  return lo;
}
const sortedKeys = (keys: TimelineKey[]): TimelineKey[] => {
  for (let i = 1; i < keys.length; i++) if (keys[i].t < keys[i - 1].t) return [...keys].sort((a, b) => a.t - b.t);
  return keys;
};
const sortedMemo = new WeakMap<TimelineKey[], TimelineKey[]>();
/** sortedKeys, remembered per key array. */
const sortedOf = (keys: TimelineKey[]): TimelineKey[] => {
  let s = sortedMemo.get(keys);
  if (!s) sortedMemo.set(keys, (s = sortedKeys(keys)));
  return s;
};
const sameIds = (a: readonly string[], b: readonly string[]) => a.length === b.length && a.every((x, i) => x === b[i]);
const sameRefs = <T,>(a: readonly T[], b: readonly T[]) => a.length === b.length && a.every((x, i) => x === b[i]);

/** A group's summary keys: built from its channels' key arrays the first time a reader asks. */
interface SummarySrc {
  srcs: (TimelineKey[] | undefined)[];
  keys?: TimelineKey[];
}
/** Where a row's keys come from: its track's own array, or its group's summary. */
type KeySrc = TimelineKey[] | SummarySrc;
const NO_KEYS: TimelineKey[] = [];

function summaryKeys(srcs: (TimelineKey[] | undefined)[]): TimelineKey[] {
  const ts = new Set<number>();
  for (const s of srcs) for (const k of s || NO_KEYS) ts.add(k.t);
  const sorted = Float64Array.from(ts).sort();
  const keys = new Array<TimelineKey>(sorted.length);
  for (let j = 0; j < sorted.length; j++) keys[j] = { t: sorted[j] };
  return keys;
}
const keysOf = (src: KeySrc): TimelineKey[] => (Array.isArray(src) ? sortedOf(src) : (src.keys ??= summaryKeys(src.srcs)));

interface Row {
  tr: TimelineTrack;
  id: string;
  d: number;
  /** Its keys sorted by frame; worked out on first read, so a rig's off-screen rows cost nothing. */
  readonly keys: TimelineKey[];
  src: KeySrc;
  kids: TimelineTrack[] | null;
  summary: boolean;
}

function makeRow(tr: TimelineTrack, d: number, src: KeySrc, kids: TimelineTrack[] | null, summary: boolean): Row {
  return {
    tr,
    id: tr.id,
    d,
    src,
    kids,
    summary,
    get keys() {
      return keysOf(this.src);
    },
  };
}

/**
 * One key's glyph by its interpolation, which is fixed for a key (read once): a square for hold,
 * a circle for linear, a diamond otherwise. The shape is template; only the selection-dependent
 * fill, border and glow are bindings.
 */
function KeyShape(props: { interp?: string; sel: boolean; dim?: boolean }): JSX.Element {
  const fill = () => (props.sel ? "var(--accent-tick)" : props.dim ? "var(--ink-caption)" : "var(--ink-cell)");
  const edge = () => (props.sel ? "1px solid var(--accent-latch-shade)" : "1px solid rgba(0,0,0,0.8)");
  const glow = () => (props.sel ? "0 0 6px var(--accent-glow)" : "inset 0 1px 0 rgba(255,255,255,0.35)");
  const interp = untrack(() => props.interp);
  if (interp === "hold")
    return (
      <span
        style={{ "box-sizing": "border-box", width: "7px", height: "7px", "border-radius": "1px", background: fill(), border: edge(), "box-shadow": glow() }}
      />
    );
  if (interp === "linear")
    return (
      <span
        style={{ "box-sizing": "border-box", width: "8px", height: "8px", "border-radius": "50%", background: fill(), border: edge(), "box-shadow": glow() }}
      />
    );
  return (
    <span
      style={{
        "box-sizing": "border-box",
        width: "7px",
        height: "7px",
        transform: "rotate(45deg)",
        "border-radius": "1px",
        background: fill(),
        border: edge(),
        "box-shadow": glow(),
      }}
    />
  );
}

function MarkerInput(props: { text: string; onText: (t: string) => void; onCommit: () => void; onCancel: () => void }): JSX.Element {
  let el!: HTMLInputElement;
  onMount(() => {
    el.focus();
    el.select();
  });
  const key = (e: KeyboardEvent) => {
    if (e.key === "Enter") props.onCommit();
    if (e.key === "Escape") props.onCancel();
    stopAtSurface(e);
  };
  return (
    <input
      ref={el}
      value={props.text}
      spellcheck={false}
      onInput={(e) => props.onText(e.currentTarget.value)}
      onBlur={() => props.onCommit()}
      onKeyDown={key}
      style={sx(
        {
          width: `${Math.max(6, props.text.length + 1)}ch`,
          height: "13px",
          padding: "0 3px",
          border: "1px solid var(--warn-rule)",
          borderRadius: "2px",
          outline: "none",
          background: "var(--well)",
          color: "var(--warn-banner-ink)",
        },
        mono,
        { fontSize: "8.5px" },
      )}
    />
  );
}

export function Timeline(rawProps: TimelineProps): JSX.Element {
  const props = mergeProps(
    { tracks: [] as TimelineTrack[], length: 240, fps: 24, loop: true, markers: [] as TimelineMarker[], headerWidth: 176, zoom: 6 },
    rawProps,
  );
  const [frameS, setFrameS] = createSignal(0);
  const frame = () => props.frame ?? frameS();
  const setFrame = (fIn: number) => {
    const f = Math.max(0, Math.min(props.length, Math.round(fIn)));
    setFrameS(f);
    props.onFrame?.(f);
  };
  const [playS, setPlayS] = createSignal(false);
  const playing = () => props.playing ?? playS();
  const setPlaying = (p: boolean) => {
    setPlayS(p);
    props.onPlay?.(p);
  };
  const [loop, setLoop] = createSignal(props.loop);
  const [ppf, setPpf] = createSignal(props.zoom);
  const [sel, setSel] = createSignal<Set<string>>(new Set());
  const [df, setDf] = createSignal(0);
  const [marq, setMarq] = createSignal<{ x0: number; y0: number; x1: number; y1: number } | null>(null);
  const [collapsed, setCollapsed] = createSignal<Record<string, boolean>>({});
  const [hov, setHov] = createSignal<string | null>(null);
  const [view, setView] = createSignal({ sl: 0, vw: 800 }, { equals: (a, b) => a.sl === b.sl && a.vw === b.vw });
  const [mSel, setMSel] = createSignal<number | null>(null);
  const [mDrag, setMDrag] = createSignal<{ i: number; t: number } | null>(null);
  const [mEdit, setMEdit] = createSignal<{ i: number; text: string } | null>(null);
  const [scrubbing, setScrubbing] = createSignal(false);
  const [ring, fp] = useFocusRing();
  let box!: HTMLDivElement;
  let content!: HTMLDivElement;
  let lane0!: HTMLDivElement;
  const [rowsEl, setRowsEl] = createSignal<HTMLDivElement>();
  let pendingScroll: number | null = null;
  // Memos: playback restarts on a range's values, not on each new range array a parent passes.
  const lo = createMemo(() => (props.range ? props.range[0] : 0));
  const hi = createMemo(() => (props.range ? props.range[1] : props.length));
  // Frame t is a cell [X(t), X(t+1)); keys sit at its centre Xc(t), grid lines on its edges.
  const W = () => LPAD * 2 + (props.length + 1) * ppf();
  const X = (t: number) => LPAD + t * ppf();
  const Xc = (t: number) => LPAD + (t + 0.5) * ppf();

  // A row is reused (same object) while its track, its keys and its group's children are; a group's
  // summary keys are rebuilt only when one of its children's key arrays changed. An edit therefore
  // touches the rows it edited, not every row of a rig. Neither a summary nor the sorted check of a
  // channel's keys is worked out until something reads the row's keys, which for a rig of 2 200
  // tracks is the forty or so rows in view, not all 1.3 M keys at mount.
  const rowCache = new Map<string, Row>();
  const summaryCache = new Map<string, SummarySrc>();
  const rows = createMemo(() => {
    const tracks = props.tracks;
    const c = collapsed();
    const out: Row[] = [];
    const seen = new Set<string>();
    let hideBelow = Infinity;
    tracks.forEach((tr, i) => {
      const d = tr.depth || 0;
      if (d > hideBelow) return;
      hideBelow = Infinity;
      let kids: TimelineTrack[] | null = null;
      let src: KeySrc = tr.keys || NO_KEYS;
      if (tr.group) {
        kids = [];
        for (let j = i + 1; j < tracks.length && (tracks[j].depth || 0) > d; j++) if (!tracks[j].group) kids.push(tracks[j]);
        if (!tr.keys) {
          const srcs = kids.map((k) => k.keys);
          const hit = summaryCache.get(tr.id);
          if (hit && sameRefs(hit.srcs, srcs)) src = hit;
          else {
            src = { srcs };
            summaryCache.set(tr.id, src);
          }
        }
      }
      const summary = !!tr.group && !tr.keys;
      const prev = rowCache.get(tr.id);
      const same =
        !!prev &&
        prev.tr === tr &&
        prev.d === d &&
        prev.src === src &&
        prev.summary === summary &&
        (prev.kids === kids || (!!prev.kids && !!kids && sameRefs(prev.kids, kids)));
      const row = same && prev ? prev : makeRow(tr, d, src, kids, summary);
      rowCache.set(tr.id, row);
      seen.add(tr.id);
      out.push(row);
      if (tr.group && c[tr.id]) hideBelow = d;
    });
    if (rowCache.size > seen.size) for (const k of rowCache.keys()) if (!seen.has(k)) rowCache.delete(k);
    if (summaryCache.size > seen.size) for (const k of summaryCache.keys()) if (!seen.has(k)) summaryCache.delete(k);
    return out;
  });
  const rowIds = createMemo(() => rows().map((r) => r.id), [], { equals: sameIds });
  const rowById = createMemo(() => {
    const m = new Map<string, { row: Row; i: number }>();
    rows().forEach((row, i) => m.set(row.id, { row, i }));
    return m;
  });
  // Equal by contents: every edit rebuilds props.tracks, and a fresh Set would rerun every reader.
  const locked = createMemo(() => new Set(props.tracks.filter((t) => t.locked).map((t) => t.id)), undefined, {
    equals: (a, b) => a.size === b.size && [...a].every((x) => b.has(x)),
  });
  const selCount = () => sel().size;
  const trackCount = createMemo(() => props.tracks.filter((t) => !t.group).length);

  // playback
  createEffect(
    on([playing, loop, lo, hi, () => props.fps], ([p, lp, l, h, fps]) => {
      if (!p) return;
      let raf = 0;
      let t0 = performance.now();
      let f0 = frame() >= h ? l : frame();
      const tick = (now: number) => {
        let f = f0 + Math.floor(((now - t0) / 1000) * fps);
        if (f > h) {
          if (lp) {
            t0 = now;
            f0 = l;
            f = l;
          } else {
            setFrame(h);
            setPlaying(false);
            return;
          }
        }
        if (f !== frame()) setFrame(f);
        raf = requestAnimationFrame(tick);
      };
      raf = requestAnimationFrame(tick);
      onCleanup(() => cancelAnimationFrame(raf));
    }),
  );

  // keep the playhead in view (when it moves, or once the box first has a width — a memo, so a
  // scroll, which changes the view, doesn't pull the playhead back into it)
  const hasView = createMemo(() => view().vw > 0);
  createEffect(
    on([frame, hasView], ([f]) => {
      const vw = box.clientWidth - props.headerWidth;
      if (vw <= 0) return;
      const x = X(f);
      const left = box.scrollLeft;
      const right = left + vw;
      if (x > right - 24) box.scrollLeft = Math.max(0, x - (playing() ? 40 : Math.max(40, vw - 60)));
      else if (x < left + 8) box.scrollLeft = Math.max(0, x - 40);
    }),
  );

  const measure = () => setView({ sl: box.scrollLeft, vw: box.clientWidth - props.headerWidth });
  createEffect(
    on(ppf, () => {
      if (pendingScroll != null) {
        box.scrollLeft = pendingScroll;
        pendingScroll = null;
      }
      measure();
    }),
  );
  onMount(() => {
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    ro?.observe(box);
    const w = (e: WheelEvent) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      e.preventDefault();
      zoomTo(ppf() * (e.deltaY < 0 ? 1.15 : 1 / 1.15), e.clientX);
    };
    box.addEventListener("wheel", w, { passive: false });
    onCleanup(() => {
      ro?.disconnect();
      box.removeEventListener("wheel", w);
    });
  });

  const frameAt = (e: MouseEvent) => (e.clientX - lane0.getBoundingClientRect().left - LPAD) / ppf();
  const zoomTo = (nextIn: number, anchorClientX?: number) => {
    const next = Math.max(0.5, Math.min(40, nextIn));
    const r = box.getBoundingClientRect();
    const ax = anchorClientX == null ? box.clientWidth / 2 + props.headerWidth / 2 : anchorClientX - r.left;
    const fa = (box.scrollLeft + ax - props.headerWidth - LPAD) / ppf();
    pendingScroll = Math.max(0, LPAD + fa * next - (ax - props.headerWidth));
    setPpf(next);
  };
  const fit = () => {
    const n = Math.max(0.5, Math.min(40, (box.clientWidth - props.headerWidth - LPAD * 2) / (hi() - lo() + 1)));
    pendingScroll = lo() * n;
    setPpf(n);
  };

  // editing
  const edit = (fn: (tr: TimelineTrack) => TimelineTrack) => {
    const lk = locked();
    props.onChange?.(props.tracks.map((tr) => (lk.has(tr.id) || !tr.keys ? tr : fn(tr))));
  };
  const commitMove = (ids: Set<string>, d: number) => {
    const lk = locked();
    const by = new Map<string, Set<number>>();
    for (const s of ids) {
      const k = split(s);
      if (lk.has(k.tr)) continue;
      let set = by.get(k.tr);
      if (!set) by.set(k.tr, (set = new Set()));
      set.add(k.t);
    }
    edit((tr) => {
      const ss = by.get(tr.id);
      if (!ss || !tr.keys) return tr;
      const moved = tr.keys.filter((k) => ss.has(k.t)).map((k) => ({ ...k, t: k.t + d }));
      const land = new Set(moved.map((k) => k.t));
      return { ...tr, keys: [...tr.keys.filter((k) => !ss.has(k.t) && !land.has(k.t)), ...moved].sort((a, b) => a.t - b.t) };
    });
    setSel(
      new Set(
        [...ids].map((s) => {
          const k = split(s);
          return lk.has(k.tr) ? s : kid(k.tr, k.t + d);
        }),
      ),
    );
  };
  const del = () => {
    if (!selCount()) return;
    const by = new Map<string, Set<number>>();
    for (const s of sel()) {
      const k = split(s);
      let set = by.get(k.tr);
      if (!set) by.set(k.tr, (set = new Set()));
      set.add(k.t);
    }
    const lk = locked();
    batch(() => {
      edit((tr) => {
        const set = by.get(tr.id);
        return set && tr.keys ? { ...tr, keys: tr.keys.filter((k) => !set.has(k.t)) } : tr;
      });
      setSel(new Set([...sel()].filter((s) => lk.has(split(s).tr))));
    });
  };
  const setTrack = (id: string, patch: Partial<TimelineTrack>) =>
    props.onChange?.(props.tracks.map((t) => (t.id === id ? { ...t, ...patch } : t)));

  const keyDown = (e: MouseEvent, row: Row, t: number) => {
    if (e.button !== 0) return;
    stopAtSurface(e);
    e.preventDefault();
    box.focus({ preventScroll: true });
    setMSel(null);
    const ids = row.summary
      ? (row.kids || []).filter((k) => (k.keys || []).some((x) => x.t === t)).map((k) => kid(k.id, t))
      : [kid(row.id, t)];
    const cur = sel();
    const allIn = ids.every((i) => cur.has(i));
    let next = cur;
    if (e.shiftKey || e.ctrlKey || e.metaKey) {
      next = new Set(cur);
      for (const i of ids) {
        if (allIn) next.delete(i);
        else next.add(i);
      }
    } else if (!allIn) next = new Set(ids);
    setSel(next);
    const lk = locked();
    let minT = Infinity;
    let maxT = -Infinity;
    for (const s of next) {
      const k = split(s);
      if (lk.has(k.tr)) continue;
      if (k.t < minT) minT = k.t;
      if (k.t > maxT) maxT = k.t;
    }
    if (minT === Infinity || (e.shiftKey && allIn)) return;
    const x0 = e.clientX;
    let d = 0;
    const move = (ev: MouseEvent) => {
      d = Math.max(-minT, Math.min(props.length - maxT, Math.round((ev.clientX - x0) / ppf())));
      setDf(d);
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      // One batch: the drag offset, the edit and the new selection land as one update, so each
      // moved key restyles once instead of snapping back, then moving, then re-selecting.
      batch(() => {
        setDf(0);
        if (d) commitMove(next, d);
      });
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };

  const laneDown = (e: MouseEvent) => {
    if (e.button !== 0) return;
    box.focus({ preventScroll: true });
    setMSel(null);
    const r = content.getBoundingClientRect();
    const add = e.shiftKey || e.ctrlKey || e.metaKey;
    const base = add ? new Set(sel()) : new Set<string>();
    const p0 = { x: e.clientX - r.left, y: e.clientY - r.top };
    const hit = (m: { x0: number; y0: number; x1: number; y1: number }) => {
      const x0 = Math.min(m.x0, m.x1);
      const x1 = Math.max(m.x0, m.x1);
      const y0 = Math.min(m.y0, m.y1);
      const y1 = Math.max(m.y0, m.y1);
      const out = new Set(base);
      const rs = rows();
      const hw = props.headerWidth;
      // Rows whose centre RULER + i·ROW + ROW/2 lies in [y0, y1].
      const iA = Math.max(0, Math.ceil((y0 - RULER - ROW / 2) / ROW));
      const iB = Math.min(rs.length - 1, Math.floor((y1 - RULER - ROW / 2) / ROW));
      for (let i = iA; i <= iB; i++) {
        const row = rs[i];
        const cy = RULER + i * ROW + ROW / 2;
        if (cy < y0 || cy > y1) continue;
        const keys = row.keys;
        // Keys whose centre hw + Xc(t) lies in [x0, x1]: bisect to the first, walk to the last.
        let lo2 = 0;
        let hi2 = keys.length;
        while (lo2 < hi2) {
          const mid = (lo2 + hi2) >> 1;
          if (hw + Xc(keys[mid].t) < x0) lo2 = mid + 1;
          else hi2 = mid;
        }
        if (row.summary) {
          // A summary key stands for its children's keys at that frame: take theirs in the span.
          if (lo2 >= keys.length || hw + Xc(keys[lo2].t) > x1) continue;
          for (const c of row.kids || []) {
            const ks = sortedOf(c.keys || []);
            for (let j = lowerKey(ks, keys[lo2].t); j < ks.length && hw + Xc(ks[j].t) <= x1; j++) out.add(kid(c.id, ks[j].t));
          }
          continue;
        }
        for (let j = lo2; j < keys.length; j++) {
          const kt = keys[j].t;
          if (hw + Xc(kt) > x1) break;
          out.add(kid(row.id, kt));
        }
      }
      return out;
    };
    let m: { x0: number; y0: number; x1: number; y1: number } | null = null;
    const move = (ev: MouseEvent) => {
      const r2 = content.getBoundingClientRect();
      m = { x0: p0.x, y0: p0.y, x1: ev.clientX - r2.left, y1: ev.clientY - r2.top };
      const mm = m;
      batch(() => {
        setMarq(mm);
        setSel(hit(mm));
      });
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      setMarq(null);
      if (!m) setSel(base);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };
  const laneDbl = (e: MouseEvent, row: Row) => {
    if (row.summary || row.tr.locked || !row.tr.keys) return;
    const t = Math.max(0, Math.min(props.length, Math.floor(frameAt(e))));
    if (!row.tr.keys.some((k) => k.t === t)) setTrack(row.id, { keys: [...row.tr.keys, { t }].sort((a, b) => a.t - b.t) });
    setSel(new Set([kid(row.id, t)]));
  };

  const rulerDown = (e: MouseEvent) => {
    if (e.button !== 0) return;
    e.preventDefault();
    box.focus({ preventScroll: true });
    setMSel(null);
    setScrubbing(true);
    setFrame(Math.floor(frameAt(e)));
    const move = (ev: MouseEvent) => setFrame(Math.floor(frameAt(ev)));
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      setScrubbing(false);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };
  const rangeDown = (e: MouseEvent, edge: 0 | 1) => {
    stopAtSurface(e);
    e.preventDefault();
    const move = (ev: MouseEvent) => {
      const f = Math.max(0, Math.min(props.length, Math.floor(frameAt(ev))));
      props.onRange?.(edge === 0 ? [Math.min(f, hi() - 1), hi()] : [lo(), Math.max(f, lo() + 1)]);
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };

  // Previous / next key over every track's keys: a bisection per track, nothing built or kept, so
  // an edit costs nothing here and a press costs O(tracks · log keys).
  const prevKey = () => {
    const f = frame();
    let best = -Infinity;
    for (const tr of props.tracks) {
      const ks = sortedOf(tr.keys || []);
      const i = lowerKey(ks, f);
      if (i > 0 && ks[i - 1].t > best) best = ks[i - 1].t;
    }
    setFrame(best > -Infinity ? best : lo());
  };
  const nextKey = () => {
    const f = frame();
    let best = Infinity;
    for (const tr of props.tracks) {
      const ks = sortedOf(tr.keys || []);
      const i = upperKey(ks, f);
      if (i < ks.length && ks[i].t < best) best = ks[i].t;
    }
    setFrame(best < Infinity ? best : hi());
  };
  const markerDown = (e: MouseEvent, i: number) => {
    if (e.button !== 0) return;
    stopAtSurface(e);
    e.preventDefault();
    box.focus({ preventScroll: true });
    setMSel(i);
    setSel(new Set<string>());
    const m = props.markers[i];
    const x0 = e.clientX;
    let t = m.t;
    let moved = false;
    const move = (ev: MouseEvent) => {
      if (!props.onMarkers) return;
      const d = Math.round((ev.clientX - x0) / ppf());
      if (d) moved = true;
      t = Math.max(0, Math.min(props.length, m.t + d));
      setMDrag({ i, t });
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      setMDrag(null);
      if (moved && t !== m.t) props.onMarkers?.(props.markers.map((x, j) => (j === i ? { ...x, t } : x)));
      else if (!moved) setFrame(m.t);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };
  const addMarker = () => {
    if (!props.onMarkers) return;
    const ms = props.markers;
    const at = ms.findIndex((m) => m.t === frame());
    if (at >= 0) {
      setMSel(at);
      setMEdit({ i: at, text: ms[at].label });
      return;
    }
    const label = `Marker ${ms.length + 1}`;
    props.onMarkers([...ms, { t: frame(), label }]);
    setMSel(ms.length);
    setMEdit({ i: ms.length, text: label });
    setSel(new Set<string>());
  };
  const commitName = () => {
    const me = mEdit();
    if (!me) return;
    const v = me.text.trim();
    if (v && props.onMarkers) props.onMarkers(props.markers.map((x, j) => (j === me.i ? { ...x, label: v } : x)));
    setMEdit(null);
    box?.focus({ preventScroll: true });
  };
  const delMarker = () => {
    const ms = mSel();
    props.onMarkers?.(props.markers.filter((_, j) => j !== ms));
    setMSel(null);
  };
  const onKey = (e: KeyboardEvent) => {
    const k = e.key;
    const step = e.shiftKey ? 10 : 1;
    if (k === "ArrowLeft") setFrame(frame() - step);
    else if (k === "ArrowRight") setFrame(frame() + step);
    else if (k === "Home") setFrame(lo());
    else if (k === "End") setFrame(hi());
    else if (k === ",") prevKey();
    else if (k === ".") nextKey();
    else if (k === " ") setPlaying(!playing());
    else if (k === "Delete" || k === "Backspace") {
      if (selCount()) del();
      else if (mSel() != null) delMarker();
    } else if (k === "Escape" && (selCount() || mSel() != null)) {
      setSel(new Set<string>());
      setMSel(null);
    } else if ((k === "m" || k === "M") && !e.ctrlKey && !e.metaKey && !e.altKey) addMarker();
    else if ((k === "a" || k === "A") && (e.ctrlKey || e.metaKey)) {
      const all = new Set<string>();
      for (const t of props.tracks) if (!t.group || t.keys) for (const x of t.keys || []) all.add(kid(t.id, x.t));
      setSel(all);
    } else if (k === "=" || k === "+") zoomTo(ppf() * 1.25);
    else if (k === "-") zoomTo(ppf() / 1.25);
    else return;
    e.preventDefault();
  };

  // ruler ticks for the visible window only
  const major = () => STEPS.find((s) => s * ppf() >= 56) || STEPS[STEPS.length - 1];
  const minor = () => STEPS.find((s) => major() % s === 0 && s * ppf() >= 7) || major();
  const fine = () => (ppf() >= 3 ? 1 : minor());
  const ticks = createMemo(() => {
    const v = view();
    const p = ppf();
    const fn = fine();
    const mj = major();
    const f0 = Math.max(0, Math.floor((v.sl - LPAD) / p / fn) * fn - mj);
    const f1 = Math.min(props.length, Math.ceil((v.sl + v.vw) / p) + mj);
    const out: number[] = [];
    for (let f = f0; f <= f1; f += fn) out.push(f);
    return out;
  });
  const grid = () => {
    const layer = (step: number, a: number) => ({
      img: `linear-gradient(90deg, rgba(255,255,255,${a}) 1px, transparent 1px)`,
      size: `${step * ppf()}px 100%`,
    });
    return [layer(major(), 0.085), layer(fine(), 0.035)].filter((_, i) => i === 0 || fine() !== major());
  };
  const isSel = (row: Row, t: number) =>
    row.summary ? (row.kids || []).some((c) => sel().has(kid(c.id, t))) : sel().has(kid(row.id, t));
  // Reads the drag offset only for a selected key, so a drag repaints the keys it moves, not every key.
  const shown = (row: Row, t: number) => (row.summary || locked().has(row.id) || !sel().has(kid(row.id, t)) ? t : t + df());
  // Current-frame column: a lit cell between its two edges; a solid line when cells are too thin to read as a column.
  const col = (): SxStyle =>
    ppf() >= 4
      ? {
          width: `${ppf() + 1}px`,
          boxSizing: "border-box",
          background: "var(--accent-ring)",
          borderLeft: "1px solid var(--accent-glow)",
          borderRight: "1px solid var(--accent-glow)",
        }
      : { width: `${Math.max(1, ppf())}px`, background: "var(--accent)", opacity: 0.8 };

  // Rows: windowed vertically; each keyed by track id.
  const offsets = createMemo(() => uniformOffsets(rowIds().length, ROW));
  const win = createVirtualWindow({ el: rowsEl, offsets });
  const mountedIds = createMemo(() => rowIds().slice(win.start(), win.end()), [], { equals: sameIds });
  /** Frames [a, b] whose keys a row mounts; null = all (no layout). */
  const frameWindow = createMemo(() => {
    const v = view();
    if (!(v.vw > 0)) return null;
    const p = ppf();
    const m = OVERSCAN / p;
    return { a: (v.sl - LPAD) / p - m - 1, b: (v.sl + v.vw - LPAD) / p + m };
  });

  const renderRow = (id: string) => {
    // rowById is rebuilt on every edit; compare by content so untouched rows (and every key in them) stay put.
    const entry = createMemo(
      (prev: { row: Row; i: number }) => rowById().get(id) ?? prev,
      rowById().get(id) as { row: Row; i: number },
      { equals: (a, b) => a.row === b.row && a.i === b.i },
    );
    const row = () => entry().row;
    const h = () => hov() === id;
    const dim = () => !!row().tr.muted;
    const visible = createMemo(
      () => {
        const keys = row().keys;
        const fw = frameWindow();
        if (!fw) return keys;
        const slice = keys.slice(lowerKey(keys, fw.a), lowerKey(keys, fw.b + 1e-9 + 1));
        if (ppf() >= 1) return slice;
        // Below 1 px per frame: one key per pixel, the one upstream draws on top.
        const out: TimelineKey[] = [];
        let bucket = Number.NaN;
        let pickSel = false;
        for (const k of slice) {
          const b = Math.round(Xc(k.t));
          const s = isSel(row(), k.t);
          if (b !== bucket) {
            out.push(k);
            bucket = b;
            pickSel = s;
          } else if (s || !pickSel) {
            out[out.length - 1] = k;
            pickSel = pickSel || s;
          }
        }
        return out;
      },
      [],
      { equals: sameRefs },
    );
    // A memo by value: a selection change elsewhere reruns it but not the bar's style.
    const span = createMemo(
      () => {
        const keys = row().keys;
        if (keys.length < 2) return null;
        const a = shown(row(), keys[0].t);
        const b = shown(row(), keys[keys.length - 1].t);
        return { l: Xc(a), w: (b - a) * ppf() };
      },
      undefined,
      { equals: (p, q) => p === q || (!!p && !!q && p.l === q.l && p.w === q.w) },
    );
    const flag = (p: "muted" | "locked", g: string, tip: string) => (
      <Show when={(h() || row().tr[p]) && props.onChange} fallback={<span style={sx({ width: "15px", flex: "none" })} />}>
        <Key
          tone={row().tr[p] ? "latch" : "ghost"}
          size={15}
          pad="0"
          width="15px"
          fontSize={8.5}
          mono
          travel={1}
          title={row().tr[p] ? (p === "muted" ? "Unmute track" : "Unlock track") : tip}
          onClick={() => setTrack(id, { [p]: !row().tr[p] })}
        >
          {g}
        </Key>
      </Show>
    );
    const toggle = () => setCollapsed({ ...collapsed(), [id]: !collapsed()[id] });
    return (
      <div
        data-vrow
        data-track={id}
        onMouseEnter={() => setHov(id)}
        onMouseLeave={() => setHov(null)}
        style={sx({ display: "flex", height: `${ROW}px`, boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.32)" })}
      >
        <div
          style={sx({
            position: "sticky",
            left: 0,
            zIndex: 2,
            flex: "none",
            width: `${props.headerWidth}px`,
            display: "flex",
            alignItems: "center",
            gap: "5px",
            padding: `0 4px 0 ${6 + row().d * 12}px`,
            boxSizing: "border-box",
            background: `${h() ? "linear-gradient(var(--row-hover), var(--row-hover)), " : ""}${row().tr.group ? LABEL_BG_GROUP : LABEL_BG}`,
            borderRight: "1px solid rgba(0,0,0,0.6)",
          })}
        >
          <Show when={row().tr.group} fallback={<span style={sx({ width: "9px", flex: "none" })} />}>
            <span
              onClick={toggle}
              style={sx({
                width: "9px",
                flex: "none",
                fontSize: "7px",
                color: "var(--ink-body-2)",
                cursor: "pointer",
                display: "inline-block",
                transform: collapsed()[id] ? "rotate(-90deg)" : "none",
              })}
            >
              ▾
            </span>
          </Show>
          <Show when={row().tr.color}>
            <span style={sx({ flex: "none", width: "3px", height: "11px", borderRadius: "1px", background: row().tr.color })} />
          </Show>
          <span
            style={sx({
              flex: 1,
              minWidth: 0,
              whiteSpace: "nowrap",
              overflow: "hidden",
              textOverflow: "ellipsis",
              fontSize: "11px",
              fontWeight: row().tr.group ? 600 : 400,
              color: dim() ? "var(--ink-disabled)" : row().tr.group ? "var(--ink-title)" : "var(--ink-row)",
              textShadow: "var(--carve)",
            })}
          >
            {row().tr.label}
          </span>
          {flag("muted", "M", "Mute track")}
          {flag("locked", "L", "Lock track")}
        </div>
        <div
          onMouseDown={laneDown}
          onDblClick={(e) => laneDbl(e, row())}
          style={sx({
            position: "relative",
            flex: "none",
            width: `${W()}px`,
            background: row().tr.group ? "rgba(255,255,255,0.025)" : entry().i % 2 ? "var(--row-zebra)" : "transparent",
          })}
        >
          <Show when={span()}>
            {(s) => (
              <span
                style={sx({
                  position: "absolute",
                  top: "50%",
                  left: `${s().l}px`,
                  width: `${s().w}px`,
                  height: "1px",
                  marginTop: "-0.5px",
                  background:
                    dim() || row().tr.locked
                      ? "rgba(255,255,255,0.08)"
                      : row().summary
                        ? "rgba(255,255,255,0.16)"
                        : "rgba(255,255,255,0.28)",
                })}
              />
            )}
          </Show>
          <For each={visible()}>
            {(k) => {
              const next = () => {
                if (k.interp !== "hold") return undefined;
                const keys = row().keys;
                let j = lowerKey(keys, k.t);
                while (j < keys.length && keys[j] !== k && keys[j].t === k.t) j++;
                return keys[j] === k ? keys[j + 1] : undefined;
              };
              const s = createMemo(() => isSel(row(), k.t));
              const at = () => (s() && !row().summary && !locked().has(row().id) ? k.t + df() : k.t);
              // A rig view mounts thousands of keys, so each is lean: the constant style is part of
              // the cloned template, each changing property is its own binding, and a key that
              // isn't a hold gets no hold bar at all (a key's interp is fixed; an edit makes a new key).
              const hold =
                k.interp === "hold" ? (
                  <Show when={next()}>
                    {(n) => (
                      <span
                        style={{
                          position: "absolute",
                          top: "50%",
                          "margin-top": "-1.5px",
                          height: "3px",
                          "border-radius": "1px",
                          left: `${Xc(at())}px`,
                          width: `${Math.max(0, (shown(row(), n().t) - at()) * ppf())}px`,
                          background: dim() || row().tr.locked ? "rgba(255,255,255,0.12)" : "rgba(255,255,255,0.36)",
                        }}
                      />
                    )}
                  </Show>
                ) : undefined;
              return (
                <>
                  {hold}
                  <span
                    data-key={k.t}
                    onMouseDown={(e) => keyDown(e, row(), k.t)}
                    title={`${row().tr.label} · ${k.t}${k.interp ? ` · ${k.interp}` : ""}`}
                    style={{
                      position: "absolute",
                      top: "0",
                      width: "12px",
                      height: `${ROW}px`,
                      display: "flex",
                      "align-items": "center",
                      "justify-content": "center",
                      left: `${Xc(at()) - 6}px`,
                      cursor: row().tr.locked ? "default" : "ew-resize",
                      opacity: dim() ? "0.45" : "1",
                      "z-index": s() ? "1" : "0",
                    }}
                  >
                    <Show when={row().summary} fallback={<KeyShape interp={k.interp} sel={s()} dim={row().tr.locked} />}>
                      <span
                        style={{
                          width: "5px",
                          height: "5px",
                          transform: "rotate(45deg)",
                          border: "1px solid rgba(0,0,0,0.75)",
                          background: s() ? "var(--accent-tick)" : "var(--ink-caption)",
                        }}
                      />
                    </Show>
                  </span>
                </>
              );
            }}
          </For>
        </div>
      </div>
    );
  };

  const markerT = (i: number) => {
    const md = mDrag();
    return md && md.i === i ? md.t : props.markers[i].t;
  };

  return (
    <div
      style={sx({
        display: "flex",
        flexDirection: "column",
        height: props.height ? `${props.height}px` : "100%",
        minHeight: 0,
        fontFamily: "var(--font-sans)",
      })}
    >
      <div
        style={sx({
          display: "flex",
          alignItems: "center",
          gap: "3px",
          padding: "4px 6px 4px 8px",
          flexShrink: 0,
          borderBottom: "1px solid rgba(0,0,0,0.5)",
          boxShadow: "var(--rule-hi)",
        })}
      >
        <Key tone="ghost" size={19} pad="0" title="First frame · Home" onClick={() => setFrame(lo())}>
          ⇤
        </Key>
        <Key tone="ghost" size={19} pad="0" title="Previous key · ," onClick={prevKey}>
          ◂
        </Key>
        <Key
          tone={playing() ? "latch" : "ghost"}
          size={19}
          pad="0"
          width="26px"
          title={playing() ? "Pause · Space" : "Play · Space"}
          onClick={() => setPlaying(!playing())}
        >
          {playing() ? "❚❚" : "▶"}
        </Key>
        <Key tone="ghost" size={19} pad="0" title="Next key · ." onClick={nextKey}>
          ▸
        </Key>
        <Key tone="ghost" size={19} pad="0" title="Last frame · End" onClick={() => setFrame(hi())}>
          ⇥
        </Key>
        <span style={sx({ display: "flex", alignItems: "center", gap: "7px", marginLeft: "8px" })}>
          <span style={sx({ width: "60px" })}>
            <NumberField value={frame()} min={0} max={props.length} step={1} precision={0} onChange={setFrame} />
          </span>
          <span style={sx(mono, { fontSize: "10px", color: "var(--ink-dim)" })}>/ {props.length}</span>
          <span style={sx(mono, { fontSize: "10px", color: "var(--ink-value)", marginLeft: "4px" })}>{timecode(frame(), props.fps)}</span>
          <span style={sx(mono, { fontSize: "9px", letterSpacing: "0.08em", color: "var(--ink-caption)" })}>{props.fps} FPS</span>
        </span>
        <span style={sx({ flex: 1 })} />
        <Show when={selCount()}>
          <span style={sx(mono, { fontSize: "9.5px", color: "var(--ink-muted)", marginRight: "6px" })}>
            {selCount()} {selCount() === 1 ? "key" : "keys"}
          </span>
        </Show>
        <Show when={props.onMarkers}>
          <Key tone="ghost" pad="0 7px" fontSize={10.5} title="Add marker at playhead · M" onClick={addMarker}>
            + Marker
          </Key>
        </Show>
        <Key
          tone={loop() ? "latch" : "ghost"}
          size={19}
          pad="0"
          title={loop() ? `Looping${props.range ? " in range" : ""}` : "Play once"}
          onClick={() => setLoop(!loop())}
        >
          ⟲
        </Key>
        <span style={sx({ width: "6px" })} />
        <Key tone="ghost" size={19} pad="0" title="Zoom out · −" onClick={() => zoomTo(ppf() / 1.25)}>
          −
        </Key>
        <Key tone="ghost" size={19} pad="0" title="Zoom in · =" onClick={() => zoomTo(ppf() * 1.25)}>
          +
        </Key>
        <Key tone="ghost" pad="0 7px" fontSize={10.5} title={props.range ? "Fit range" : "Fit all"} onClick={fit}>
          Fit
        </Key>
      </div>
      <div
        ref={box}
        tabIndex={0}
        role="application"
        aria-label="Timeline"
        onFocus={fp.onFocus}
        onBlur={fp.onBlur}
        onKeyDown={onKey}
        onScroll={measure}
        style={sx(
          { position: "relative", flex: 1, minHeight: 0, overflow: "auto", scrollbarWidth: "thin" },
          ringStyle(ring(), "inset"),
        )}
      >
        <div ref={content} style={sx({ position: "relative", width: `${props.headerWidth + W()}px`, minHeight: "100%" })}>
          <div
            style={sx({
              position: "sticky",
              top: 0,
              zIndex: 3,
              display: "flex",
              height: `${RULER}px`,
              background: "var(--surface-dock-header-opaque)",
              boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.6)",
            })}
          >
            <div
              style={sx(
                {
                  position: "sticky",
                  left: 0,
                  zIndex: 4,
                  flex: "none",
                  width: `${props.headerWidth}px`,
                  display: "flex",
                  alignItems: "center",
                  padding: "0 9px",
                  boxSizing: "border-box",
                  background: "var(--surface-dock-header-opaque)",
                  borderRight: "1px solid rgba(0,0,0,0.6)",
                },
                mono,
                { fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-glyph)" },
              )}
            >
              Tracks<span style={sx({ marginLeft: "6px", color: "var(--ink-caption)" })}>{trackCount()}</span>
            </div>
            <div
              ref={lane0}
              data-tl-ruler=""
              onMouseDown={rulerDown}
              style={sx({
                position: "relative",
                flex: "none",
                width: `${W()}px`,
                cursor: scrubbing() ? "ew-resize" : "pointer",
                userSelect: "none",
              })}
            >
              <Index each={ticks()}>
                {(f) => {
                  const M = () => f() % major() === 0;
                  return (
                    <span
                      data-tl-tick=""
                      style={sx({
                        position: "absolute",
                        left: `${X(f())}px`,
                        bottom: 0,
                        width: "1px",
                        height: M() ? "9px" : "4px",
                        background: M() ? "rgba(255,255,255,0.24)" : "rgba(255,255,255,0.11)",
                      })}
                    >
                      <Show when={M()}>
                        <span
                          style={sx({ position: "absolute", left: "4px", bottom: "8px" }, mono, {
                            fontSize: "9px",
                            color: f() >= lo() && f() <= hi() ? "var(--ink-muted)" : "var(--ink-disabled)",
                          })}
                        >
                          {f()}
                        </span>
                      </Show>
                    </span>
                  );
                }}
              </Index>
              <Index each={props.markers}>
                {(m, i) => {
                  const on = () => mSel() === i;
                  const editing = () => mEdit()?.i === i;
                  const down = (e: MouseEvent) => (editing() ? stopAtSurface(e) : markerDown(e, i));
                  const dbl = (e: MouseEvent) => {
                    stopAtSurface(e);
                    if (props.onMarkers) setMEdit({ i, text: m().label });
                  };
                  return (
                    <span
                      data-tl-marker=""
                      onMouseDown={down}
                      onDblClick={dbl}
                      title={`${m().label} · ${m().t}${props.onMarkers ? " — drag to move, double-click to rename" : ""}`}
                      style={sx({
                        position: "absolute",
                        left: `${Xc(markerT(i))}px`,
                        top: "1px",
                        zIndex: on() ? 3 : 2,
                        display: "flex",
                        alignItems: "center",
                        gap: "3px",
                        marginLeft: "-4px",
                        cursor: props.onMarkers ? (mDrag() ? "grabbing" : "grab") : "pointer",
                      })}
                    >
                      <span
                        style={sx({
                          flex: "none",
                          width: 0,
                          height: 0,
                          borderLeft: "4px solid transparent",
                          borderRight: "4px solid transparent",
                          borderTop: `6px solid ${on() ? "var(--warn-rule)" : "var(--warn-meta)"}`,
                          filter: on() ? "drop-shadow(0 0 3px var(--warn-soft))" : "none",
                        })}
                      />
                      <Show
                        when={editing()}
                        fallback={
                          <span
                            style={sx(mono, {
                              fontSize: "8.5px",
                              lineHeight: "12px",
                              whiteSpace: "nowrap",
                              padding: "0 3px",
                              borderRadius: "2px",
                              color: on() ? "var(--warn-banner-ink)" : "var(--warn-meta)",
                              background: on() ? "var(--warn-soft)" : "var(--surface-dock-header-opaque)",
                              userSelect: "none",
                            })}
                          >
                            {m().label}
                          </span>
                        }
                      >
                        <MarkerInput
                          text={mEdit()?.text ?? ""}
                          onText={(text) => setMEdit({ i, text })}
                          onCommit={commitName}
                          onCancel={() => {
                            setMEdit(null);
                            box.focus({ preventScroll: true });
                          }}
                        />
                      </Show>
                    </span>
                  );
                }}
              </Index>
              <Show when={props.range}>
                <span
                  style={sx({
                    position: "absolute",
                    left: `${X(lo())}px`,
                    width: `${(hi() - lo() + 1) * ppf()}px`,
                    bottom: 0,
                    height: "2px",
                    background: "var(--accent)",
                    opacity: 0.75,
                  })}
                />
                <For each={[0, 1] as const}>
                  {(i) => {
                    // Bracket at the exact cut: a 2px post on the frame edge with a lip pointing into the range.
                    const x = () => X(i ? hi() + 1 : lo());
                    const down = (e: MouseEvent) => rangeDown(e, i);
                    return (
                      <span
                        data-tl-range={i}
                        title={`${i ? `Range out · ${hi()}` : `Range in · ${lo()}`}${props.onRange ? " — drag to move" : ""}`}
                        onMouseDown={props.onRange ? down : undefined}
                        style={sx({
                          position: "absolute",
                          left: `${x() - 5}px`,
                          bottom: 0,
                          width: "10px",
                          height: "14px",
                          cursor: props.onRange ? "ew-resize" : "default",
                          zIndex: 1,
                        })}
                      >
                        <span
                          style={sx({
                            position: "absolute",
                            left: "4px",
                            bottom: 0,
                            width: "2px",
                            height: "14px",
                            background: "var(--accent)",
                            boxShadow: "0 0 3px var(--accent-glow)",
                          })}
                        />
                        <span
                          style={sx({
                            position: "absolute",
                            bottom: 0,
                            left: i ? "0px" : "4px",
                            width: "6px",
                            height: "4px",
                            background: "var(--accent)",
                            borderRadius: i ? "2px 0 0 0" : "0 2px 0 0",
                          })}
                        />
                      </span>
                    );
                  }}
                </For>
              </Show>
              <span style={sx({ position: "absolute", top: 0, bottom: 0, left: `${X(frame())}px` }, col(), { pointerEvents: "none" })} />
              <span
                data-tl-frame=""
                style={sx(
                  {
                    position: "absolute",
                    left: `${Xc(frame())}px`,
                    top: "3px",
                    transform: "translateX(-50%)",
                    zIndex: 1,
                    padding: "1px 4px",
                    borderRadius: "2px",
                    background: "var(--accent)",
                    color: "var(--surface-app)",
                  },
                  mono,
                  { fontSize: "9px", fontWeight: 600, lineHeight: "11px", boxShadow: "0 1px 3px rgba(0,0,0,0.6)", pointerEvents: "none" },
                )}
              >
                {frame()}
              </span>
            </div>
          </div>
          <div
            style={sx({
              position: "absolute",
              top: `${RULER}px`,
              bottom: 0,
              left: `${props.headerWidth}px`,
              width: `${W()}px`,
              pointerEvents: "none",
              backgroundImage: grid()
                .map((g) => g.img)
                .join(", "),
              backgroundSize: grid()
                .map((g) => g.size)
                .join(", "),
              backgroundPosition: grid()
                .map(() => `${LPAD}px 0`)
                .join(", "),
              backgroundRepeat: "repeat-x",
            })}
          />
          <div ref={setRowsEl}>
            <div style={sx({ height: `${offsets()[win.start()]}px` })} />
            <For each={mountedIds()}>{(id) => renderRow(id)}</For>
            <div style={sx({ height: `${offsets()[rowIds().length] - offsets()[win.end()]}px` })} />
          </div>
          <div
            style={sx({
              position: "absolute",
              top: `${RULER}px`,
              bottom: 0,
              left: `${props.headerWidth}px`,
              width: `${W()}px`,
              pointerEvents: "none",
            })}
          >
            <Show when={props.range}>
              <span style={sx({ position: "absolute", top: 0, bottom: 0, left: 0, width: `${X(lo())}px`, background: "rgba(0,0,0,0.32)" })} />
              <span
                style={sx({ position: "absolute", top: 0, bottom: 0, left: `${X(hi() + 1)}px`, right: 0, background: "rgba(0,0,0,0.32)" })}
              />
              <span
                style={sx({ position: "absolute", top: 0, bottom: 0, left: `${X(lo()) - 1}px`, width: "1px", background: "var(--accent-glow)", opacity: 0.55 })}
              />
              <span
                style={sx({ position: "absolute", top: 0, bottom: 0, left: `${X(hi() + 1)}px`, width: "1px", background: "var(--accent-glow)", opacity: 0.55 })}
              />
            </Show>
            <Index each={props.markers}>
              {(_, i) => (
                <span
                  style={sx({
                    position: "absolute",
                    top: 0,
                    bottom: 0,
                    left: `${Xc(markerT(i))}px`,
                    borderLeft: `1px dashed ${mSel() === i ? "var(--warn-rule)" : "var(--warn-soft)"}`,
                  })}
                />
              )}
            </Index>
            <span style={sx({ position: "absolute", top: 0, bottom: 0, left: `${X(frame())}px` }, col())} />
          </div>
          <Show when={rows().length === 0}>
            <div
              style={sx({
                position: "sticky",
                left: 0,
                width: "100%",
                maxWidth: `${view().vw + props.headerWidth}px`,
                height: "80px",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                color: "var(--ink-dim)",
                fontSize: "11px",
              })}
            >
              No tracks · select an object to see its keys
            </div>
          </Show>
          <Show when={marq()}>
            {(m) => (
              <span
                data-tl-marquee=""
                style={sx({
                  position: "absolute",
                  zIndex: 2,
                  left: `${Math.min(m().x0, m().x1)}px`,
                  top: `${Math.min(m().y0, m().y1)}px`,
                  width: `${Math.abs(m().x1 - m().x0)}px`,
                  height: `${Math.abs(m().y1 - m().y0)}px`,
                  border: "1px solid var(--accent)",
                  background: "var(--accent-ring)",
                  pointerEvents: "none",
                })}
              />
            )}
          </Show>
        </div>
      </div>
    </div>
  );
}
