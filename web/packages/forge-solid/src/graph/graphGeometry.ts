// Port of components/graph/graphGeometry.js (Forge DS snapshot 1797569150-6948).
//
// Shared node-graph geometry. Layout is computed, never measured, so wires, hit tests,
// fit and the minimap all agree with what GraphNode draws.

import type { GraphNodeData, GraphPortData } from "./GraphNode.tsx";
import type { GraphPortType } from "./GraphPort.tsx";

export const NODE_W = 176;
export const HEADER = 22;
export const ROW = 22;
export const PAD_T = 4;
export const PAD_B = 6;
export const FIELD_ROW: Record<string, number> = { number: 28, dropdown: 28, slider: 36, checkbox: 22, color: 22 };
export const PORT_TYPES: readonly GraphPortType[] = [
  "float",
  "int",
  "bool",
  "vector",
  "color",
  "texture",
  "shader",
  "string",
  "object",
  "exec",
  "any",
];
export const portColor = (t: string | undefined): string =>
  `var(--port-${t && (PORT_TYPES as readonly string[]).indexOf(t) >= 0 ? t : "any"})`;

// Implicit conversions a wire may carry (out → in). Mismatched pairs draw as a two-colour gradient.
const CONVERT: Record<string, string[]> = {
  float: ["int", "bool", "vector", "color"],
  int: ["float", "bool", "vector"],
  bool: ["float", "int"],
  color: ["vector", "float"],
  vector: ["color", "float"],
  texture: ["color"],
};
export function compatible(outT: string, inT: string): boolean {
  if (outT === "exec" || inT === "exec") return outT === inT;
  if (outT === inT || outT === "any" || inT === "any") return true;
  return (CONVERT[outT] || []).indexOf(inT) >= 0;
}

export interface GraphEdge {
  id: string;
  from: { node: string; port: string };
  to: { node: string; port: string };
}
export interface NodeGraph {
  nodes: GraphNodeData[];
  edges: GraphEdge[];
}

export function connectedPorts(edges: readonly GraphEdge[] | undefined): Set<string> {
  const s = new Set<string>();
  for (const e of edges || []) {
    s.add(`in:${e.to.node}:${e.to.port}`);
    s.add(`out:${e.from.node}:${e.from.port}`);
  }
  return s;
}

export interface NodeRow {
  side: "in" | "out";
  port: GraphPortData;
  y: number;
  h: number;
  field: boolean;
}
export interface NodeLayout {
  w: number;
  h: number;
  ports: Record<string, { x: number; y: number }>;
  rows: NodeRow[];
  previewY: number | null;
}

// Reroutes: pass-through dots ({ id, kind: "reroute", x, y }). They carry no stored ports — their type is
// inherited from whatever feeds them (walking back through chained reroutes), "any" when unfed.
export const REROUTE = { w: 22, h: 14 };

export function layoutNode(node: GraphNodeData, conn?: Set<string> | null): NodeLayout {
  if (node.kind === "reroute")
    return {
      w: REROUTE.w,
      h: REROUTE.h,
      ports: { "in:in": { x: 0, y: REROUTE.h / 2 }, "out:out": { x: REROUTE.w, y: REROUTE.h / 2 } },
      rows: [],
      previewY: null,
    };
  const w = node.width || NODE_W;
  const ins = node.inputs || [];
  const outs = node.outputs || [];
  const live = (p: GraphPortData) => !!conn?.has(`in:${node.id}:${p.id}`) || !!p.connected;
  const ports: Record<string, { x: number; y: number }> = {};
  if (node.collapsed) {
    for (const p of ins) ports[`in:${p.id}`] = { x: 0, y: HEADER / 2 };
    for (const p of outs) ports[`out:${p.id}`] = { x: w, y: HEADER / 2 };
    return { w, h: HEADER, ports, rows: [], previewY: null };
  }
  const rows: NodeRow[] = [];
  let y = HEADER + PAD_T;
  let previewY: number | null = null;
  for (const p of outs) {
    rows.push({ side: "out", port: p, y, h: ROW, field: false });
    ports[`out:${p.id}`] = { x: w, y: y + ROW / 2 };
    y += ROW;
  }
  if (node.preview) {
    previewY = y + 3;
    y += (node.previewHeight || 96) + 7;
  }
  for (const p of ins) {
    const field = !!p.field && !live(p);
    const h = field ? FIELD_ROW[p.field as string] || ROW : ROW;
    rows.push({ side: "in", port: p, y, h, field });
    ports[`in:${p.id}`] = { x: 0, y: y + (field && p.field === "slider" ? 11 : h / 2) };
    y += h;
  }
  return { w, h: y + PAD_B, ports, rows, previewY };
}

/** Horizontal control-point offset of a wire's bezier; a wire never strays further than this past its ends. */
export const wireReach = (x1: number, x2: number): number => Math.max(36, Math.abs(x2 - x1) * 0.5);

export function wirePath(x1: number, y1: number, x2: number, y2: number): string {
  const d = wireReach(x1, x2);
  return `M${x1} ${y1} C${x1 + d} ${y1} ${x2 - d} ${y2} ${x2} ${y2}`;
}

/** Lookups for walking reroute chains: node by id, and the first edge into each node. */
interface GraphIndex {
  node: Map<string, GraphNodeData>;
  into: Map<string, GraphEdge>;
}

function indexGraph(g: NodeGraph): GraphIndex {
  const node = new Map<string, GraphNodeData>();
  for (const n of g.nodes) if (!node.has(n.id)) node.set(n.id, n);
  const into = new Map<string, GraphEdge>();
  for (const e of g.edges) if (!into.has(e.to.node)) into.set(e.to.node, e);
  return { node, into };
}

function chainType(ix: GraphIndex, id: string, memo: Map<string, GraphPortType>): GraphPortType {
  // Walk back to the first non-reroute source; `memo` doubles as the cycle guard ("any" while open).
  const path: string[] = [];
  let cur = id;
  let t: GraphPortType = "any";
  for (;;) {
    const known = memo.get(cur);
    if (known !== undefined) {
      t = known;
      break;
    }
    memo.set(cur, "any");
    path.push(cur);
    const e = ix.into.get(cur);
    const n = e && ix.node.get(e.from.node);
    if (!e || !n) break;
    if (n.kind === "reroute") {
      cur = n.id;
      continue;
    }
    const p = (n.outputs || []).find((x) => x.id === e.from.port);
    t = p ? p.type : "any";
    break;
  }
  for (const k of path) memo.set(k, t);
  return t;
}

// Deviation: upstream finds each hop with Array.find over edges and nodes (O(N·E) for a graph of
// reroutes, run on every graph change); this indexes the graph once and memoises chains, O(N + E).
export function rerouteType(g: NodeGraph, id: string): GraphPortType {
  return chainType(indexGraph(g), id, new Map());
}

export function typeReroutes(g: NodeGraph): NodeGraph {
  if (!g.nodes.some((n) => n.kind === "reroute")) return g;
  const ix = indexGraph(g);
  const memo = new Map<string, GraphPortType>();
  return {
    ...g,
    nodes: g.nodes.map((n) => {
      if (n.kind !== "reroute") return n;
      const t = chainType(ix, n.id, memo);
      return { ...n, inputs: [{ id: "in", type: t }], outputs: [{ id: "out", type: t }] };
    }),
  };
}
