// Port of components/data/Waffle.jsx (Forge DS snapshot 1797569150-6948).
//
// Proportional grid of cells (waffle chart). Each cell = total / cells units; segments are
// allotted by largest remainder so cell counts always sum exactly. Unfilled cells are sockets.
// Hovering a cell or legend row lights that segment everywhere; others dim.

import { createMemo, createSignal, For, Index, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

export interface WaffleSegment {
  id: string;
  label: string;
  value: number;
  color: string;
}

/** Cells per segment by largest remainder; the counts sum to the filled share of `cells` exactly. */
export function allot(segs: readonly WaffleSegment[], total: number, cells: number): number[] {
  const raw = segs.map((s) => (s.value / (total || 1)) * cells);
  const n = raw.map(Math.floor);
  let left =
    Math.min(cells, Math.round((segs.reduce((a, s) => a + s.value, 0) / (total || 1)) * cells)) -
    n.reduce((a, b) => a + b, 0);
  raw
    .map((r, i) => [r - n[i], i] as const)
    .sort((a, b) => b[0] - a[0])
    .forEach(([, i]) => {
      if (left > 0) {
        n[i]++;
        left--;
      }
    });
  return n;
}

/** Waffle chart (a.k.a. cell grid, square pie, usage grid): proportional grid of cells with a hover-linked legend. Budgets and composition — context window, disk, memory. */
export interface WaffleProps {
  /** color: any CSS colour — prefer oklch at L≈0.7 so cells sit together. */
  segments: WaffleSegment[];
  /** Capacity. Default: sum of values. When larger, the remainder shows as empty sockets + a "Free" legend row. */
  total?: number;
  /** Default 100 (each cell = 1%). */
  cells?: number;
  /** Default 10. */
  columns?: number;
  /** Cell px. Default 12. */
  cell?: number;
  /** Default 2. */
  gap?: number;
  /** Default true. */
  legend?: boolean;
  /** Legend value text, e.g. v => (v / 1000).toFixed(1) + "k". */
  format?: (v: number) => string;
  /** Controlled hovered segment id. */
  hovered?: string | null;
  onHover?: (id: string | null) => void;
}

const META = { fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)" } as const;

export function Waffle(rawProps: WaffleProps): JSX.Element {
  const props = mergeProps(
    { segments: [] as WaffleSegment[], cells: 100, columns: 10, cell: 12, gap: 2, legend: true },
    rawProps,
  );
  const [own, setOwn] = createSignal<string | null>(null);
  const hot = () => (props.hovered !== undefined ? props.hovered : own());
  const set = (id: string | null) => {
    setOwn(id);
    props.onHover?.(id);
  };
  const sum = createMemo(() => props.segments.reduce((a, s) => a + s.value, 0));
  const tot = () => (props.total != null ? props.total : sum());
  const map = createMemo(() => {
    const counts = allot(props.segments, tot(), props.cells);
    const m: WaffleSegment[] = [];
    props.segments.forEach((s, i) => {
      for (let k = 0; k < counts[i]; k++) m.push(s);
    });
    return m;
  });
  const fmt = (v: number) => (props.format ? props.format(v) : String(v));
  const cellIdx = createMemo(() => Array.from({ length: props.cells }, (_, i) => i));
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "10px" })}>
      <div
        onMouseLeave={() => set(null)}
        style={sx({
          display: "grid",
          gridTemplateColumns: `repeat(${props.columns}, ${props.cell}px)`,
          gap: `${props.gap}px`,
          alignSelf: "flex-start",
        })}
      >
        <Index each={cellIdx()}>
          {(i) => {
            const s = () => map()[i()];
            const dim = () => {
              const h = hot();
              const seg = s();
              return h != null && (!seg || seg.id !== h);
            };
            return (
              <span
                onMouseEnter={() => set(s()?.id ?? null)}
                title={s()?.label}
                style={sx({
                  width: `${props.cell}px`,
                  height: `${props.cell}px`,
                  boxSizing: "border-box",
                  borderRadius: "2px",
                  transition: "opacity 120ms ease-out",
                  opacity: dim() ? 0.3 : 1,
                  ...(s()
                    ? {
                        background: s()?.color,
                        border: "1px solid rgba(0,0,0,0.55)",
                        boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3)",
                      }
                    : {
                        background: "var(--socket-fill)",
                        border: "1px solid var(--socket-border)",
                        boxShadow: "var(--socket-inset)",
                      }),
                })}
              />
            );
          }}
        </Index>
      </div>
      {props.legend ? (
        <div onMouseLeave={() => set(null)} style={sx({ display: "flex", flexDirection: "column" })}>
          <For each={props.segments}>
            {(s) => {
              const on = () => hot() === s.id;
              return (
                <div
                  onMouseEnter={() => set(s.id)}
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    gap: "7px",
                    height: "20px",
                    padding: "0 6px",
                    borderRadius: "var(--radius)",
                    background: on() ? "var(--row-hover)" : "transparent",
                    opacity: hot() != null && !on() ? 0.55 : 1,
                  })}
                >
                  <span
                    style={sx({
                      width: "8px",
                      height: "8px",
                      flex: "none",
                      borderRadius: "2px",
                      background: s.color,
                      border: "1px solid rgba(0,0,0,0.55)",
                    })}
                  />
                  <span
                    style={sx({
                      flex: 1,
                      minWidth: 0,
                      fontSize: "var(--text-menu)",
                      color: on() ? "var(--ink-value)" : "var(--ink-title)",
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                    })}
                  >
                    {s.label}
                  </span>
                  <span style={sx({ ...META, color: "var(--ink-caption)" })}>{fmt(s.value)}</span>
                  <span style={sx({ ...META, width: "34px", textAlign: "right", color: "var(--ink-dim)" })}>
                    {Math.round((s.value / (tot() || 1)) * 100)}%
                  </span>
                </div>
              );
            }}
          </For>
          {tot() > sum() ? (
            <div style={sx({ display: "flex", alignItems: "center", gap: "7px", height: "20px", padding: "0 6px" })}>
              <span
                style={sx({
                  width: "8px",
                  height: "8px",
                  flex: "none",
                  boxSizing: "border-box",
                  borderRadius: "2px",
                  background: "var(--socket-fill)",
                  border: "1px solid var(--socket-border)",
                })}
              />
              <span style={sx({ flex: 1, fontSize: "var(--text-menu)", color: "var(--ink-dim)" })}>Free</span>
              <span style={sx({ ...META, color: "var(--ink-dim)" })}>{fmt(tot() - sum())}</span>
              <span style={sx({ ...META, width: "34px", textAlign: "right", color: "var(--ink-dim)" })}>
                {Math.round(((tot() - sum()) / (tot() || 1)) * 100)}%
              </span>
            </div>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
