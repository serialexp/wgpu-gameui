// Windowed rendering for the long lists (docs/design/forge-web.md, "Performance").
//
// A list at 10 000 rows can't mount every row and stay within a frame, so ListView,
// Tree, Table, DragList and AssetGrid mount only the rows that intersect the viewport of
// their nearest scrolling ancestor (or the document), plus an overscan margin, between two
// spacers that keep the full height. Row geometry is a prefix-sum `offsets` array
// (offsets[i] = top of row i, offsets[count] = total), so variable but known heights
// (ListView's headers) cost nothing extra, and finding the window is a binary search. Rows whose
// height is only known once laid out take their offsets from `createMeasuredOffsets`.
//
// The components keep upstream's API: they don't take a height or own a scroll box (except
// ListView, which already owns a ScrollArea); whoever scrolls them is found at mount.

import {
  type Accessor,
  createMemo,
  createRenderEffect,
  createRoot,
  createSignal,
  getOwner,
  onCleanup,
  onMount,
  untrack,
} from "solid-js";

/** px mounted beyond each edge of the viewport. */
export const OVERSCAN = 240;
/** Viewport height assumed when nothing has layout (jsdom, a `display: none` subtree). */
export const NO_LAYOUT_VIEW = 600;

/** What a virtualised component hands its `ref`. */
export interface VirtualHandle {
  /** Scroll the least distance that shows row `index` (in the component's row order). */
  scrollToIndex(index: number): void;
}

/** The nearest ancestor that scrolls vertically, or null when the document does. */
export function scrollParent(el: Element): HTMLElement | null {
  for (let p = el.parentElement; p; p = p.parentElement) {
    const o = getComputedStyle(p).overflowY;
    if (o === "auto" || o === "scroll" || o === "overlay") return p;
  }
  return null;
}

/** The row containing `y` (clamped to 0..count-1; 0 when empty). */
export function rowAt(offsets: ArrayLike<number>, y: number): number {
  const count = offsets.length - 1;
  let lo = 0;
  let hi = count;
  while (lo < hi) {
    const m = (lo + hi) >> 1;
    if (offsets[m] > y) hi = m;
    else lo = m + 1;
  }
  return Math.max(0, Math.min(count - 1, lo - 1));
}

/** Offsets for `count` rows of one height. */
export function uniformOffsets(count: number, height: number): Float64Array {
  const o = new Float64Array(count + 1);
  for (let i = 1; i <= count; i++) o[i] = i * height;
  return o;
}

export interface VirtualWindow {
  /** First mounted row. */
  start: Accessor<number>;
  /** One past the last mounted row. */
  end: Accessor<number>;
  /** What the viewport shows, px from the first row's top. */
  view: Viewport["view"];
  /** Re-read the viewport (after a scroll the component made itself). */
  measure(): void;
  scrollToIndex(index: number): void;
}

export interface Viewport {
  /** What the scroller (or the document) shows of the element, px from the element's top. */
  view: Accessor<{ top: number; bottom: number }>;
  /** Re-read it (after a scroll the component made itself). */
  measure(): void;
  /** The scrolling ancestor found at mount; null when the document scrolls. */
  parent(): HTMLElement | null;
}

/** The part of `el` its nearest scrolling ancestor shows, kept current as either scrolls or resizes. */
export function createViewport(opts: { el: () => HTMLElement | undefined }): Viewport {
  const [view, setView] = createSignal({ top: 0, bottom: NO_LAYOUT_VIEW }, {
    equals: (a, b) => a.top === b.top && a.bottom === b.bottom,
  });
  let parent: HTMLElement | null = null;

  const measure = () => {
    const el = opts.el();
    if (!el) return;
    const er = el.getBoundingClientRect();
    let top: number;
    let height: number;
    if (parent) {
      const pr = parent.getBoundingClientRect();
      top = pr.top + parent.clientTop - er.top;
      height = parent.clientHeight;
    } else {
      top = -er.top;
      height = window.innerHeight;
    }
    if (!(height > 0)) {
      top = 0;
      height = NO_LAYOUT_VIEW;
    }
    setView({ top, bottom: top + height });
  };

  onMount(() => {
    const el = opts.el();
    if (!el) return;
    parent = scrollParent(el);
    const target: HTMLElement | Window = parent ?? window;
    target.addEventListener("scroll", measure, { passive: true });
    window.addEventListener("resize", measure);
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    ro?.observe(el);
    if (parent) ro?.observe(parent);
    measure();
    onCleanup(() => {
      target.removeEventListener("scroll", measure);
      window.removeEventListener("resize", measure);
      ro?.disconnect();
    });
  });

  return { view, measure, parent: () => parent };
}

/** The window of rows of `el` (the element holding the spacers and rows) the viewport shows. */
export function createVirtualWindow(opts: {
  el: () => HTMLElement | undefined;
  offsets: Accessor<ArrayLike<number>>;
  overscan?: number;
}): VirtualWindow {
  const overscan = opts.overscan ?? OVERSCAN;
  const { view, measure, parent: scroller } = createViewport(opts);

  const count = () => opts.offsets().length - 1;
  const start = createMemo(() => (count() > 0 ? rowAt(opts.offsets(), view().top - overscan) : 0));
  const end = createMemo(() => (count() > 0 ? Math.min(count(), rowAt(opts.offsets(), view().bottom + overscan) + 1) : 0));

  const scrollToIndex = (index: number) => {
    const el = opts.el();
    const parent = scroller();
    const off = opts.offsets();
    if (!el || index < 0 || index >= off.length - 1) return;
    const er = el.getBoundingClientRect();
    if (parent) {
      const pr = parent.getBoundingClientRect();
      const base = er.top - pr.top - parent.clientTop + parent.scrollTop;
      const top = base + off[index];
      const bottom = base + off[index + 1];
      if (top < parent.scrollTop) parent.scrollTop = top;
      else if (bottom > parent.scrollTop + parent.clientHeight) parent.scrollTop = bottom - parent.clientHeight;
    } else {
      const base = er.top + window.scrollY;
      const top = base + off[index];
      const bottom = base + off[index + 1];
      if (top < window.scrollY) window.scrollTo({ top });
      else if (bottom > window.scrollY + window.innerHeight) window.scrollTo({ top: bottom - window.innerHeight });
    }
    measure();
  };

  return { start, end, view, measure, scrollToIndex };
}

/** Heights only layout can tell, read while their element is mounted and kept after it is gone. */
export interface MeasuredHeights<K> {
  /** The height last measured for `key`; undefined before it was ever mounted. Tracks `version`. */
  get(key: K): number | undefined;
  /** Changes when heights do. */
  version: Accessor<number>;
  /** Measure `el` as `key` while it stays mounted; stop when its owner is disposed. */
  observe(el: HTMLElement, key: K): void;
  /** Drop the heights of keys that aren't mounted: what they were measured under (a width, a theme) changed. */
  forgetUnmounted(): void;
}

/**
 * One ResizeObserver reads the border box of every observed element, keyed by a stable `key`, so the
 * height survives the row scrolling away and a new list order.
 *
 * Measure an element that contains its children's margins (`display: flow-root`), or the margins
 * fall outside the measured height.
 */
export function createMeasuredHeights<K>(): MeasuredHeights<K> {
  const heights = new Map<K, number>();
  const els = new Map<Element, K>();
  const [version, setVersion] = createSignal(0);
  const record = (el: Element, h: number): boolean => {
    const key = els.get(el);
    if (key == null || !(h > 0) || heights.get(key) === h) return false;
    heights.set(key, h);
    return true;
  };
  // New heights move rows and mount others; doing that inside the observer's callback would
  // ask it to report the new rows in the same frame (the browser's "ResizeObserver loop"
  // error), so the heights update on the next frame, once per batch.
  let frame = 0;
  const ro =
    typeof ResizeObserver === "undefined"
      ? null
      : new ResizeObserver((entries) => {
          let changed = false;
          for (const e of entries) {
            const box = e.borderBoxSize?.[0];
            const h = box ? box.blockSize : e.target.getBoundingClientRect().height;
            changed = record(e.target, h) || changed;
          }
          if (changed && !frame)
            frame = requestAnimationFrame(() => {
              frame = 0;
              setVersion((v) => v + 1);
            });
        });
  onCleanup(() => {
    ro?.disconnect();
    if (frame) cancelAnimationFrame(frame);
  });
  return {
    version,
    get(key) {
      version();
      return heights.get(key);
    },
    observe(el, key) {
      els.set(el, key);
      ro?.observe(el);
      onCleanup(() => {
        els.delete(el);
        ro?.unobserve(el);
      });
    },
    forgetUnmounted() {
      const live = new Set(els.values());
      let changed = false;
      for (const k of heights.keys()) if (!live.has(k)) changed = heights.delete(k) || changed;
      if (changed) setVersion((v) => v + 1);
    },
  };
}

/** Offsets for rows of differing heights, each measured once it is mounted. */
export interface MeasuredOffsets {
  /** offsets[i] = top of row i; a row not yet measured counts its estimate. */
  offsets: Accessor<Float64Array>;
  /** Measure `el` as the row with `key` while it stays mounted; stop when its owner is disposed. */
  observe(el: HTMLElement, key: string): void;
}

/**
 * Row geometry for lists whose rows differ in height and can only be known by laying them out
 * (SettingsPanel: section headers, rows with and without descriptions, custom page bodies). A row
 * counts `estimate(i)` until it is mounted, then its measured height (`createMeasuredHeights`).
 * Recomputing the prefix sums is one pass over the keys per batch of measurements, not per row.
 */
export function createMeasuredOffsets(opts: {
  keys: Accessor<readonly string[]>;
  estimate: (index: number) => number;
}): MeasuredOffsets {
  const heights = createMeasuredHeights<string>();
  const offsets = createMemo(() => {
    heights.version();
    const keys = opts.keys();
    const o = new Float64Array(keys.length + 1);
    for (let i = 0; i < keys.length; i++) o[i + 1] = o[i] + (heights.get(keys[i]) ?? opts.estimate(i));
    return o;
  });
  return { offsets, observe: heights.observe };
}

/**
 * Mount one element per key into `parent`, in the order of `keys`, without ever moving a row that
 * stays. Solid's list diff may take an element out and put it back to reorder, and taking out the
 * focused element blurs it; a windowed list whose keys keep row order (every window does) only
 * ever needs rows removed and new ones inserted before their successor. A row keeping focus
 * while it is scrolled away (SettingsPanel) relies on this. `render` runs once per key, under the
 * caller's owner (so context reaches the rows), and its row is disposed when the key leaves.
 * `parent` must hold nothing else.
 */
export function createOrderedRows(opts: {
  parent: () => HTMLElement | undefined;
  keys: Accessor<readonly string[]>;
  render: (key: string) => Element;
}): void {
  const owner = getOwner();
  const live = new Map<string, { node: Element; dispose: () => void }>();
  createRenderEffect(() => {
    const keys = opts.keys();
    const parent = opts.parent();
    if (!parent) return;
    const want = new Set(keys);
    for (const [k, row] of live) {
      if (want.has(k)) continue;
      row.node.remove();
      row.dispose();
      live.delete(k);
    }
    let at: ChildNode | null = parent.firstChild;
    for (const k of keys) {
      let row = live.get(k);
      if (!row) {
        row = untrack(() => createRoot((dispose) => ({ node: opts.render(k), dispose }), owner ?? undefined));
        live.set(k, row);
      }
      // Rows that stay are already in order, so they are only stepped over; only a new row (or,
      // if the keys ever reorder, a moved one) is inserted.
      if (row.node === at) at = at.nextSibling;
      else parent.insertBefore(row.node, at);
    }
  });
  onCleanup(() => {
    for (const row of live.values()) row.dispose();
    live.clear();
  });
}

/**
 * A row height read from the rows themselves: the DS's fixed rows are CSS lengths
 * (`--h-list-row`, `--h-drag-row`) that density changes, and Table's rows are as tall as their
 * text. Watches `el` and re-reads the first `[data-vrow]` row (or the first match of `selector`, for
 * a second kind of row such as CommandPalette's group headers); `fallback` until one has layout.
 */
export function createRowHeight(
  el: () => HTMLElement | undefined,
  fallback: number,
  selector = "[data-vrow]",
): Accessor<number> {
  const [h, setH] = createSignal(fallback);
  const read = () => {
    const row = el()?.querySelector(selector);
    const hh = row ? row.getBoundingClientRect().height : 0;
    if (hh > 0 && Math.abs(hh - h()) > 0.01) setH(hh);
  };
  onMount(() => {
    const e = el();
    if (!e) return;
    read();
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(read);
    ro?.observe(e);
    const mo = new MutationObserver(read);
    mo.observe(e, { childList: true });
    onCleanup(() => {
      ro?.disconnect();
      mo.disconnect();
    });
  });
  return h;
}
