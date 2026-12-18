// Port of components/data/Table.jsx (Forge DS snapshot 1797569150-6948).
//
// Dense sortable table. Zebra at 1.8% white; selection fills accent with dark ink.
// columns = [{ id, label, align?, width? }]; rows = [{ id, ...cells }]; render(col,row,sel) optional.
//
// Deviation: virtualised (docs/design/forge-web.md, "Performance"). Body rows are as tall as their
// text, so the row height is measured from a mounted row (one height for all, as the DS's single-
// line cells give); only the rows in view of whatever scrolls the table are mounted. Rows carry
// table/row/cell roles with aria-rowcount and aria-rowindex.

import { createMemo, createSignal, For, Index, type JSX, mergeProps, type Ref } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow, uniformOffsets, type VirtualHandle } from "../foundation/virtual.ts";

export interface TableColumn {
  id: string;
  label: string;
  align?: "left" | "right" | "center";
  width?: string;
}

export interface TableRow {
  id: string;
  // Upstream's cell values are `any`.
  [k: string]: any;
}

/** Dense sortable table with zebra rows and accent selection. */
export interface TableProps {
  columns: TableColumn[];
  rows: TableRow[];
  sort?: string;
  onSort?: (id: string) => void;
  selected?: string;
  onSelect?: (id: string) => void;
  render?: (col: TableColumn, row: TableRow, selected: boolean) => JSX.Element;
  /** Controlled hovered row id — link to a chart's hover. */
  hovered?: string | null;
  onHover?: (id: string | null) => void;
  /** Receives `scrollToIndex` (index into `rows`). */
  ref?: Ref<VirtualHandle>;
}

/** Body row height before one has layout: 5px padding twice, a 15px line, the 1px rule. */
const ROW_FALLBACK = 26;

export function Table(rawProps: TableProps): JSX.Element {
  const props = mergeProps({ columns: [] as TableColumn[], rows: [] as TableRow[] }, rawProps);
  const [own, setOwn] = createSignal<string | null>(null);
  const hov = () => (props.hovered !== undefined ? props.hovered : own());
  const setHov = (id: string | null) => {
    if (props.hovered === undefined) setOwn(id);
    props.onHover?.(id);
  };
  const tpl = () =>
    props.columns.map((c, i) => c.width || (i === 0 ? "minmax(0, 1.6fr)" : "minmax(0, 1fr)")).join(" ");
  let body: HTMLDivElement | undefined;
  const rowH = createRowHeight(() => body, ROW_FALLBACK);
  const offsets = createMemo(() => uniformOffsets(props.rows.length, rowH()));
  const win = createVirtualWindow({ el: () => body, offsets });
  (props.ref as ((h: VirtualHandle) => void) | undefined)?.({ scrollToIndex: win.scrollToIndex });
  const slice = createMemo(() => props.rows.slice(win.start(), win.end()));
  return (
    <div
      role="table"
      aria-rowcount={props.rows.length + 1}
      style={sx({
        borderRadius: "var(--radius)",
        overflow: "hidden",
        border: "1px solid var(--edge-hard)",
        boxShadow: "inset 0 1px 3px rgba(0,0,0,0.45), 0 1px 0 rgba(255,255,255,0.06)",
        background: "rgba(0,0,0,0.3)",
      })}
    >
      <div
        role="row"
        aria-rowindex={1}
        style={sx({
          display: "grid",
          gridTemplateColumns: tpl(),
          background: "linear-gradient(180deg, rgba(255,255,255,0.09), rgba(255,255,255,0.025))",
          borderBottom: "1px solid var(--rule)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.14)",
        })}
      >
        <For each={props.columns}>
          {(c, i) => (
            <span
              role="columnheader"
              onClick={() => props.onSort?.(c.id)}
              style={sx({
                padding: "5px 9px",
                fontFamily: "var(--font-mono)",
                fontSize: "9px",
                letterSpacing: "0.12em",
                textTransform: "uppercase",
                color: props.sort === c.id ? "var(--ink-menu)" : "var(--ink-body-2)",
                cursor: props.onSort ? "pointer" : "default",
                textAlign: c.align || (i() === 0 ? "left" : "right"),
                textShadow: "0 -1px 0 rgba(0,0,0,0.6)",
              })}
            >
              {c.label}
              {props.sort === c.id ? " ▾" : ""}
            </span>
          )}
        </For>
      </div>
      <div ref={body}>
        <div style={{ height: `${offsets()[win.start()]}px` }} />
        <For each={slice()}>
          {(r, local) => {
            const ri = () => win.start() + local();
            const sel = () => props.selected === r.id;
            const h = () => hov() === r.id;
            return (
              <div
                data-vrow=""
                role="row"
                aria-rowindex={ri() + 2}
                aria-selected={sel()}
                onClick={() => props.onSelect?.(r.id)}
                onMouseEnter={() => setHov(r.id)}
                onMouseLeave={() => setHov(null)}
                style={sx({
                  display: "grid",
                  gridTemplateColumns: tpl(),
                  alignItems: "center",
                  cursor: "pointer",
                  userSelect: "none",
                  borderTop: "1px solid rgba(0,0,0,0.35)",
                  background: sel()
                    ? "var(--accent)"
                    : h()
                      ? "rgba(255,255,255,0.05)"
                      : ri() % 2
                        ? "rgba(255,255,255,0.018)"
                        : "transparent",
                  boxShadow: sel() ? "inset 0 1px 0 rgba(255,255,255,0.28)" : "none",
                })}
              >
                <Index each={props.columns}>
                  {(c, i) => (
                    <span
                      role="cell"
                      style={sx(
                        i === 0
                          ? {
                              padding: "5px 9px",
                              fontSize: "var(--text-menu)",
                              color: sel() ? "var(--ink-on-accent)" : "var(--ink-title)",
                              fontWeight: sel() ? 500 : 400,
                              overflow: "hidden",
                              textOverflow: "ellipsis",
                              whiteSpace: "nowrap",
                            }
                          : {
                              padding: "5px 9px",
                              fontFamily: "var(--font-mono)",
                              fontSize: "var(--text-dense)",
                              textAlign: c().align || "right",
                              color: sel() ? "var(--ink-on-accent)" : "var(--ink-chip)",
                            },
                      )}
                    >
                      {props.render ? props.render(c(), r, sel()) : r[c().id]}
                    </span>
                  )}
                </Index>
              </div>
            );
          }}
        </For>
        <div style={{ height: `${offsets()[props.rows.length] - offsets()[win.end()]}px` }} />
      </div>
    </div>
  );
}
