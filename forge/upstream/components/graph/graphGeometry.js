// Shared node-graph geometry. Layout is computed, never measured, so wires, hit tests,
// fit and the minimap all agree with what GraphNode draws.
export const NODE_W = 176;
export const HEADER = 22;
export const ROW = 22;
export const PAD_T = 4;
export const PAD_B = 6;
export const FIELD_ROW = { number: 28, dropdown: 28, slider: 36, checkbox: 22, color: 22 };
export const PORT_TYPES = ["float", "int", "bool", "vector", "color", "texture", "shader", "string", "object", "exec", "any"];
export const portColor = t => "var(--port-" + (PORT_TYPES.indexOf(t) >= 0 ? t : "any") + ")";

// Implicit conversions a wire may carry (out → in). Mismatched pairs draw as a two-colour gradient.
const CONVERT = { float: ["int", "bool", "vector", "color"], int: ["float", "bool", "vector"], bool: ["float", "int"], color: ["vector", "float"], vector: ["color", "float"], texture: ["color"] };
export function compatible(outT, inT) {
  if (outT === "exec" || inT === "exec") return outT === inT;
  if (outT === inT || outT === "any" || inT === "any") return true;
  return (CONVERT[outT] || []).indexOf(inT) >= 0;
}

export function connectedPorts(edges) {
  const s = new Set();
  (edges || []).forEach(e => { s.add("in:" + e.to.node + ":" + e.to.port); s.add("out:" + e.from.node + ":" + e.from.port); });
  return s;
}

export function layoutNode(node, conn) {
  if (node.kind === "reroute") return { w: REROUTE.w, h: REROUTE.h, ports: { "in:in": { x: 0, y: REROUTE.h / 2 }, "out:out": { x: REROUTE.w, y: REROUTE.h / 2 } }, rows: [], previewY: null };
  const w = node.width || NODE_W, ins = node.inputs || [], outs = node.outputs || [];
  const live = p => (conn && conn.has("in:" + node.id + ":" + p.id)) || !!p.connected;
  const ports = {};
  if (node.collapsed) {
    ins.forEach(p => { ports["in:" + p.id] = { x: 0, y: HEADER / 2 }; });
    outs.forEach(p => { ports["out:" + p.id] = { x: w, y: HEADER / 2 }; });
    return { w, h: HEADER, ports, rows: [], previewY: null };
  }
  const rows = [];
  let y = HEADER + PAD_T, previewY = null;
  outs.forEach(p => { rows.push({ side: "out", port: p, y, h: ROW, field: false }); ports["out:" + p.id] = { x: w, y: y + ROW / 2 }; y += ROW; });
  if (node.preview) { previewY = y + 3; y += (node.previewHeight || 96) + 7; }
  ins.forEach(p => {
    const field = !!p.field && !live(p);
    const h = field ? FIELD_ROW[p.field] || ROW : ROW;
    rows.push({ side: "in", port: p, y, h, field });
    ports["in:" + p.id] = { x: 0, y: y + (field && p.field === "slider" ? 11 : h / 2) };
    y += h;
  });
  return { w, h: y + PAD_B, ports, rows, previewY };
}

export function wirePath(x1, y1, x2, y2) {
  const d = Math.max(36, Math.abs(x2 - x1) * 0.5);
  return "M" + x1 + " " + y1 + " C" + (x1 + d) + " " + y1 + " " + (x2 - d) + " " + y2 + " " + x2 + " " + y2;
}

// Reroutes: pass-through dots ({ id, kind: "reroute", x, y }). They carry no stored ports — their type is
// inherited from whatever feeds them (walking back through chained reroutes), "any" when unfed.
export const REROUTE = { w: 22, h: 14 };
export function rerouteType(g, id, seen) {
  seen = seen || {};
  if (seen[id]) return "any";
  seen[id] = 1;
  const e = g.edges.find(x => x.to.node === id), n = e && g.nodes.find(x => x.id === e.from.node);
  if (!n) return "any";
  if (n.kind === "reroute") return rerouteType(g, n.id, seen);
  const p = (n.outputs || []).find(x => x.id === e.from.port);
  return p ? p.type : "any";
}
export function typeReroutes(g) {
  if (!g.nodes.some(n => n.kind === "reroute")) return g;
  return { ...g, nodes: g.nodes.map(n => {
    if (n.kind !== "reroute") return n;
    const t = rerouteType(g, n.id);
    return { ...n, inputs: [{ id: "in", type: t }], outputs: [{ id: "out", type: t }] };
  }) };
}
