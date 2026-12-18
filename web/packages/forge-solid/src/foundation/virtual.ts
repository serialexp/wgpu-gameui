// Windowed rendering for the long lists (docs/design/forge-web.md, "Performance").
//
// A list at 10 000 rows can't mount every row and stay within a frame, so ListView,
// Tree, Table, DragList and AssetGrid mount only the rows that intersect the viewport of
// their nearest scrolling ancestor (or the document), plus an overscan margin, between two
// spacers that keep the full height. Row geometry is a prefix-sum `offsets` array
// (offsets[i] = top of row i, offsets[count] = total), so variable but known heights
// (ListView's headers) cost nothing extra, and finding the window is a binary search.
//
// The components keep upstream's API: they don't take a height or own a scroll box (except
// ListView, which already owns a ScrollArea); whoever scrolls them is found at mount.

import { type Accessor, createMemo, createSignal, onCleanup, onMount } from "solid-js";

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
  /** Re-read the viewport (after a scroll the component made itself). */
  measure(): void;
  scrollToIndex(index: number): void;
}

/** The window of rows of `el` (the element holding the spacers and rows) the viewport shows. */
export function createVirtualWindow(opts: {
  el: () => HTMLElement | undefined;
  offsets: Accessor<ArrayLike<number>>;
  overscan?: number;
}): VirtualWindow {
  const overscan = opts.overscan ?? OVERSCAN;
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

  const count = () => opts.offsets().length - 1;
  const start = createMemo(() => (count() > 0 ? rowAt(opts.offsets(), view().top - overscan) : 0));
  const end = createMemo(() => (count() > 0 ? Math.min(count(), rowAt(opts.offsets(), view().bottom + overscan) + 1) : 0));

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

  const scrollToIndex = (index: number) => {
    const el = opts.el();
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

  return { start, end, measure, scrollToIndex };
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
