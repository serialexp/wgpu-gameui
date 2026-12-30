// Port of components/timeline/Timeline.jsx (Forge DS snapshot 1797569150-6948).
//
// Keyframe dope sheet for a bottom dock: transport · ruler with playhead, range and markers · one lane per track.
// tracks = [{ id, label, depth?, group?, color?, muted?, locked?, keys?: [{ t, interp?: "ease"|"linear"|"hold" }] }]
// Group rows summarise the keys of the deeper rows under them. Controlled tracks; frame/playing may be controlled or not.
// Markers: M adds one at the playhead and opens its name; drag a flag to move it (snaps to frames); click jumps there;
// double-click renames; Delete removes the selected one.
//
// Deviations (scale: a rig has thousands of tracks, a baked clip a key on every frame):
// - The lanes are one canvas (lanes.ts), painted for the view plus a margin and repainted when a
//   scroll nears its edge; a press finds its key by bisection. Upstream mounts an element per key.
//   A press grabs the nearest key; upstream takes the last whose 12 px box covers the pointer, so
//   of keys 6 px apart it takes the one after the key pointed at.
// - With no element per key, the timeline itself has a keyboard path to them, which upstream lacks:
//   ↑ ↓ choose a track, `,` `.` then step through its keys, Enter selects, Alt+← → move the
//   selected keys, K adds one, and Alt+↑ ↓ close and open a group. A live region says what each did.
// - Track rows are windowed (foundation/virtual.ts) inside the scrolling box; rows are keyed by
//   track id, so an edit restyles the rows it touched instead of remounting every row.
// - Below 1 px per frame, of keys landing on the same pixel only the one upstream would show on top
//   is drawn (the last, or the last selected).
// - Marquee selection visits the rows under the marquee and, in each, the keys inside it by binary
//   search; upstream tests every key of every row on each mousemove.
// - Previous/next key bisect each track's sorted keys (upstream sorts every key time of every
//   track on each press); key drags take their bounds in one pass (upstream spreads every selected
//   key into Math.min, which overflows past ~100k keys).
// - Key arrays that arrive out of order are sorted (a copy) for display; edits keep upstream's sorting.
// - Rows are reused while their track and keys are, and a group's summary keys are rebuilt only when
//   a child's keys changed, so an edit to one track costs that track, not the whole rig. A drop
//   applies the edit and the new selection in one batch.
// - A key pressed on a track's M or L switch isn't also taken by the timeline (Space on one
//   started playback).

import {
  batch,
  createEffect,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  Index,
  type JSX,
  mergeProps,
  on,
  onCleanup,
  onMount,
  Show,
  untrack,
} from "solid-js";
import { resolveColour, watchTheme } from "../data/chartKit.ts";
import { NumberField } from "../forms/NumberField.tsx";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { createVirtualWindow, OVERSCAN, uniformOffsets } from "../foundation/virtual.ts";
import { Key } from "../keys/Key.tsx";
import { ringStyle, useFocusRing } from "../layout/focus.ts";
import { centreOf, createLanePainter, keyAt, type LanePainter, type LaneRow, LPAD, ROW } from "./lanes.ts";
import {
  type KeySel,
  type KeySrc,
  keyOn,
  keysAt,
  lowerKey,
  makeRow,
  NO_KEYS,
  NO_SEL,
  type Row,
  type SummarySrc,
  selFrom,
  selOf,
  selSize,
  sortedOf,
  type TimelineKey,
  type TimelineTrack,
  upperKey,
} from "./model.ts";

export type { TimelineKey, TimelineTrack } from "./model.ts";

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

const RULER = 24;
const STEPS = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000];
const LABEL_BG = "#13171a";
const LABEL_BG_GROUP = "#171b1f";
const pad = (n: number) => String(n).padStart(2, "0");
export const timecode = (f: number, fps: number): string => {
  const s = Math.floor(f / fps);
  return `${pad(Math.floor(s / 60))}:${pad(s % 60)}:${pad(f % fps)}`;
};
const mono: SxStyle = { fontFamily: "var(--font-mono)" };

const sameIds = (a: readonly string[], b: readonly string[]) => a.length === b.length && a.every((x, i) => x === b[i]);
const sameRefs = <T,>(a: readonly T[], b: readonly T[]) => a.length === b.length && a.every((x, i) => x === b[i]);
const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;

/** Read by a screen reader, not shown. */
const UNSEEN = sx({ position: "absolute", width: "1px", height: "1px", overflow: "hidden", clipPath: "inset(50%)", whiteSpace: "nowrap" });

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
  const [sel, setSel] = createSignal<KeySel>(NO_SEL);
  const [df, setDf] = createSignal(0);
  const [marq, setMarq] = createSignal<{ x0: number; y0: number; x1: number; y1: number } | null>(null);
  const [collapsed, setCollapsed] = createSignal<Record<string, boolean>>({});
  const [hov, setHov] = createSignal<string | null>(null);
  const [view, setView] = createSignal({ sl: 0, vw: 800 }, { equals: (a, b) => a.sl === b.sl && a.vw === b.vw });
  const [mSel, setMSel] = createSignal<number | null>(null);
  const [mDrag, setMDrag] = createSignal<{ i: number; t: number } | null>(null);
  const [mEdit, setMEdit] = createSignal<{ i: number; text: string } | null>(null);
  const [scrubbing, setScrubbing] = createSignal(false);
  /** The key under the pointer. */
  const [over, setOver] = createSignal<{ id: string; k: TimelineKey } | null>(null, {
    equals: (a, b) => a === b || (!!a && !!b && a.id === b.id && a.k === b.k),
  });
  /** The track the keyboard is on (↑ ↓), and the row it would start from: the one last pressed. */
  const [active, setActive] = createSignal<string | null>(null);
  let pressed: string | null = null;
  const [said, setSaid] = createSignal("");
  const helpId = createUniqueId();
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
  const Xc = (t: number) => centreOf(t, ppf());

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
  const selCount = createMemo(() => selSize(sel()));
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
  /** The first and last frame of the selected keys that can move; null when none can. */
  const movable = (s: KeySel) => {
    const lk = locked();
    let min = Infinity;
    let max = -Infinity;
    for (const [id, ts] of s) {
      if (lk.has(id)) continue;
      for (const t of ts) {
        if (t < min) min = t;
        if (t > max) max = t;
      }
    }
    return min === Infinity ? null : { min, max };
  };
  /** Moves the selected keys by `d` frames, over whatever stands there, and keeps them selected. */
  const commitMove = (s: KeySel, d: number) => {
    const lk = locked();
    edit((tr) => {
      const ts = s.get(tr.id);
      if (!ts || !tr.keys) return tr;
      const moved = tr.keys.filter((k) => ts.has(k.t)).map((k) => ({ ...k, t: k.t + d }));
      const land = new Set(moved.map((k) => k.t));
      return { ...tr, keys: [...tr.keys.filter((k) => !ts.has(k.t) && !land.has(k.t)), ...moved].sort((a, b) => a.t - b.t) };
    });
    setSel(new Map([...s].map(([id, ts]) => [id, lk.has(id) ? ts : new Set([...ts].map((t) => t + d))])));
  };
  const del = () => {
    const s = sel();
    const lk = locked();
    batch(() => {
      edit((tr) => {
        const ts = s.get(tr.id);
        return ts && tr.keys ? { ...tr, keys: tr.keys.filter((k) => !ts.has(k.t)) } : tr;
      });
      setSel(new Map([...s].filter(([id]) => lk.has(id))));
    });
  };
  /** Selects the row's key at `t`, or with `extend` adds it (takes it off when it was on). Returns whether it was selected. */
  const pick = (row: Row, t: number, extend: boolean): boolean => {
    const ids = keysAt(row, t);
    const cur = sel();
    const was = ids.every(([id, x]) => cur.get(id)?.has(x));
    if (extend || !was) {
      const next = selFrom(extend ? cur : NO_SEL);
      for (const [id, x] of ids) {
        if (extend && was) next.delete(id, x);
        else next.add(id, x);
      }
      setSel(next.done());
    }
    return was;
  };
  const setTrack = (id: string, patch: Partial<TimelineTrack>) =>
    props.onChange?.(props.tracks.map((t) => (t.id === id ? { ...t, ...patch } : t)));

  const keyDown = (e: MouseEvent, row: Row, t: number) => {
    stopAtSurface(e);
    e.preventDefault();
    box.focus({ preventScroll: true });
    setMSel(null);
    const was = pick(row, t, e.shiftKey || e.ctrlKey || e.metaKey);
    const next = sel();
    const ends = movable(next);
    if (!ends || (e.shiftKey && was)) return;
    const x0 = e.clientX;
    let d = 0;
    const move = (ev: MouseEvent) => {
      d = Math.max(-ends.min, Math.min(props.length - ends.max, Math.round((ev.clientX - x0) / ppf())));
      setDf(d);
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      // One batch: the drag offset, the edit and the new selection land as one update.
      batch(() => {
        setDf(0);
        if (d) commitMove(next, d);
      });
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };

  /** The key of `row` under the pointer. */
  const keyUnder = (e: MouseEvent, row: Row) =>
    keyAt(row.keys, e.clientX - lane0.getBoundingClientRect().left, ppf(), selOf(row, sel()));
  const laneDown = (e: MouseEvent, row: Row) => {
    if (e.button !== 0) return;
    setActive(null);
    pressed = row.id;
    const k = keyUnder(e, row);
    if (k) {
      keyDown(e, row, k.t);
      return;
    }
    box.focus({ preventScroll: true });
    setMSel(null);
    const r = content.getBoundingClientRect();
    const add = e.shiftKey || e.ctrlKey || e.metaKey;
    const base = add ? sel() : NO_SEL;
    const p0 = { x: e.clientX - r.left, y: e.clientY - r.top };
    const hit = (m: { x0: number; y0: number; x1: number; y1: number }) => {
      const x0 = Math.min(m.x0, m.x1);
      const x1 = Math.max(m.x0, m.x1);
      const y0 = Math.min(m.y0, m.y1);
      const y1 = Math.max(m.y0, m.y1);
      const out = selFrom(base);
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
            for (let j = lowerKey(ks, keys[lo2].t); j < ks.length && hw + Xc(ks[j].t) <= x1; j++) out.add(c.id, ks[j].t);
          }
          continue;
        }
        for (let j = lo2; j < keys.length; j++) {
          const kt = keys[j].t;
          if (hw + Xc(kt) > x1) break;
          out.add(row.id, kt);
        }
      }
      return out.done();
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
  /** Adds a key to the row at frame `t` unless one is there, and selects it. */
  const addKey = (row: Row, t: number) => {
    if (row.summary || row.tr.locked || !row.tr.keys) return false;
    if (!row.tr.keys.some((k) => k.t === t)) setTrack(row.id, { keys: [...row.tr.keys, { t }].sort((a, b) => a.t - b.t) });
    setSel(new Map([[row.id, new Set([t])]]));
    return true;
  };
  const laneDbl = (e: MouseEvent, row: Row) => addKey(row, Math.max(0, Math.min(props.length, Math.floor(frameAt(e)))));
  const laneMove = (e: MouseEvent, row: Row) => {
    const k = keyUnder(e, row);
    setOver(k ? { id: row.id, k } : null);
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

  // Previous / next key over every track's keys, or the active track's: a bisection per track,
  // nothing built or kept, so an edit costs nothing here and a press costs O(tracks · log keys).
  function* steppedKeys(): Generator<TimelineKey[]> {
    const row = activeRow()?.row;
    if (row) yield row.keys;
    else for (const tr of props.tracks) yield sortedOf(tr.keys || NO_KEYS);
  }
  const prevKey = () => {
    const f = frame();
    let best = -Infinity;
    for (const ks of steppedKeys()) {
      const i = lowerKey(ks, f);
      if (i > 0 && ks[i - 1].t > best) best = ks[i - 1].t;
    }
    setFrame(best > -Infinity ? best : lo());
  };
  const nextKey = () => {
    const f = frame();
    let best = Infinity;
    for (const ks of steppedKeys()) {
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
    setActive(null);
    setSel(NO_SEL);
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
    setSel(NO_SEL);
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
  // The keyboard's way to single keys: a track (↑ ↓) and the playhead name one cell.
  const activeRow = () => {
    const id = active();
    return id == null ? undefined : rowById().get(id);
  };
  /** What the cell under the keyboard holds, for the live region. */
  const cellText = () => {
    const at = activeRow();
    if (!at) return `Frame ${frame()}`;
    const k = keyOn(at.row.keys, frame());
    if (!k) return `Frame ${frame()}, no key`;
    const on = keysAt(at.row, k.t).every(([id, t]) => sel().get(id)?.has(t));
    return `Frame ${frame()}, ${at.row.summary ? "" : `${k.interp ?? "ease"} `}key${on ? ", selected" : ""}`;
  };
  const trackText = ({ row, i }: { row: Row; i: number }) =>
    [
      row.tr.label,
      ...(row.tr.group ? [collapsed()[row.id] ? "group, closed" : "group, open"] : []),
      ...(row.tr.muted ? ["muted"] : []),
      ...(row.tr.locked ? ["locked"] : []),
      `track ${i + 1} of ${rows().length}`,
      plural(row.keys.length, "key"),
      cellText(),
    ].join(", ");
  const stepTrack = (d: 1 | -1) => {
    const n = rows().length;
    if (!n) return;
    const from = rowById().get(active() ?? pressed ?? "")?.i;
    // The first press shows where the keyboard is; the next ones move it.
    const i = active() != null && from != null ? from + d : (from ?? Math.ceil(box.scrollTop / ROW));
    const row = rows()[Math.max(0, Math.min(n - 1, i))];
    setActive(row.id);
    const at = activeRow();
    if (!at) return;
    const top = at.i * ROW;
    const room = box.clientHeight - RULER;
    if (top < box.scrollTop) box.scrollTop = top;
    else if (top + ROW > box.scrollTop + room) box.scrollTop = top + ROW - room;
    setSaid(trackText(at));
  };
  const nudge = (d: number) => {
    const s = sel();
    const ends = movable(s);
    if (!ends) return;
    const by = Math.max(-ends.min, Math.min(props.length - ends.max, d));
    if (!by) return;
    const at = activeRow();
    // The playhead stays on the key it was on, so the next press moves the same one.
    const follow = !!at && keysAt(at.row, frame()).some(([id, t]) => s.get(id)?.has(t) && !locked().has(id));
    batch(() => {
      commitMove(s, by);
      if (follow) setFrame(frame() + by);
    });
    setSaid(`${plural(selCount(), "key")} moved ${by < 0 ? "back" : "on"} ${plural(Math.abs(by), "frame")}`);
  };
  const setOpen = (open: boolean) => {
    const at = activeRow();
    if (!at?.row.tr.group || !collapsed()[at.row.id] === open) return;
    setCollapsed({ ...collapsed(), [at.row.id]: !open });
    setSaid(trackText({ row: at.row, i: at.i }));
  };
  const pickCell = (extend: boolean) => {
    const at = activeRow();
    if (!at || !keyOn(at.row.keys, frame())) return;
    setMSel(null);
    pick(at.row, frame(), extend);
    setSaid(cellText());
  };
  const HELP =
    "Left and right move the playhead, comma and full stop step to the previous and next key. " +
    "Up and down choose a track, Enter selects its key at the playhead, Shift Enter adds to the selection, K adds a key. " +
    "Alt with left and right moves the selected keys, Alt with up and down closes and opens a group.";
  const onKey = (e: KeyboardEvent) => {
    if (e.defaultPrevented) return;
    const k = e.key;
    const step = e.shiftKey ? 10 : 1;
    const plain = !e.ctrlKey && !e.metaKey && !e.altKey;
    const move = (to: () => void) => {
      to();
      if (active() != null) setSaid(cellText());
    };
    if (e.altKey && (k === "ArrowLeft" || k === "ArrowRight")) nudge(k === "ArrowLeft" ? -step : step);
    else if (e.altKey && (k === "ArrowUp" || k === "ArrowDown")) setOpen(k === "ArrowDown");
    else if (k === "ArrowUp" || k === "ArrowDown") stepTrack(k === "ArrowUp" ? -1 : 1);
    else if (k === "ArrowLeft") move(() => setFrame(frame() - step));
    else if (k === "ArrowRight") move(() => setFrame(frame() + step));
    else if (k === "Home") move(() => setFrame(lo()));
    else if (k === "End") move(() => setFrame(hi()));
    else if (k === ",") move(prevKey);
    else if (k === ".") move(nextKey);
    else if (k === " ") setPlaying(!playing());
    else if (k === "Enter" && active() != null) pickCell(e.shiftKey || e.ctrlKey || e.metaKey);
    else if ((k === "k" || k === "K") && plain && active() != null) {
      const at = activeRow();
      if (at && addKey(at.row, frame())) setSaid(cellText());
    } else if (k === "Delete" || k === "Backspace") {
      if (selCount()) {
        const n = selCount();
        del();
        setSaid(`${plural(n - selCount(), "key")} deleted`);
      } else if (mSel() != null) delMarker();
    } else if (k === "Escape" && (selCount() || mSel() != null || active() != null)) {
      if (!selCount() && mSel() == null) setActive(null);
      setSel(NO_SEL);
      setMSel(null);
    } else if ((k === "m" || k === "M") && plain) addMarker();
    else if ((k === "a" || k === "A") && (e.ctrlKey || e.metaKey)) {
      setSel(new Map(props.tracks.filter((t) => t.keys?.length).map((t) => [t.id, new Set(t.keys?.map((x) => x.t))])));
      setSaid(`${plural(selCount(), "key")} selected`);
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
  // The lanes' canvas holds the view and a margin. Its edges fall on multiples of the margin, so
  // a scroll repaints only when it has used one up, and until then just moves the canvas along.
  let canvas!: HTMLCanvasElement;
  const region = createMemo(
    () => {
      const { sl, vw } = view();
      const { top, bottom } = win.view();
      const out = (v: number) => Math.max(0, Math.floor(v / OVERSCAN) - 1) * OVERSCAN;
      const beyond = (v: number, max: number) => Math.min(max, (Math.ceil(v / OVERSCAN) + 1) * OVERSCAN);
      return { x0: out(sl), y0: out(top), x1: beyond(sl + vw, W()), y1: beyond(bottom, rows().length * ROW) };
    },
    undefined,
    { equals: (a, b) => a.x0 === b.x0 && a.y0 === b.y0 && a.x1 === b.x1 && a.y1 === b.y1 },
  );
  let painter: LanePainter | undefined;
  const paint = () => {
    const r = region();
    const w = Math.max(0, r.x1 - r.x0);
    const h = Math.max(0, r.y1 - r.y0);
    const ctx = view().vw > 0 ? canvas.getContext("2d") : null;
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    painter ??= createLanePainter({
      key: resolveColour(box, "var(--ink-cell)"),
      quiet: resolveColour(box, "var(--ink-caption)"),
      selected: resolveColour(box, "var(--accent-tick)"),
      selectedEdge: resolveColour(box, "var(--accent-latch-shade)"),
      glow: resolveColour(box, "var(--accent-glow)"),
    });
    const cw = Math.round(w * dpr);
    const ch = Math.round(h * dpr);
    if (canvas.width !== cw) canvas.width = cw;
    if (canvas.height !== ch) canvas.height = ch;
    canvas.style.left = `${props.headerWidth + r.x0}px`;
    canvas.style.top = `${RULER + r.y0}px`;
    canvas.style.width = `${w}px`;
    canvas.style.height = `${h}px`;
    const s = sel();
    const lk = locked();
    const inRegion: LaneRow[] = rows()
      .slice(Math.floor(r.y0 / ROW), Math.ceil(r.y1 / ROW))
      .map((row, i) => ({ row, index: Math.floor(r.y0 / ROW) + i, sets: selOf(row, s), locked: lk.has(row.id) }));
    painter.paint(ctx, { ...r, ppf: ppf(), dpr, drag: df() }, inRegion);
  };
  // Once a frame, however many of the things it shows changed: scroll and pointer events come
  // before the frame's callbacks, so the picture is never a frame behind.
  let paintFrame = 0;
  const repaint = () => {
    paintFrame ||= requestAnimationFrame(() => {
      paintFrame = 0;
      untrack(paint);
    });
  };
  createEffect(on([region, rows, sel, locked, df, ppf], repaint));
  onMount(() => {
    const unwatch = watchTheme(box, () => {
      painter = undefined;
      repaint();
    });
    // A page zoom changes the pixel ratio without always resizing the timeline.
    window.addEventListener("resize", repaint);
    onCleanup(() => {
      unwatch();
      window.removeEventListener("resize", repaint);
      cancelAnimationFrame(paintFrame);
    });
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
    const hit = () => (over()?.id === id ? over()?.k : undefined);
    const flag = (p: "muted" | "locked", g: string, tip: string) => (
      <Show when={(h() || active() === id || row().tr[p]) && props.onChange} fallback={<span style={sx({ width: "15px", flex: "none" })} />}>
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
        onMouseLeave={() => {
          setHov(null);
          setOver(null);
        }}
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
            background: `${active() === id ? "linear-gradient(var(--accent-ring), var(--accent-ring)), " : h() ? "linear-gradient(var(--row-hover), var(--row-hover)), " : ""}${row().tr.group ? LABEL_BG_GROUP : LABEL_BG}`,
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
          data-tl-lane=""
          onMouseDown={(e) => laneDown(e, row())}
          onMouseMove={(e) => laneMove(e, row())}
          onDblClick={(e) => laneDbl(e, row())}
          title={hit() && `${row().tr.label} · ${hit()?.t}${hit()?.interp ? ` · ${hit()?.interp}` : ""}`}
          style={sx({
            position: "relative",
            flex: "none",
            width: `${W()}px`,
            cursor: hit() && !row().tr.locked ? "ew-resize" : undefined,
            background: row().tr.group ? "rgba(255,255,255,0.025)" : entry().i % 2 ? "var(--row-zebra)" : "transparent",
          })}
        />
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
        aria-describedby={helpId}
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
          <canvas ref={canvas} data-tl-lanes="" aria-hidden="true" style={sx({ position: "absolute", pointerEvents: "none" })} />
          <span id={helpId} style={UNSEEN}>
            {HELP}
          </span>
          <span aria-live="polite" style={UNSEEN}>
            {said()}
          </span>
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
            <Show when={activeRow()}>
              {(at) => (
                <span
                  data-tl-cell=""
                  style={sx({
                    position: "absolute",
                    boxSizing: "border-box",
                    left: `${Xc(frame()) - Math.max(14, ppf()) / 2}px`,
                    width: `${Math.max(14, ppf())}px`,
                    top: `${at().i * ROW + 2}px`,
                    height: `${ROW - 5}px`,
                    border: "1px solid var(--accent)",
                    borderRadius: "2px",
                  })}
                />
              )}
            </Show>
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
