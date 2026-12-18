// Port of components/data/AssetGrid.jsx (Forge DS snapshot 1797569150-6948).
//
// Thumbnail grid in a tall well. items = [{ id, label, icon, fill? }]. fill is sample content, not a token.
//
// Deviation: virtualised by grid row (docs/design/forge-web.md, "Performance"; an asset browser
// holds thousands). The column count is the one `repeat(auto-fill, minmax(min, 1fr))` gives for
// the measured width, the row height is read from a mounted tile, and only the grid rows in
// view of whatever scrolls the grid are mounted. Tiles carry list/listitem roles with
// aria-setsize/aria-posinset.

import { createMemo, createSignal, For, type JSX, mergeProps, onCleanup, onMount, type Ref } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow, uniformOffsets, type VirtualHandle } from "../foundation/virtual.ts";

export interface AssetItem {
  id: string;
  label: string;
  icon?: string;
  fill?: string;
}

/** Thumbnail grid in a tall well. */
export interface AssetGridProps {
  items: AssetItem[];
  selected?: string;
  onSelect?: (id: string) => void;
  min?: number;
  /** Receives `scrollToIndex` (index into `items`). */
  ref?: Ref<VirtualHandle>;
}

const GAP = 7;
const PAD = 8;

/** Columns `repeat(auto-fill, minmax(min, 1fr))` makes in `width` px of content (at least one). */
export function gridColumns(width: number, min: number): number {
  return Math.max(1, Math.floor((width + GAP) / (min + GAP)));
}

export function AssetGrid(rawProps: AssetGridProps): JSX.Element {
  const props = mergeProps({ items: [] as AssetItem[], min: 82 }, rawProps);
  const [hov, setHov] = createSignal<string | null>(null);
  const [width, setWidth] = createSignal(0);
  let inner: HTMLDivElement | undefined;
  onMount(() => {
    if (!inner) return;
    setWidth(inner.clientWidth);
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(() => inner && setWidth(inner.clientWidth));
    ro.observe(inner);
    onCleanup(() => ro.disconnect());
  });
  // Without layout (jsdom) assume four columns, as a 400px well would show.
  const cols = () => (width() > 0 ? gridColumns(width(), props.min) : 4);
  // A tile: 4px padding, a square of the column width, the 5px gap and a ~14px label.
  const tileH = createRowHeight(() => inner, props.min + 27);
  const rowCount = () => Math.ceil(props.items.length / cols());
  const offsets = createMemo(() => uniformOffsets(rowCount(), tileH() + GAP));
  const win = createVirtualWindow({ el: () => inner, offsets });
  (props.ref as ((h: VirtualHandle) => void) | undefined)?.({
    scrollToIndex: (i) => win.scrollToIndex(Math.floor(i / cols())),
  });
  const first = () => win.start() * cols();
  const slice = createMemo(() => props.items.slice(first(), win.end() * cols()));
  const after = () => Math.max(0, (rowCount() - win.end()) * (tileH() + GAP));
  return (
    <div
      role="list"
      style={sx({
        padding: `${PAD}px`,
        borderRadius: "var(--radius)",
        background: "var(--well-deep)",
        border: "1px solid var(--edge-hard)",
        boxShadow: "var(--well-inset-tall)",
      })}
    >
      <div ref={inner}>
        <div style={{ height: `${offsets()[win.start()]}px` }} />
        <div
          style={sx({
            display: "grid",
            gridTemplateColumns: `repeat(auto-fill, minmax(${props.min}px, 1fr))`,
            gap: `${GAP}px`,
          })}
        >
          <For each={slice()}>
            {(a, local) => {
              const sel = () => props.selected === a.id;
              const h = () => hov() === a.id;
              return (
                <span
                  data-vrow=""
                  role="listitem"
                  aria-setsize={props.items.length}
                  aria-posinset={first() + local() + 1}
                  onClick={() => props.onSelect?.(a.id)}
                  onMouseEnter={() => setHov(a.id)}
                  onMouseLeave={() => setHov(null)}
                  style={sx({
                    display: "flex",
                    flexDirection: "column",
                    gap: "5px",
                    padding: "4px",
                    borderRadius: "var(--radius)",
                    cursor: "pointer",
                    userSelect: "none",
                    background: sel() ? "var(--accent)" : h() ? "rgba(255,255,255,0.06)" : "transparent",
                    boxShadow: sel() ? "var(--row-select-inset)" : "none",
                  })}
                >
                  <span
                    style={sx({
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "center",
                      aspectRatio: "1 / 1",
                      borderRadius: "var(--radius)",
                      background: a.fill || "radial-gradient(circle at 30% 30%, #24505c, #0d1e26)",
                      border: "1px solid var(--edge-hard)",
                      boxShadow: "inset 0 1px 0 rgba(255,255,255,0.12), 0 1px 2px rgba(0,0,0,0.5)",
                    })}
                  >
                    <span style={sx({ fontSize: "18px", color: "rgba(255,255,255,0.55)" })}>{a.icon || "◧"}</span>
                  </span>
                  <span
                    style={sx({
                      fontSize: "10.5px",
                      textAlign: "center",
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                      color: sel() ? "var(--ink-on-accent)" : "var(--ink-row)",
                    })}
                  >
                    {a.label}
                  </span>
                </span>
              );
            }}
          </For>
        </div>
        <div style={{ height: `${after()}px` }} />
      </div>
    </div>
  );
}
