// Port of components/graph/NodeSearch.jsx (Forge DS snapshot 1797569150-6948).
//
// Add-node popup at a canvas point. With `from` (a wire dropped on empty canvas) it lists only nodes
// with a compatible port on the far side, and names the port the wire will land on. Short lists
// (≤ threshold) show whole, grouped by category, no search field; longer ones get a focused search
// that filters and ranks as you type. ↑/↓ move · Enter adds · Esc / outside click closes.
//
// Deviations:
// - The list is windowed (foundation/virtual.ts), as CommandPalette's is: a node library is the
//   app's to grow, and the unfiltered list of a few thousand templates would otherwise mount
//   every row on Tab. Group headers and items are one flattened row list; every header has the
//   first header's padding (2px 8px 2px) and the later ones a 5px top margin, which looks the same
//   as upstream's 7px top padding.
// - The active row is kept in view with `scrollToIndex`; moving onto a group's first item also
//   reveals its header.

import { createEffect, createMemo, createSignal, For, type JSX, mergeProps, on, onCleanup, onMount, Show } from "solid-js";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { createRowHeight, createVirtualWindow } from "../foundation/virtual.ts";
import { FIELD_H } from "../forms/wellStyle.ts";
import { Icon } from "../keys/Icon.tsx";
import type { GraphNodeData } from "./GraphNode.tsx";
import type { GraphPortType } from "./GraphPort.tsx";
import { compatible, portColor } from "./graphGeometry.ts";

/** A node the user can add: a GraphNodeData without id/x/y, plus a unique `type` key. */
export type GraphNodeTemplate = Omit<GraphNodeData, "id" | "x" | "y"> & {
  type: string;
  /** Section header in the unfiltered list. Default: label of `category`. */
  group?: string;
  /** Extra search terms. */
  tags?: string[];
};

export interface NodeSearchFrom {
  side: "in" | "out";
  type: GraphPortType;
}

/** Add-node popup: whole grouped list when short, focused search when long; filters to compatible nodes when a wire is in hand. */
export interface NodeSearchProps {
  /** Canvas-local point; flips to stay inside its offset parent. */
  x?: number;
  y?: number;
  library: GraphNodeTemplate[];
  /** The wire end being dropped — only nodes with a compatible port on the far side are listed. */
  from?: NodeSearchFrom | null;
  /** Lists of this many or fewer show whole, without a search field. Default 12. */
  threshold?: number;
  /** portId = the port on the new node the wire should plug into (null without `from`). */
  onPick?: (tpl: GraphNodeTemplate, portId: string | null) => void;
  onClose?: () => void;
  style?: SxStyle;
}

const CAT: Record<string, string> = {
  input: "Input",
  texture: "Texture",
  color: "Color",
  math: "Math",
  vector: "Vector",
  shader: "Shader",
  output: "Output",
  event: "Events",
  flow: "Flow",
};
const EDGE = 8;
const caption: SxStyle = {
  fontFamily: "var(--font-mono)",
  fontSize: "var(--text-caption)",
  letterSpacing: "var(--track-caption)",
  textTransform: "uppercase",
  color: "var(--ink-label)",
};
/** A group header's top margin when it isn't the first (upstream's 7px − 2px top padding). */
const HEAD_GAP = 5;

export interface PortMatch {
  ok: boolean;
  port?: string | null;
  label?: string;
  type?: GraphPortType;
}

export function matchPort(tpl: GraphNodeTemplate, from: NodeSearchFrom | null | undefined): PortMatch {
  if (!from) return { ok: true, port: null };
  if (tpl.kind === "reroute") return { ok: true, port: from.side === "out" ? "in" : "out", type: from.type };
  const list = from.side === "out" ? tpl.inputs || [] : tpl.outputs || [];
  const ok = list.filter((p) => (from.side === "out" ? compatible(from.type, p.type) : compatible(p.type, from.type)));
  const p = ok.find((q) => q.type === from.type) || ok[0];
  return p ? { ok: true, port: p.id, label: p.label, type: p.type } : { ok: false };
}

function score(t: GraphNodeTemplate, q: string): number {
  const s = (t.title || "").toLowerCase();
  if (s.startsWith(q)) return 0;
  if (s.split(/[\s/]+/).some((w) => w.startsWith(q))) return 1;
  if (s.indexOf(q) >= 0) return 2;
  return `${(t.tags || []).join(" ")} ${t.group || CAT[t.category || ""] || ""}`.toLowerCase().indexOf(q) >= 0 ? 3 : -1;
}

function Hi(props: { text: string; q: string; on: boolean }): JSX.Element {
  const i = () => (props.q ? props.text.toLowerCase().indexOf(props.q) : -1);
  return (
    <Show when={i() >= 0} fallback={props.text}>
      {props.text.slice(0, i())}
      <span style={sx({ color: props.on ? "var(--ink-on-accent)" : "var(--accent-tick)", fontWeight: 600 })}>
        {props.text.slice(i(), i() + props.q.length)}
      </span>
      {props.text.slice(i() + props.q.length)}
    </Show>
  );
}

interface Cand {
  t: GraphNodeTemplate;
  m: PortMatch;
}
type Row = { head: string; first: boolean } | { item: Cand; i: number };

export function NodeSearch(rawProps: NodeSearchProps): JSX.Element {
  const props = mergeProps({ x: 0, y: 0, library: [] as GraphNodeTemplate[], threshold: 12 }, rawProps);
  const [box, setBox] = createSignal<HTMLDivElement>();
  const [inp, setInp] = createSignal<HTMLInputElement>();
  const [inner, setInner] = createSignal<HTMLDivElement>();
  const [q, setQ] = createSignal("");
  const [act, setAct] = createSignal(0);
  const [pos, setPos] = createSignal<{ l: number; t: number } | null>(null);
  const cands = createMemo(() => props.library.map((t) => ({ t, m: matchPort(t, props.from) })).filter((c) => c.m.ok));
  const searchable = () => cands().length > props.threshold;
  const query = createMemo(() => (searchable() ? q().trim().toLowerCase() : ""));
  const rows = createMemo((): Row[] => {
    const out: Row[] = [];
    let i = 0;
    const qq = query();
    if (qq) {
      const scored: { c: Cand; s: number }[] = [];
      for (const c of cands()) {
        const s = score(c.t, qq);
        if (s >= 0) scored.push({ c, s });
      }
      scored.sort((a, b) => a.s - b.s);
      for (const x of scored) out.push({ item: x.c, i: i++ });
      return out;
    }
    const by = new Map<string, Cand[]>();
    for (const c of cands()) {
      const g = c.t.kind === "reroute" ? "" : c.t.group || CAT[c.t.category || ""] || "Other";
      let l = by.get(g);
      if (!l) by.set(g, (l = []));
      l.push(c);
    }
    let first = true;
    for (const [g, l] of by) {
      if (g) {
        out.push({ head: g, first });
        first = false;
      }
      for (const c of l) {
        out.push({ item: c, i: i++ });
        first = false;
      }
    }
    return out;
  });
  /** Item index → row index. */
  const rowOfItem = createMemo(() => {
    const rs = rows();
    const m: number[] = [];
    rs.forEach((r, k) => {
      if ("item" in r) m.push(k);
    });
    return m;
  });
  const itemCount = () => rowOfItem().length;

  const rowH = createRowHeight(inner, 22);
  const headH = createRowHeight(inner, 18, "[data-vhead]");
  const offsets = createMemo(() => {
    const rs = rows();
    const o = new Float64Array(rs.length + 1);
    const ih = rowH();
    const hh = headH();
    for (let k = 0; k < rs.length; k++) {
      const r = rs[k];
      o[k + 1] = o[k] + ("head" in r ? hh + (r.first ? 0 : HEAD_GAP) : ih);
    }
    return o;
  });
  const win = createVirtualWindow({ el: inner, offsets });
  const mounted = createMemo(() => rows().slice(win.start(), win.end()));

  createEffect(on(query, () => setAct(0), { defer: true }));
  onMount(() => {
    const f = searchable() ? inp() : box();
    f?.focus({ preventScroll: true });
    const d = (e: MouseEvent) => {
      const b = box();
      if (b && !b.contains(e.target as Node)) props.onClose?.();
    };
    window.addEventListener("mousedown", d);
    onCleanup(() => window.removeEventListener("mousedown", d));
  });
  // Flip inside the offset parent once laid out (upstream's layout effect on x, y and the row count).
  createEffect(
    on([() => props.x, () => props.y, () => rows().length, box], () => {
      const s = box();
      if (!s) return;
      const par = s.offsetParent as HTMLElement | null;
      const W = par ? par.clientWidth : window.innerWidth;
      const H = par ? par.clientHeight : window.innerHeight;
      const w = s.offsetWidth;
      const h = s.offsetHeight;
      const l = props.x + w > W - EDGE ? props.x - w : props.x;
      const t = props.y + h > H - EDGE ? props.y - h : props.y;
      setPos({ l: Math.max(EDGE, Math.min(l, W - w - EDGE)), t: Math.max(EDGE, Math.min(t, H - h - EDGE)) });
    }),
  );
  createEffect(
    on(act, (a) => {
      const k = rowOfItem()[a];
      if (k == null) return;
      const above = rows()[k - 1];
      if (above && "head" in above) win.scrollToIndex(k - 1);
      win.scrollToIndex(k);
    }),
  );

  const pick = (c: Cand) => props.onPick?.(c.t, c.m.port ?? null);
  const key = (e: KeyboardEvent) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setAct((a) => Math.min(itemCount() - 1, a + 1));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setAct((a) => Math.max(0, a - 1));
    } else if (e.key === "Enter") {
      e.preventDefault();
      const r = rows()[rowOfItem()[act()]];
      if (r && "item" in r) pick(r.item);
    } else if (e.key === "Escape" || e.key === "Tab") {
      e.preventDefault();
      props.onClose?.();
    }
    stopAtSurface(e);
  };

  return (
    <div
      ref={setBox}
      tabIndex={-1}
      data-graph-ui=""
      onKeyDown={key}
      onMouseDown={stopAtSurface}
      onDblClick={stopAtSurface}
      style={sx(
        {
          position: "absolute",
          left: `${pos()?.l ?? props.x}px`,
          top: `${pos()?.t ?? props.y}px`,
          visibility: pos() ? "visible" : "hidden",
          width: "236px",
          zIndex: 20,
          outline: "none",
          display: "flex",
          flexDirection: "column",
          padding: "var(--pad-sheet)",
          borderRadius: "var(--radius)",
          fontFamily: "var(--font-sans)",
          background: "var(--surface-dropdown)",
          backdropFilter: "var(--blur-sheet)",
          border: "1px solid var(--edge-sheet)",
          boxShadow: "var(--shadow-dropdown)",
        },
        props.style,
      )}
    >
      <div style={sx({ display: "flex", alignItems: "center", gap: "6px", padding: "4px 8px 4px" })}>
        <span style={sx(caption, { flex: 1 })}>add node</span>
        <Show when={props.from}>
          {(f) => (
            <span
              style={sx({
                display: "flex",
                alignItems: "center",
                gap: "5px",
                fontFamily: "var(--font-mono)",
                fontSize: "var(--text-meta)",
                color: "var(--ink-2)",
              })}
            >
              <span style={sx({ width: "7px", height: "7px", borderRadius: "50%", background: portColor(f().type) })} />
              {f().side === "out" ? "takes " : "gives "}
              {f().type}
            </span>
          )}
        </Show>
      </div>
      <Show when={searchable()}>
        <div
          style={sx({
            display: "flex",
            alignItems: "center",
            gap: "6px",
            height: FIELD_H,
            boxSizing: "border-box",
            margin: "0 2px 4px",
            padding: "0 8px",
            borderRadius: "var(--radius-search)",
            background: "var(--well-focus)",
            border: "1px solid var(--accent)",
            boxShadow: "var(--well-focus-ring)",
          })}
        >
          <span style={sx({ display: "flex", color: "var(--ink-muted)" })}>
            <Icon name="magnifying-glass" size="var(--icon-key-sm)" />
          </span>
          <input
            ref={setInp}
            type="text"
            value={q()}
            placeholder={`Search ${cands().length} nodes…`}
            onInput={(e) => setQ(e.currentTarget.value)}
            style={sx({
              flex: 1,
              minWidth: 0,
              background: "transparent",
              border: "none",
              outline: "none",
              fontFamily: "var(--font-sans)",
              fontSize: "var(--text-body)",
              color: "var(--ink-value)",
            })}
          />
        </div>
      </Show>
      <div
        style={sx({
          position: "relative",
          maxHeight: "300px",
          overflowY: "auto",
          scrollbarWidth: "thin",
          scrollbarColor: "rgba(255,255,255,0.18) transparent",
        })}
      >
        <div ref={setInner}>
          <div style={sx({ height: `${offsets()[win.start()]}px` })} />
          <For each={mounted()}>
            {(r) => {
              if ("head" in r)
                return (
                  <div
                    data-vhead
                    style={sx(caption, {
                      padding: "2px 8px 2px",
                      marginTop: r.first ? undefined : `${HEAD_GAP}px`,
                      color: "var(--ink-caption)",
                    })}
                  >
                    {r.head}
                  </div>
                );
              const { t, m } = r.item;
              const on = () => r.i === act();
              return (
                <div
                  data-vrow
                  data-i={r.i}
                  onMouseEnter={() => setAct(r.i)}
                  onClick={() => pick(r.item)}
                  style={sx({
                    display: "flex",
                    alignItems: "center",
                    gap: "7px",
                    height: "var(--h-menu-row)",
                    padding: "0 8px",
                    borderRadius: "var(--radius)",
                    cursor: "default",
                    background: on() ? "var(--accent)" : "transparent",
                    boxShadow: on() ? "var(--row-hover-inset)" : "none",
                    color: on() ? "var(--ink-on-accent)" : "var(--ink-menu)",
                    fontSize: "var(--text-menu)",
                  })}
                >
                  <Show
                    when={t.kind === "reroute"}
                    fallback={
                      <span
                        style={sx({
                          width: "6px",
                          height: "12px",
                          borderRadius: "1px",
                          background: `var(--node-${t.category || "flow"})`,
                          boxShadow: "inset 0 0 0 1px rgba(255,255,255,0.14)",
                        })}
                      />
                    }
                  >
                    <span
                      style={sx({
                        width: "8px",
                        height: "8px",
                        margin: "0 0 0 -1px",
                        borderRadius: "50%",
                        background: portColor(props.from ? props.from.type : "any"),
                        boxShadow: "0 0 0 1px rgba(0,0,0,0.5)",
                      })}
                    />
                  </Show>
                  <span style={sx({ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" })}>
                    <Hi text={t.title || ""} q={query()} on={on()} />
                  </span>
                  <Show
                    when={props.from && m.label}
                    fallback={
                      <Show when={query()}>
                        <span
                          style={sx({
                            fontFamily: "var(--font-mono)",
                            fontSize: "var(--text-meta)",
                            color: on() ? "var(--ink-on-accent-2)" : "var(--ink-shortcut)",
                          })}
                        >
                          {t.group || CAT[t.category || ""]}
                        </span>
                      </Show>
                    }
                  >
                    <span
                      style={sx({
                        display: "flex",
                        alignItems: "center",
                        gap: "4px",
                        fontFamily: "var(--font-mono)",
                        fontSize: "var(--text-meta)",
                        color: on() ? "var(--ink-on-accent-2)" : "var(--ink-shortcut)",
                      })}
                    >
                      {props.from?.side === "out" ? "→ " : ""}
                      {m.label}
                      <span
                        style={sx({
                          width: "6px",
                          height: "6px",
                          borderRadius: "50%",
                          background: portColor(m.type),
                          boxShadow: "0 0 0 1px rgba(0,0,0,0.4)",
                        })}
                      />
                    </span>
                  </Show>
                </div>
              );
            }}
          </For>
          <div style={sx({ height: `${offsets()[rows().length] - offsets()[win.end()]}px` })} />
        </div>
        <Show when={!itemCount()}>
          <div style={sx({ padding: "6px 8px 8px", fontSize: "var(--text-menu)", color: "var(--ink-dim)" })}>
            {query() ? `No nodes match “${q().trim()}”` : `No node takes ${props.from ? props.from.type : "this"}`}
          </div>
        </Show>
      </div>
    </div>
  );
}
