// Timeline's data without its view: tracks, their sorted keys, the rows a track list makes, and
// which keys are selected.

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

/** First index whose key frame is ≥ t (keys sorted by t). */
export function lowerKey(keys: readonly TimelineKey[], t: number): number {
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
export function upperKey(keys: readonly TimelineKey[], t: number): number {
  let lo = 0;
  let hi = keys.length;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (keys[m].t <= t) lo = m + 1;
    else hi = m;
  }
  return lo;
}

/** The key at frame `t` (keys sorted by t). */
export function keyOn(keys: readonly TimelineKey[], t: number): TimelineKey | undefined {
  const k = keys[lowerKey(keys, t)];
  return k?.t === t ? k : undefined;
}

const sortedKeys = (keys: TimelineKey[]): TimelineKey[] => {
  for (let i = 1; i < keys.length; i++) if (keys[i].t < keys[i - 1].t) return [...keys].sort((a, b) => a.t - b.t);
  return keys;
};
const sortedMemo = new WeakMap<TimelineKey[], TimelineKey[]>();
/** The keys by frame: the array itself when it is in order, else a sorted copy. Remembered per array. */
export const sortedOf = (keys: TimelineKey[]): TimelineKey[] => {
  let s = sortedMemo.get(keys);
  if (!s) sortedMemo.set(keys, (s = sortedKeys(keys)));
  return s;
};

/** A group's summary keys: built from its channels' key arrays the first time a reader asks. */
export interface SummarySrc {
  srcs: (TimelineKey[] | undefined)[];
  keys?: TimelineKey[];
}
/** Where a row's keys come from: its track's own array, or its group's summary. */
export type KeySrc = TimelineKey[] | SummarySrc;
export const NO_KEYS: TimelineKey[] = [];

function summaryKeys(srcs: (TimelineKey[] | undefined)[]): TimelineKey[] {
  const ts = new Set<number>();
  for (const s of srcs) for (const k of s || NO_KEYS) ts.add(k.t);
  const sorted = Float64Array.from(ts).sort();
  const keys = new Array<TimelineKey>(sorted.length);
  for (let j = 0; j < sorted.length; j++) keys[j] = { t: sorted[j] };
  return keys;
}
const keysOf = (src: KeySrc): TimelineKey[] => (Array.isArray(src) ? sortedOf(src) : (src.keys ??= summaryKeys(src.srcs)));

export interface Row {
  tr: TimelineTrack;
  id: string;
  d: number;
  /** Its keys sorted by frame; worked out on first read, so a rig's off-screen rows cost nothing. */
  readonly keys: TimelineKey[];
  src: KeySrc;
  kids: TimelineTrack[] | null;
  summary: boolean;
}

export function makeRow(tr: TimelineTrack, d: number, src: KeySrc, kids: TimelineTrack[] | null, summary: boolean): Row {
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

/** The selected keys: track id → the frames selected in it. A track with none has no entry. */
export type KeySel = ReadonlyMap<string, ReadonlySet<number>>;
export const NO_SEL: KeySel = new Map();

export function selSize(sel: KeySel): number {
  let n = 0;
  for (const s of sel.values()) n += s.size;
  return n;
}

/** A selection changed from `base` without touching it: a track's set is copied when first written. */
export function selFrom(base: KeySel = NO_SEL) {
  const out = new Map(base);
  const own = new Set<string>();
  const of = (id: string): Set<number> => {
    let s = out.get(id) as Set<number> | undefined;
    if (!s || !own.has(id)) {
      s = new Set(s);
      out.set(id, s);
      own.add(id);
    }
    return s;
  };
  return {
    add(id: string, t: number) {
      of(id).add(t);
    },
    delete(id: string, t: number) {
      const s = of(id);
      s.delete(t);
      if (!s.size) out.delete(id);
    },
    done: (): KeySel => out,
  };
}

/** The selected frames a row shows: its own track's, or for a summary each of its children's. */
export function selOf(row: Row, sel: KeySel): ReadonlySet<number>[] {
  if (!sel.size) return [];
  const out: ReadonlySet<number>[] = [];
  for (const { id } of row.summary ? (row.kids ?? []) : [row.tr]) {
    const s = sel.get(id);
    if (s) out.push(s);
  }
  return out;
}

export function inSel(sets: readonly ReadonlySet<number>[], t: number): boolean {
  for (const s of sets) if (s.has(t)) return true;
  return false;
}

/** The keys a row's key at `t` stands for: itself, or for a summary its children's at that frame. */
export function keysAt(row: Row, t: number): [string, number][] {
  if (!row.summary) return [[row.id, t]];
  return (row.kids ?? []).filter((k) => keyOn(sortedOf(k.keys ?? NO_KEYS), t)).map((k) => [k.id, t]);
}
