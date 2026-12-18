// Port of components/data/DragList.jsx (Forge DS snapshot 1797569150-6948).
//
// Reorderable list. Source dims in place, a 2px accent insertion line marks the landing slot,
// a ghost follows the pointer. items = [{ id, label, glyph? }]
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"), with the row height read from
// a mounted row (`--h-drag-row`, which upstream's slot maths hard-codes as 23). While a drag is
// held near an edge of whatever scrolls the list, that ancestor scrolls (faster nearer the edge)
// and the landing slot follows, so a row can travel the whole list. Rows carry list/listitem
// roles with aria-setsize/aria-posinset.

import { createMemo, createSignal, For, type JSX, mergeProps, onCleanup, type Ref } from "solid-js";
import { sx } from "../foundation/sx.ts";
import {
  createRowHeight,
  createVirtualWindow,
  scrollParent,
  uniformOffsets,
  type VirtualHandle,
} from "../foundation/virtual.ts";
import { Icon, renderGlyph } from "../keys/Icon.tsx";

export interface DragItem {
  id: string;
  label: string;
  glyph?: string;
}

/** Reorderable rows with accent insertion line and ghost. */
export interface DragListProps {
  items: DragItem[];
  onChange?: (items: DragItem[]) => void;
  /** Receives `scrollToIndex` (index into `items`). */
  ref?: Ref<VirtualHandle>;
}

const PAD = 3;
/** px from a viewport edge where a held drag starts scrolling, and the most it scrolls per frame. */
export const DRAG_EDGE = 28;
export const DRAG_SPEED = 14;

/** The slot (0..count) a pointer at `y` px below the list's top lands in. */
export function dropSlot(y: number, rowH: number, count: number): number {
  return Math.max(0, Math.min(count, Math.round((y - PAD) / rowH)));
}

/** Scroll step for a pointer `dist` px inside an edge band (negative = past the edge). */
export function edgeStep(dist: number): number {
  if (dist >= DRAG_EDGE) return 0;
  return Math.ceil((DRAG_SPEED * Math.min(DRAG_EDGE, DRAG_EDGE - dist)) / DRAG_EDGE);
}

/** `items` with `from` moved to slot `at` (a slot index before the move). */
export function moveTo<T>(items: readonly T[], from: number, at: number): T[] {
  const next = items.slice();
  const [m] = next.splice(from, 1);
  next.splice(at > from ? at - 1 : at, 0, m);
  return next;
}

export function DragList(rawProps: DragListProps): JSX.Element {
  const props = mergeProps({ items: [] as DragItem[] }, rawProps);
  let box: HTMLDivElement | undefined;
  let rows: HTMLDivElement | undefined;
  const [drag, setDrag] = createSignal<DragItem | null>(null);
  const [at, setAt] = createSignal<number | null>(null);
  const [ptr, setPtr] = createSignal({ x: 0, y: 0 });
  const rowH = createRowHeight(() => rows, 23);
  const offsets = createMemo(() => uniformOffsets(props.items.length, rowH()));
  const win = createVirtualWindow({ el: () => rows, offsets });
  (props.ref as ((h: VirtualHandle) => void) | undefined)?.({ scrollToIndex: win.scrollToIndex });
  const slice = createMemo(() => props.items.slice(win.start(), win.end()));

  let frame = 0;
  const place = () => {
    if (!box) return;
    const r = box.getBoundingClientRect();
    setAt(dropSlot(ptr().y - r.top, rowH(), props.items.length));
  };
  // Auto-scroll: each frame the pointer sits in an edge band, scroll the list's scroller and re-place.
  const tick = () => {
    frame = 0;
    if (!drag() || !box) return;
    const sp = scrollParent(box);
    const top = sp ? sp.getBoundingClientRect().top + sp.clientTop : 0;
    const bottom = sp ? top + sp.clientHeight : window.innerHeight;
    const y = ptr().y;
    const up = edgeStep(y - top);
    const down = edgeStep(bottom - y);
    const dy = down - up;
    if (dy) {
      if (sp) sp.scrollTop += dy;
      else window.scrollBy(0, dy);
      win.measure();
      place();
    }
    frame = requestAnimationFrame(tick);
  };
  const mv = (e: MouseEvent) => {
    setPtr({ x: e.clientX, y: e.clientY });
    place();
  };
  const up = () => {
    const d = drag();
    const a = at();
    stop();
    if (d && a != null) {
      const from = props.items.findIndex((i) => i.id === d.id);
      if (from >= 0) props.onChange?.(moveTo(props.items, from, a));
    }
  };
  const stop = () => {
    setDrag(null);
    setAt(null);
    window.removeEventListener("mousemove", mv);
    window.removeEventListener("mouseup", up);
    cancelAnimationFrame(frame);
    frame = 0;
  };
  const start = (it: DragItem, e: MouseEvent) => {
    e.preventDefault();
    setPtr({ x: e.clientX, y: e.clientY });
    setDrag(it);
    window.addEventListener("mousemove", mv);
    window.addEventListener("mouseup", up);
    frame = requestAnimationFrame(tick);
  };
  onCleanup(stop);

  return (
    <div
      ref={box}
      role="list"
      style={sx({
        position: "relative",
        borderRadius: "var(--radius)",
        background: "var(--well-deep)",
        border: "1px solid var(--edge-hard)",
        boxShadow: "var(--well-inset-tall)",
        padding: `${PAD}px 0`,
      })}
    >
      <div ref={rows}>
        <div style={{ height: `${offsets()[win.start()]}px` }} />
        <For each={slice()}>
          {(it, local) => (
            <div
              data-vrow=""
              role="listitem"
              aria-setsize={props.items.length}
              aria-posinset={win.start() + local() + 1}
              onMouseDown={(e) => start(it, e)}
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "7px",
                height: "var(--h-drag-row)",
                padding: "0 9px",
                cursor: "grab",
                userSelect: "none",
                opacity: drag()?.id === it.id ? 0.35 : 1,
              })}
            >
              <span style={sx({ fontSize: "10px", color: "var(--ink-disabled-glyph)" })}>
                <Icon name="dots-six-vertical" weight="bold" size={11} />
              </span>
              <span style={sx({ fontSize: "10px", color: "var(--ink-muted)" })}>{renderGlyph(it.glyph || "file")}</span>
              <span style={sx({ fontSize: "11.5px", color: "var(--ink-title)" })}>{it.label}</span>
            </div>
          )}
        </For>
        <div style={{ height: `${offsets()[props.items.length] - offsets()[win.end()]}px` }} />
      </div>
      {drag() && at() != null ? (
        <span
          data-drag-slot=""
          style={sx({
            position: "absolute",
            left: "4px",
            right: "4px",
            height: "2px",
            top: `${PAD + (at() ?? 0) * rowH() - 1}px`,
            background: "var(--accent-tick)",
            boxShadow: "0 0 7px oklch(0.74 0.11 var(--hue-accent) / 0.7)",
          })}
        />
      ) : null}
      {drag() ? (
        <span
          style={sx({
            position: "fixed",
            left: `${ptr().x + 12}px`,
            top: `${ptr().y + 10}px`,
            zIndex: "var(--z-drag)",
            pointerEvents: "none",
            padding: "3px 8px",
            borderRadius: "var(--radius)",
            fontSize: "11px",
            color: "var(--ink-value)",
            background: "rgba(31,36,41,0.92)",
            backdropFilter: "blur(12px)",
            border: "1px solid rgba(0,0,0,0.7)",
            boxShadow: "var(--shadow-ghost)",
          })}
        >
          {drag()?.label}
        </span>
      ) : null}
    </div>
  );
}
