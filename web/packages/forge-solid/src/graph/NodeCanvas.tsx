// Port of components/graph/NodeCanvas.jsx (Forge DS snapshot 1797569150-6948).
//
// The interactive graph surface. Owns pan/zoom, selection, moving, wiring, collapse and the minimap;
// the graph data ({ nodes, edges }) can be controlled (graph + onGraphChange) or not (defaultGraph).
//   wheel            zoom at cursor (25–200%)
//   middle-drag · Space+drag · Alt+drag   pan
//   drag empty       box select (⇧ adds, Ctrl toggles); click empty clears
//   drag node        move the selection; ⇧/Ctrl+click toggles; last-picked node is primary
//   drag port        new wire; drag a wired input to pick its wire up and re-plug or drop it to disconnect
//   Tab · dbl-click empty   add-node search at the cursor (needs `library`)
//   drop a new wire on empty canvas   add-node search filtered to nodes that accept it; the wire plugs into the pick
//   dbl-click wire   insert a reroute there (Delete on a reroute heals the wire through it)
//   F / Home         frame selection / frame all · Ctrl+A all · Delete removes nodes or the picked wire · Esc clears
// Data inputs take one wire (a new one replaces it); exec outputs take one wire; type rules in compatible().
//
// Deviations (scale; see README, "Graph"):
// - Nodes are keyed by id, so moving one (a new node object every mousemove) updates its position
//   in place instead of remounting it, and layouts are reused while a node's shape and its
//   connected fields are unchanged.
// - Port positions and pins are looked up through maps; upstream's Array.find per wire end is
//   O(E·N) per render.
// - Nodes and wires outside the view (plus half a viewport each side) are not mounted; selected
//   nodes always are, so a node being edited or moved never unmounts. jsdom (no layout) mounts all.
// - While a wire is dragged, ports re-evaluate their state only when the port under the pointer
//   changes, not on every mousemove; only the draft wire follows the pointer.
// - The minimap draws its nodes on a canvas (upstream: one span per node); the viewport frame is
//   still a span, so panning repaints nothing.

import {
  batch,
  createEffect,
  createMemo,
  createSignal,
  For,
  type JSX,
  mergeProps,
  onCleanup,
  onMount,
  Show,
  untrack,
} from "solid-js";
import { resolveColour, watchTheme } from "../data/chartKit.ts";
import { stopAtSurface } from "../foundation/surface.ts";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { IconKey } from "../keys/IconKey.tsx";
import { GraphNode, type GraphNodeData, type GraphPortData } from "./GraphNode.tsx";
import type { GraphPortState, GraphPortType } from "./GraphPort.tsx";
import { GraphWire, type GraphWireState } from "./GraphWire.tsx";
import {
  compatible,
  connectedPorts,
  type GraphEdge,
  HEADER,
  layoutNode,
  type NodeGraph,
  type NodeLayout,
  REROUTE,
  typeReroutes,
  wireReach,
} from "./graphGeometry.ts";
import { type GraphNodeTemplate, NodeSearch, type NodeSearchFrom } from "./NodeSearch.tsx";

export type { GraphEdge, NodeGraph } from "./graphGeometry.ts";

export interface GraphView {
  x: number;
  y: number;
  zoom: number;
}

/** Interactive node-graph surface: grid, pan/zoom, box select, move, drag-to-wire / re-plug, collapse, minimap, zoom HUD. */
export interface NodeCanvasProps {
  /** Controlled graph. Omit and use defaultGraph for uncontrolled. */
  graph?: NodeGraph;
  defaultGraph?: NodeGraph;
  onGraphChange?: (g: NodeGraph) => void;
  /** Selected node ids; the last one is primary. */
  selection?: string[];
  onSelectionChange?: (ids: string[]) => void;
  /** Initial pan/zoom. Omit to frame all nodes on mount. */
  defaultView?: GraphView;
  onViewChange?: (v: GraphView) => void;
  minimap?: boolean;
  /** Bottom-left zoom −/%/+ and frame keys. */
  controls?: boolean;
  fitOnMount?: boolean;
  /** Top-left HUD slot (e.g. a Breadcrumb). */
  overlay?: JSX.Element;
  /** Nodes offered by add-node search (Tab, dbl-click empty, wire dropped on empty). Omit to disable search. */
  library?: GraphNodeTemplate[];
  /** Search lists this short or shorter show whole without a search field. Default 12. */
  searchThreshold?: number;
  /** Give it a size — it fills nothing on its own. */
  style?: SxStyle;
}

const MINZ = 0.25;
const MAXZ = 2;
const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
const REROUTE_TPL: GraphNodeTemplate = { type: "reroute", kind: "reroute", title: "Reroute", category: "flow" };
const REROUTE_LAYOUT = layoutNode({ id: "", kind: "reroute", x: 0, y: 0 });
/** Mounted beyond each edge of the view, as a fraction of the view's size. */
const CULL_MARGIN = 0.5;

type Side = "in" | "out";
interface PortRef {
  node: string;
  port: string;
}
interface Anchor extends PortRef {
  side: Side;
  type: GraphPortType;
}
interface Target extends Anchor {
  ok: boolean;
}
interface Rect {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

const sameIds = (a: readonly string[], b: readonly string[]) => a.length === b.length && a.every((x, i) => x === b[i]);
const sameRefs = <T,>(a: readonly T[], b: readonly T[]) => a.length === b.length && a.every((x, i) => x === b[i]);
const sameTarget = (a: Target | null, b: Target | null) =>
  a === b || (!!a && !!b && a.node === b.node && a.port === b.port && a.side === b.side && a.type === b.type && a.ok === b.ok);

function pinOf(byId: Map<string, GraphNodeData>, ref: PortRef, side: Side): GraphPortData | undefined {
  const n = byId.get(ref.node);
  return n ? ((side === "in" ? n.inputs : n.outputs) || []).find((x) => x.id === ref.port) : undefined;
}

interface LayoutEntry {
  node: GraphNodeData;
  conn: Set<string>;
  live: string;
  L: NodeLayout;
}
/** The node fields layoutNode reads, besides which of its field inputs are wired. */
const sameShape = (a: GraphNodeData, b: GraphNodeData) =>
  a.inputs === b.inputs &&
  a.outputs === b.outputs &&
  !!a.collapsed === !!b.collapsed &&
  a.width === b.width &&
  !!a.preview === !!b.preview &&
  a.previewHeight === b.previewHeight;
function liveKey(n: GraphNodeData, conn: Set<string>): string {
  let s = "";
  for (const p of n.inputs || []) if (p.field) s += conn.has(`in:${n.id}:${p.id}`) ? "1" : "0";
  return s;
}

function Minimap(props: {
  nodes: GraphNodeData[];
  layouts: Map<string, NodeLayout>;
  view: GraphView;
  size: { w: number; h: number };
  sel: Set<string>;
  onCenter: (wx: number, wy: number) => void;
}): JSX.Element {
  const MW = 176;
  const MH = 112;
  const [canvas, setCanvas] = createSignal<HTMLCanvasElement>();
  const [themeTick, setThemeTick] = createSignal(0);
  const frame = createMemo(() => {
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    for (const n of props.nodes) {
      const L = props.layouts.get(n.id);
      if (!L) continue;
      x0 = Math.min(x0, n.x);
      y0 = Math.min(y0, n.y);
      x1 = Math.max(x1, n.x + L.w);
      y1 = Math.max(y1, n.y + L.h);
    }
    const pad = 160;
    x0 -= pad;
    y0 -= pad;
    x1 += pad;
    y1 += pad;
    const s = Math.min(MW / (x1 - x0), MH / (y1 - y0));
    return { s, ox: (MW - (x1 - x0) * s) / 2 - x0 * s, oy: (MH - (y1 - y0) * s) / 2 - y0 * s };
  });
  onMount(() => {
    const c = canvas();
    if (c) onCleanup(watchTheme(c, () => setThemeTick((t) => t + 1)));
  });
  createEffect(() => {
    themeTick();
    const c = canvas();
    const ctx = c?.getContext("2d");
    if (!c || !ctx) return;
    const { s, ox, oy } = frame();
    const dpr = window.devicePixelRatio || 1;
    if (c.width !== MW * dpr) c.width = MW * dpr;
    if (c.height !== MH * dpr) c.height = MH * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, MW, MH);
    const colours = new Map<string, string>();
    const colour = (css: string) => {
      let v = colours.get(css);
      if (v === undefined) colours.set(css, (v = resolveColour(c, css)));
      return v;
    };
    const rim = colour("rgba(255,255,255,0.08)");
    for (const n of props.nodes) {
      const L = props.layouts.get(n.id);
      if (!L) continue;
      const on = props.sel.has(n.id);
      const x = ox + n.x * s;
      const y = oy + n.y * s;
      const w = Math.max(2, L.w * s);
      const h = Math.max(2, L.h * s);
      ctx.fillStyle = colour(on ? "var(--accent)" : `var(--node-${n.category || "flow"})`);
      ctx.fillRect(x, y, w, h);
      if (!on && w > 2 && h > 2) {
        ctx.strokeStyle = rim;
        ctx.lineWidth = 1;
        ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);
      }
    }
  });
  const down = (e: MouseEvent) => {
    stopAtSurface(e);
    e.preventDefault();
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const { s, ox, oy } = frame();
    const go = (ev: MouseEvent) => props.onCenter((ev.clientX - r.left - ox) / s, (ev.clientY - r.top - oy) / s);
    go(e);
    const up = () => {
      window.removeEventListener("mousemove", go);
      window.removeEventListener("mouseup", up);
    };
    window.addEventListener("mousemove", go);
    window.addEventListener("mouseup", up);
  };
  const vp = () => {
    const { s, ox, oy } = frame();
    const v = props.view;
    return {
      left: `${ox + (-v.x / v.zoom) * s}px`,
      top: `${oy + (-v.y / v.zoom) * s}px`,
      width: `${(props.size.w / v.zoom) * s}px`,
      height: `${(props.size.h / v.zoom) * s}px`,
    };
  };
  return (
    <div
      data-graph-ui=""
      data-minimap=""
      onMouseDown={down}
      title="Drag to pan"
      style={sx({
        position: "absolute",
        right: "10px",
        bottom: "10px",
        width: `${MW}px`,
        height: `${MH}px`,
        overflow: "hidden",
        cursor: "crosshair",
        borderRadius: "var(--radius-panel)",
        background: "var(--surface-dock)",
        border: "1px solid var(--edge-sheet)",
        boxShadow: "0 6px 16px rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.05)",
        zIndex: 5,
      })}
    >
      <canvas ref={setCanvas} style={sx({ position: "absolute", left: 0, top: 0, width: `${MW}px`, height: `${MH}px` })} />
      <span
        style={sx({
          position: "absolute",
          ...vp(),
          boxSizing: "border-box",
          border: "1px solid var(--ink-glyph)",
          background: "rgba(255,255,255,0.04)",
          pointerEvents: "none",
        })}
      />
    </div>
  );
}

export function NodeCanvas(rawProps: NodeCanvasProps): JSX.Element {
  const props = mergeProps({ minimap: true, controls: true, fitOnMount: true, searchThreshold: 12 }, rawProps);
  let el!: HTMLDivElement;

  // Graph, selection and view: the latest value is kept in a plain variable as well (upstream's
  // refs), so successive mousemoves build on what the last one set even before anything rerenders.
  const [gState, setGState] = createSignal<NodeGraph>(untrack(() => props.defaultGraph) || { nodes: [], edges: [] });
  const graph = () => props.graph || gState();
  let gCur = untrack(graph);
  createEffect(() => {
    gCur = graph();
  });
  const setGraph = (g: NodeGraph) => {
    gCur = g;
    if (!props.graph) setGState(g);
    props.onGraphChange?.(g);
  };
  const [sState, setSState] = createSignal<string[]>([]);
  const sel = () => props.selection || sState();
  let selCur = untrack(sel);
  createEffect(() => {
    selCur = sel();
  });
  const setSel = (s: string[]) => {
    selCur = s;
    if (!props.selection) setSState(s);
    props.onSelectionChange?.(s);
  };
  const [view, setViewS] = createSignal<GraphView>(untrack(() => props.defaultView) || { x: 0, y: 0, zoom: 1 });
  let vCur = untrack(view);
  const setView = (v: GraphView) => {
    vCur = v;
    setViewS(v);
    props.onViewChange?.(v);
  };
  const [size, setSize] = createSignal({ w: 0, h: 0 }, { equals: (a, b) => a.w === b.w && a.h === b.h });
  // False until onMount has read the canvas's size: until then nothing is mounted, so the first
  // render doesn't build every node only for the cull to dispose all but the visible ones.
  const [measured, setMeasured] = createSignal(false);
  const [mode, setMode] = createSignal<"pan" | "space" | "move" | null>(null);
  const [box, setBox] = createSignal<Rect | null>(null);
  const [anchor, setAnchor] = createSignal<(Anchor & { skip: string | null }) | null>(null);
  const [target, setTarget] = createSignal<Target | null>(null, { equals: sameTarget });
  const [pointer, setPointer] = createSignal({ x: 0, y: 0 });
  const [wireSel, setWireSel] = createSignal<string | null>(null);
  const [search, setSearch] = createSignal<{ sx: number; sy: number; wx: number; wy: number; from: (Anchor | null) } | null>(null);
  let space = false;
  let mouse: { x: number; y: number } | null = null;

  const edges = createMemo(() => graph().edges);
  const conn = createMemo(() => connectedPorts(edges()));
  const typed = createMemo(() => typeReroutes(graph()));
  const byId = createMemo(() => {
    const m = new Map<string, GraphNodeData>();
    for (const n of typed().nodes) m.set(n.id, n);
    return m;
  });
  const ids = createMemo(() => typed().nodes.map((n) => n.id), [], { equals: sameIds });
  const layoutCache = new Map<string, LayoutEntry>();
  const layouts = createMemo(() => {
    const c = conn();
    const out = new Map<string, NodeLayout>();
    for (const n of typed().nodes) {
      if (n.kind === "reroute") {
        out.set(n.id, REROUTE_LAYOUT);
        continue;
      }
      const e = layoutCache.get(n.id);
      if (e && sameShape(e.node, n)) {
        if (e.conn === c) {
          out.set(n.id, e.L);
          continue;
        }
        const live = liveKey(n, c);
        if (live === e.live) {
          e.conn = c;
          out.set(n.id, e.L);
          continue;
        }
      }
      const L = layoutNode(n, c);
      layoutCache.set(n.id, { node: n, conn: c, live: liveKey(n, c), L });
      out.set(n.id, L);
    }
    if (layoutCache.size > out.size) for (const k of layoutCache.keys()) if (!out.has(k)) layoutCache.delete(k);
    return out;
  });
  const selSet = createMemo(() => new Set(sel()));
  const primary = () => sel()[sel().length - 1];
  const isReroute = (id: string) => byId().get(id)?.kind === "reroute";
  const portPos = (ref: PortRef, side: Side) => {
    const n = byId().get(ref.node);
    const p = n && layouts().get(n.id)?.ports[`${side}:${ref.port}`];
    return n && p ? { x: n.x + p.x, y: n.y + p.y } : null;
  };

  // What is mounted: the view's world rect grown by CULL_MARGIN; null (everything) without layout
  // (a canvas that measures 0 × 0, as in jsdom). Nothing is mounted before the first measure.
  const cullRect = createMemo((): Rect | null => {
    const s = size();
    if (!s.w || !s.h) return null;
    const v = view();
    const mx = s.w * CULL_MARGIN;
    const my = s.h * CULL_MARGIN;
    return { x0: (-mx - v.x) / v.zoom, y0: (-my - v.y) / v.zoom, x1: (s.w + mx - v.x) / v.zoom, y1: (s.h + my - v.y) / v.zoom };
  });
  const shownIds = createMemo(
    () => {
      const all = ids();
      if (!measured()) return [];
      const r = cullRect();
      if (!r) return all;
      const m = byId();
      const ls = layouts();
      const ss = selSet();
      return all.filter((id) => {
        if (ss.has(id)) return true;
        const n = m.get(id);
        const L = ls.get(id);
        return !!n && !!L && n.x < r.x1 && n.x + L.w > r.x0 && n.y < r.y1 && n.y + L.h > r.y0;
      });
    },
    [],
    { equals: sameIds },
  );
  const shownEdges = createMemo(
    () => {
      if (!measured()) return [];
      const r = cullRect();
      const skip = anchor()?.skip;
      const out: GraphEdge[] = [];
      for (const ed of edges()) {
        if (ed.id === skip) continue;
        const a = portPos(ed.from, "out");
        const b = portPos(ed.to, "in");
        if (!a || !b) continue;
        if (r) {
          const reach = wireReach(a.x, b.x);
          const x0 = Math.min(a.x, b.x - reach);
          const x1 = Math.max(b.x, a.x + reach);
          if (x1 < r.x0 || x0 > r.x1 || Math.max(a.y, b.y) < r.y0 || Math.min(a.y, b.y) > r.y1) continue;
        }
        out.push(ed);
      }
      return out;
    },
    [],
    { equals: sameRefs },
  );

  const track = (move: (e: MouseEvent) => void, up?: (e: MouseEvent) => void) => {
    const u = (e: MouseEvent) => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", u);
      up?.(e);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", u);
  };
  const fit = (fitIds?: string[]) => {
    const g = gCur;
    const c = connectedPorts(g.edges);
    const r = el.getBoundingClientRect();
    const want = fitIds?.length ? new Set(fitIds) : null;
    const ns = want ? g.nodes.filter((n) => want.has(n.id)) : g.nodes;
    if (!ns.length || !r.width) return;
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    for (const n of ns) {
      const L = layouts().get(n.id) || layoutNode(n, c);
      x0 = Math.min(x0, n.x);
      y0 = Math.min(y0, n.y);
      x1 = Math.max(x1, n.x + L.w);
      y1 = Math.max(y1, n.y + L.h);
    }
    const pad = 56;
    const z = clamp(Math.min((r.width - pad * 2) / (x1 - x0), (r.height - pad * 2) / (y1 - y0)), MINZ, 1);
    setView({ zoom: z, x: Math.round(r.width / 2 - ((x0 + x1) / 2) * z), y: Math.round(r.height / 2 - ((y0 + y1) / 2) * z) });
  };
  const zoomAt = (zIn: number, mx: number, my: number) => {
    const v = vCur;
    const z = clamp(zIn, MINZ, MAXZ);
    setView({ zoom: z, x: mx - ((mx - v.x) * z) / v.zoom, y: my - ((my - v.y) * z) / v.zoom });
  };

  onMount(() => {
    const ro =
      typeof ResizeObserver === "undefined"
        ? null
        : new ResizeObserver(() => setSize({ w: el.clientWidth, h: el.clientHeight }));
    ro?.observe(el);
    batch(() => {
      setSize({ w: el.clientWidth, h: el.clientHeight });
      setMeasured(true);
    });
    if (props.fitOnMount && !props.defaultView) fit();
    const wheel = (e: WheelEvent) => {
      if ((e.target as Element).closest?.("[data-graph-ui]")) return;
      e.preventDefault();
      const r = el.getBoundingClientRect();
      zoomAt(vCur.zoom * Math.exp(-e.deltaY * 0.0015), e.clientX - r.left, e.clientY - r.top);
    };
    el.addEventListener("wheel", wheel, { passive: false });
    onCleanup(() => {
      ro?.disconnect();
      el.removeEventListener("wheel", wheel);
    });
  });

  const startPan = (e: MouseEvent) => {
    e.preventDefault();
    const v0 = vCur;
    const sx0 = e.clientX;
    const sy0 = e.clientY;
    setMode("pan");
    track(
      (ev) => setView({ ...v0, x: v0.x + ev.clientX - sx0, y: v0.y + ev.clientY - sy0 }),
      () => setMode(space ? "space" : null),
    );
  };

  const onRootDown = (e: MouseEvent) => {
    el.focus({ preventScroll: true });
    if (e.button === 1 || (e.button === 0 && (space || e.altKey))) return startPan(e);
    if (e.button !== 0) return;
    e.preventDefault();
    const r = el.getBoundingClientRect();
    const sx0 = e.clientX - r.left;
    const sy0 = e.clientY - r.top;
    const add = e.shiftKey;
    const tog = e.ctrlKey || e.metaKey;
    const base = add || tog ? selCur : [];
    const baseSet = new Set(base);
    let moved = false;
    setWireSel(null);
    track(
      (ev) => {
        const x = ev.clientX - r.left;
        const y = ev.clientY - r.top;
        if (!moved && Math.hypot(x - sx0, y - sy0) < 3) return;
        moved = true;
        setBox({ x0: sx0, y0: sy0, x1: x, y1: y });
        const v = vCur;
        const wx0 = (Math.min(sx0, x) - v.x) / v.zoom;
        const wx1 = (Math.max(sx0, x) - v.x) / v.zoom;
        const wy0 = (Math.min(sy0, y) - v.y) / v.zoom;
        const wy1 = (Math.max(sy0, y) - v.y) / v.zoom;
        const ls = layouts();
        const hits = gCur.nodes
          .filter((n) => {
            const L = ls.get(n.id);
            return !!L && n.x < wx1 && n.x + L.w > wx0 && n.y < wy1 && n.y + L.h > wy0;
          })
          .map((n) => n.id);
        const hitSet = new Set(hits);
        setSel(
          tog
            ? base.filter((id) => !hitSet.has(id)).concat(hits.filter((id) => !baseSet.has(id)))
            : base.concat(hits.filter((id) => !baseSet.has(id))),
        );
      },
      () => {
        setBox(null);
        if (!moved && !add && !tog) setSel([]);
      },
    );
  };

  const onNodeDown = (id: string, e: MouseEvent) => {
    if (e.button !== 0 || space || e.altKey) return;
    stopAtSurface(e);
    el.focus({ preventScroll: true });
    setWireSel(null);
    const multi = e.shiftKey || e.ctrlKey || e.metaKey;
    const cur = selCur;
    if (multi && cur.indexOf(id) >= 0) {
      setSel(cur.filter((x) => x !== id));
      return;
    }
    const s = multi ? cur.concat(id) : cur.indexOf(id) >= 0 ? cur.filter((x) => x !== id).concat(id) : [id];
    setSel(s);
    if ((e.target as Element).closest?.("[data-field]")) return;
    e.preventDefault();
    const ss = new Set(s);
    const p0 = new Map<string, { x: number; y: number }>();
    for (const n of gCur.nodes) if (ss.has(n.id)) p0.set(n.id, { x: n.x, y: n.y });
    const sx0 = e.clientX;
    const sy0 = e.clientY;
    const z = vCur.zoom;
    let moved = false;
    track(
      (ev) => {
        if (!moved && Math.hypot(ev.clientX - sx0, ev.clientY - sy0) < 3) return;
        if (!moved) {
          moved = true;
          setMode("move");
        }
        const dx = (ev.clientX - sx0) / z;
        const dy = (ev.clientY - sy0) / z;
        const g = gCur;
        setGraph({
          ...g,
          nodes: g.nodes.map((n) => {
            const p = p0.get(n.id);
            return p ? { ...n, x: Math.round(p.x + dx), y: Math.round(p.y + dy) } : n;
          }),
        });
      },
      () => {
        setMode(null);
        if (!moved && !multi && s.length > 1) setSel([id]);
      },
    );
  };

  const openSearch = (sx0: number, sy0: number, from: Anchor | null) => {
    const v = vCur;
    setSearch({ sx: sx0, sy: sy0, wx: (sx0 - v.x) / v.zoom, wy: (sy0 - v.y) / v.zoom, from });
  };
  const endDraft = () => {
    setAnchor(null);
    setTarget(null);
  };
  const closeSearch = () => {
    setSearch(null);
    endDraft();
    el?.focus({ preventScroll: true });
  };

  const onPortDown = (nodeId: string, portId: string, side: Side, e: MouseEvent) => {
    if (e.button !== 0) return;
    stopAtSurface(e);
    e.preventDefault();
    el.focus({ preventScroll: true });
    const g = gCur;
    const m = byId();
    const port = pinOf(m, { node: nodeId, port: portId }, side);
    if (!port) return;
    let a: Anchor = { node: nodeId, port: portId, side, type: side === "in" && isReroute(nodeId) ? "any" : port.type };
    let skip: string | null = null;
    const single = side === "in" ? port.type !== "exec" : port.type === "exec";
    if (single) {
      const ex = g.edges.find((ed) =>
        side === "in" ? ed.to.node === nodeId && ed.to.port === portId : ed.from.node === nodeId && ed.from.port === portId,
      );
      if (ex) {
        skip = ex.id;
        const o = side === "in" ? ex.from : ex.to;
        const os: Side = side === "in" ? "out" : "in";
        a = { node: o.node, port: o.port, side: os, type: os === "in" && isReroute(o.node) ? "any" : pinOf(m, o, os)?.type || "any" };
      }
    }
    const r = el.getBoundingClientRect();
    const at = (ev: MouseEvent) => {
      const v = vCur;
      return { x: (ev.clientX - r.left - v.x) / v.zoom, y: (ev.clientY - r.top - v.y) / v.zoom };
    };
    const hit = (ev: MouseEvent): Target | null => {
      const t = document.elementFromPoint(ev.clientX, ev.clientY);
      const pe = t?.closest?.("[data-port-id]");
      if (!pe) return null;
      const tn = pe.getAttribute("data-node") || "";
      const tp = pe.getAttribute("data-port-id") || "";
      const ts = pe.getAttribute("data-side") as Side;
      const tt = (pe.getAttribute("data-type") || "any") as GraphPortType;
      if (ts === a.side || (tn === a.node && tp === a.port)) return null;
      const ok =
        tn !== a.node && ((ts === "in" && isReroute(tn)) || a.side === "out" ? compatible(a.type, tt) : compatible(tt, a.type));
      return { node: tn, port: tp, side: ts, type: tt, ok };
    };
    setAnchor({ ...a, skip });
    setTarget(null);
    setPointer(at(e));
    track(
      (ev) => {
        setPointer(at(ev));
        setTarget(hit(ev));
      },
      (ev) => {
        const t = untrack(target);
        const g2 = gCur;
        if (!t && !skip && props.library?.length) {
          openSearch(ev.clientX - r.left, ev.clientY - r.top, a);
          return;
        }
        let es = g2.edges.filter((x) => x.id !== skip);
        if (t?.ok) {
          const out = a.side === "out" ? a : t;
          const inn = a.side === "out" ? t : a;
          const from = { node: out.node, port: out.port };
          const to = { node: inn.node, port: inn.port };
          es = es.filter(
            (x) =>
              !(inn.type !== "exec" && x.to.node === to.node && x.to.port === to.port) &&
              !(out.type === "exec" && x.from.node === from.node && x.from.port === from.port) &&
              !(x.from.node === from.node && x.from.port === from.port && x.to.node === to.node && x.to.port === to.port),
          );
          setGraph({ ...g2, edges: es.concat({ id: `e${Date.now().toString(36)}`, from, to }) });
        } else if (skip) setGraph({ ...g2, edges: es });
        endDraft();
      },
    );
  };

  const del = () => {
    const g = gCur;
    const ws = wireSel();
    if (ws) {
      setGraph({ ...g, edges: g.edges.filter((x) => x.id !== ws) });
      setWireSel(null);
      return;
    }
    const gone = new Set(selCur);
    if (!gone.size) return;
    let es = g.edges;
    for (const n of g.nodes) {
      if (!gone.has(n.id) || n.kind !== "reroute") continue;
      const inE = es.find((x) => x.to.node === n.id);
      const outs = es.filter((x) => x.from.node === n.id);
      es = es.filter((x) => x.to.node !== n.id && x.from.node !== n.id);
      if (inE) es = es.concat(outs.map((o) => ({ id: `${o.id}h`, from: inE.from, to: o.to })));
    }
    setGraph({
      nodes: g.nodes.filter((n) => !gone.has(n.id)),
      edges: es.filter((x) => !gone.has(x.from.node) && !gone.has(x.to.node)),
    });
    setSel([]);
  };
  const onKey = (e: KeyboardEvent) => {
    const tgt = e.target as HTMLElement;
    if (tgt !== el && /INPUT|TEXTAREA|SELECT/.test(tgt.tagName)) return;
    const k = e.key;
    if (k === " ") {
      e.preventDefault();
      if (!space) {
        space = true;
        setMode((m) => m || "space");
      }
    } else if (k === "f" || k === "F") fit(selCur);
    else if (k === "Home") fit();
    else if ((e.ctrlKey || e.metaKey) && (k === "a" || k === "A")) {
      e.preventDefault();
      setSel(gCur.nodes.map((n) => n.id));
    } else if (k === "Delete" || k === "Backspace") {
      e.preventDefault();
      del();
    } else if (k === "Escape") {
      setSel([]);
      setWireSel(null);
    } else if (k === "Tab" && props.library?.length) {
      e.preventDefault();
      const m = mouse || { x: size().w / 2, y: size().h / 2 };
      openSearch(m.x, m.y, null);
    }
  };
  const releaseSpace = () => {
    space = false;
    setMode((m) => (m === "space" ? null : m));
  };
  const pickNode = (tpl: GraphNodeTemplate, portId: string | null) => {
    const s = search();
    if (!s) return;
    const g = gCur;
    const a = s.from;
    const id = `${tpl.type || "node"}_${Date.now().toString(36)}`;
    const node: GraphNodeData =
      tpl.kind === "reroute"
        ? { id, kind: "reroute", x: 0, y: 0 }
        : {
            ...tpl,
            id,
            x: 0,
            y: 0,
            inputs: (tpl.inputs || []).map((p) => ({ ...p })),
            outputs: (tpl.outputs || []).map((p) => ({ ...p })),
          };
    const pk = a && portId ? `${a.side === "out" ? "in" : "out"}:${portId}` : null;
    const L = layoutNode(node, new Set(pk ? [pk.replace(":", `:${id}:`)] : []));
    const pp = pk ? L.ports[pk] : null;
    node.x = Math.round(pp ? s.wx - pp.x : s.wx);
    node.y = Math.round(s.wy - (pp ? pp.y : HEADER / 2));
    let es = g.edges;
    if (pp && a && portId)
      es = es.concat({
        id: `e${Date.now().toString(36)}`,
        from: a.side === "out" ? { node: a.node, port: a.port } : { node: id, port: portId },
        to: a.side === "out" ? { node: id, port: portId } : { node: a.node, port: a.port },
      });
    setGraph({ nodes: g.nodes.concat(node), edges: es });
    setSel([id]);
    closeSearch();
  };
  const insertReroute = (ed: GraphEdge, e: MouseEvent) => {
    stopAtSurface(e);
    const r = el.getBoundingClientRect();
    const v = vCur;
    const g = gCur;
    const id = `r${Date.now().toString(36)}`;
    const x = Math.round((e.clientX - r.left - v.x) / v.zoom - REROUTE.w / 2);
    const y = Math.round((e.clientY - r.top - v.y) / v.zoom - REROUTE.h / 2);
    setGraph({
      nodes: g.nodes.concat({ id, kind: "reroute", x, y }),
      edges: g.edges
        .filter((q) => q.id !== ed.id)
        .concat(
          { id: `${ed.id}i`, from: ed.from, to: { node: id, port: "in" } },
          { id: `${ed.id}o`, from: { node: id, port: "out" }, to: ed.to },
        ),
    });
    setWireSel(null);
    setSel([id]);
  };
  const patchNode = (id: string, fn: (n: GraphNodeData) => GraphNodeData) => {
    const g = gCur;
    setGraph({ ...g, nodes: g.nodes.map((n) => (n.id === id ? fn(n) : n)) });
  };

  const portStateFor =
    (id: string) =>
    (side: Side, portId: string, type: GraphPortType): GraphPortState => {
      const a = anchor();
      if (!a) return "idle";
      const t = target();
      if (a.node === id && a.port === portId && a.side === side) return "hover";
      if (t && t.node === id && t.port === portId && t.side === side) return t.ok ? "target" : "refused";
      if (side === a.side || id === a.node) return "dim";
      if (byId().get(id)?.kind === "reroute" && side === "in") return "idle";
      return (a.side === "out" ? compatible(a.type, type) : compatible(type, a.type)) ? "idle" : "dim";
    };

  const minorOn = () => view().zoom >= 0.5;
  const background = () => {
    const v = view();
    const g1 = 20 * v.zoom;
    const g5 = 100 * v.zoom;
    const bp = `${v.x}px ${v.y}px`;
    const img = [
      "linear-gradient(var(--graph-grid-major) 1px, transparent 1px)",
      "linear-gradient(90deg, var(--graph-grid-major) 1px, transparent 1px)",
    ].concat(
      minorOn()
        ? ["linear-gradient(var(--graph-grid-minor) 1px, transparent 1px)", "linear-gradient(90deg, var(--graph-grid-minor) 1px, transparent 1px)"]
        : [],
    );
    const size5 = `${g5}px ${g5}px`;
    const size1 = `${g1}px ${g1}px`;
    return {
      backgroundImage: img.join(", "),
      backgroundSize: [size5, size5].concat(minorOn() ? [size1, size1] : []).join(", "),
      backgroundPosition: img.map(() => bp).join(", "),
    };
  };

  const draftWire = createMemo(() => {
    const a = anchor();
    if (!a) return null;
    const t = target();
    const ap = portPos(a, a.side);
    if (!ap) return null;
    const tp = t?.ok ? portPos(t, t.side) : null;
    const end = tp || pointer();
    const st: GraphWireState = t ? (t.ok ? "hot" : "refused") : "draft";
    const outT = a.side === "out" ? a.type : t ? t.type : a.type;
    const inT = a.side === "out" ? (t ? t.type : null) : a.type;
    return a.side === "out"
      ? { x1: ap.x, y1: ap.y, x2: end.x, y2: end.y, type: outT, toType: inT, state: st }
      : { x1: end.x, y1: end.y, x2: ap.x, y2: ap.y, type: outT, toType: inT, state: st };
  });
  const drafting = createMemo(() => !!anchor());

  const wireDown = (ed: GraphEdge) => (e: MouseEvent) => {
    if (e.button !== 0 || space) return;
    stopAtSurface(e);
    el.focus({ preventScroll: true });
    setWireSel(ed.id);
    setSel([]);
  };
  const center = (wx: number, wy: number) => {
    const c = vCur;
    setView({ ...c, x: size().w / 2 - wx * c.zoom, y: size().h / 2 - wy * c.zoom });
  };
  const onMove = (e: MouseEvent) => {
    const r = el.getBoundingClientRect();
    mouse = { x: e.clientX - r.left, y: e.clientY - r.top };
  };
  const onDbl = (e: MouseEvent) => {
    if (!props.library?.length || (e.target as Element).closest?.("[data-node-id], [data-graph-ui]")) return;
    const r = el.getBoundingClientRect();
    openSearch(e.clientX - r.left, e.clientY - r.top, null);
  };
  const keyUp = (e: KeyboardEvent) => {
    if (e.key === " ") releaseSpace();
  };
  const searchLibrary = () => {
    const s = search();
    const lib = props.library || [];
    return s?.from ? [REROUTE_TPL].concat(lib) : lib;
  };
  const searchFrom = (): NodeSearchFrom | null => {
    const f = search()?.from;
    return f ? { side: f.side, type: f.type } : null;
  };

  return (
    <div
      ref={el}
      tabIndex={0}
      data-node-canvas=""
      onMouseDown={onRootDown}
      onKeyDown={onKey}
      onKeyUp={keyUp}
      onBlur={releaseSpace}
      onContextMenu={(e) => e.preventDefault()}
      onMouseMove={onMove}
      onDblClick={onDbl}
      style={sx(
        {
          position: "relative",
          overflow: "hidden",
          outline: "none",
          userSelect: "none",
          backgroundColor: "var(--graph-bg)",
          ...background(),
          cursor: mode() === "pan" ? "grabbing" : mode() === "space" ? "grab" : "default",
        },
        props.style,
      )}
    >
      <div
        data-graph-world=""
        style={{
          position: "absolute",
          left: 0,
          top: 0,
          transform: `translate(${view().x}px, ${view().y}px) scale(${view().zoom})`,
          "transform-origin": "0 0",
        }}
      >
        <svg
          style={{ position: "absolute", left: 0, top: 0, width: "1px", height: "1px", overflow: "visible", "pointer-events": "none" }}
        >
          <For each={shownEdges()}>
            {(ed) => {
              const ends = createMemo(
                (prev: { a: { x: number; y: number }; b: { x: number; y: number } }) => {
                  const a = portPos(ed.from, "out");
                  const b = portPos(ed.to, "in");
                  return a && b ? { a, b } : prev;
                },
                { a: portPos(ed.from, "out") || { x: 0, y: 0 }, b: portPos(ed.to, "in") || { x: 0, y: 0 } },
              );
              const ft = () => pinOf(byId(), ed.from, "out")?.type;
              const tt = () => pinOf(byId(), ed.to, "in")?.type;
              const state = (): GraphWireState => {
                if (wireSel() === ed.id) return "selected";
                const ss = selSet();
                if (ss.has(ed.from.node) || ss.has(ed.to.node)) return "hot";
                return drafting() ? "dim" : "idle";
              };
              return (
                <GraphWire
                  id={ed.id}
                  x1={ends().a.x}
                  y1={ends().a.y}
                  x2={ends().b.x}
                  y2={ends().b.y}
                  type={ft()}
                  toType={tt()}
                  state={state()}
                  onMouseDown={wireDown(ed)}
                  onDblClick={(e) => insertReroute(ed, e)}
                />
              );
            }}
          </For>
        </svg>
        <For each={shownIds()}>
          {(id) => {
            const n = createMemo((prev: GraphNodeData) => byId().get(id) ?? prev, byId().get(id) as GraphNodeData);
            const L = createMemo((prev: NodeLayout) => layouts().get(id) ?? prev, layouts().get(id) as NodeLayout);
            const selected = () => selSet().has(id);
            const toggle = (c: boolean) => patchNode(id, (x) => ({ ...x, collapsed: c }));
            const field = (pid: string, val: unknown) =>
              patchNode(id, (x) => ({ ...x, inputs: (x.inputs || []).map((p) => (p.id === pid ? { ...p, value: val } : p)) }));
            return (
              <GraphNode
                node={n()}
                layout={L()}
                connected={conn()}
                selected={selected()}
                primary={primary() === id}
                lifted={mode() === "move" && selected()}
                portState={portStateFor(id)}
                onMouseDown={(e) => onNodeDown(id, e)}
                onPortMouseDown={(pid, side, e) => onPortDown(id, pid, side, e)}
                onToggleCollapse={toggle}
                onFieldChange={field}
              />
            );
          }}
        </For>
        <svg
          style={{
            position: "absolute",
            left: 0,
            top: 0,
            width: "1px",
            height: "1px",
            overflow: "visible",
            "pointer-events": "none",
            "z-index": 10,
          }}
        >
          <Show when={draftWire()}>
            {(w) => (
              <GraphWire
                id="draft"
                x1={w().x1}
                y1={w().y1}
                x2={w().x2}
                y2={w().y2}
                type={w().type}
                toType={w().toType}
                state={w().state}
              />
            )}
          </Show>
        </svg>
      </div>
      <Show when={box()}>
        {(b) => (
          <div
            data-graph-box=""
            style={sx({
              position: "absolute",
              left: `${Math.min(b().x0, b().x1)}px`,
              top: `${Math.min(b().y0, b().y1)}px`,
              width: `${Math.abs(b().x1 - b().x0)}px`,
              height: `${Math.abs(b().y1 - b().y0)}px`,
              border: "1px solid var(--accent)",
              background: "var(--accent-ring)",
              pointerEvents: "none",
              zIndex: 6,
            })}
          />
        )}
      </Show>
      <Show when={props.overlay}>
        <div data-graph-ui="" onMouseDown={stopAtSurface} style={sx({ position: "absolute", left: "10px", top: "10px", zIndex: 5 })}>
          {props.overlay}
        </div>
      </Show>
      <Show when={props.controls}>
        <div
          data-graph-ui=""
          onMouseDown={stopAtSurface}
          style={sx({
            position: "absolute",
            left: "10px",
            bottom: "10px",
            zIndex: 5,
            display: "flex",
            alignItems: "center",
            gap: "var(--gap-keys)",
            padding: "3px",
            background: "var(--surface-dock)",
            border: "1px solid var(--edge-sheet)",
            borderRadius: "var(--radius-panel)",
            boxShadow: "0 6px 16px rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.05)",
          })}
        >
          <IconKey glyph="−" size={17} tone="ghost" title="Zoom out" onClick={() => zoomAt(vCur.zoom / 1.25, size().w / 2, size().h / 2)} />
          <span
            title="Reset to 100%"
            onClick={() => zoomAt(1, size().w / 2, size().h / 2)}
            style={sx({
              minWidth: "38px",
              textAlign: "center",
              fontFamily: "var(--font-mono)",
              fontSize: "var(--text-meta)",
              color: "var(--ink-2)",
              cursor: "pointer",
            })}
          >
            {Math.round(view().zoom * 100)}%
          </span>
          <IconKey glyph="+" size={17} tone="ghost" title="Zoom in" onClick={() => zoomAt(vCur.zoom * 1.25, size().w / 2, size().h / 2)} />
          <span style={sx({ width: "1px", alignSelf: "stretch", margin: "2px 2px", background: "var(--rule)" })} />
          <IconKey
            glyph="⛶"
            size={17}
            tone="ghost"
            title={sel().length ? "Frame selection (F)" : "Frame all (Home)"}
            onClick={() => fit(selCur)}
          />
        </div>
      </Show>
      <Show when={props.minimap && graph().nodes.length && size().w}>
        <Minimap nodes={graph().nodes} layouts={layouts()} view={view()} size={size()} sel={selSet()} onCenter={center} />
      </Show>
      <Show when={search()}>
        {(s) => (
          <NodeSearch
            x={s().sx}
            y={s().sy}
            library={searchLibrary()}
            from={searchFrom()}
            threshold={props.searchThreshold}
            onPick={pickNode}
            onClose={closeSearch}
          />
        )}
      </Show>
    </div>
  );
}
