import React from "react";
import { GraphNode } from "./GraphNode.jsx";
import { GraphWire } from "./GraphWire.jsx";
import { IconKey } from "../keys/IconKey.jsx";
import { layoutNode, compatible, connectedPorts, typeReroutes, REROUTE, HEADER } from "./graphGeometry.js";
import { NodeSearch } from "./NodeSearch.jsx";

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
const MINZ = 0.25, MAXZ = 2;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const stop = e => e.stopPropagation();
const REROUTE_TPL = { type: "reroute", kind: "reroute", title: "Reroute", category: "flow" };
const pinOf = (g, ref, side) => { const n = g.nodes.find(x => x.id === ref.node); const p = n && (side === "in" ? n.inputs : n.outputs).find(x => x.id === ref.port); return p; };

function Minimap({ nodes, layouts, view, size, sel, onCenter }) {
  const MW = 176, MH = 112;
  if (!nodes.length || !size.w) return null;
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  nodes.forEach(n => { const L = layouts[n.id]; x0 = Math.min(x0, n.x); y0 = Math.min(y0, n.y); x1 = Math.max(x1, n.x + L.w); y1 = Math.max(y1, n.y + L.h); });
  const pad = 160; x0 -= pad; y0 -= pad; x1 += pad; y1 += pad;
  const s = Math.min(MW / (x1 - x0), MH / (y1 - y0));
  const ox = (MW - (x1 - x0) * s) / 2 - x0 * s, oy = (MH - (y1 - y0) * s) / 2 - y0 * s;
  const vx = -view.x / view.zoom, vy = -view.y / view.zoom, vw = size.w / view.zoom, vh = size.h / view.zoom;
  const down = e => {
    stop(e); e.preventDefault();
    const r = e.currentTarget.getBoundingClientRect();
    const go = ev => onCenter((ev.clientX - r.left - ox) / s, (ev.clientY - r.top - oy) / s);
    go(e);
    const up = () => { window.removeEventListener("mousemove", go); window.removeEventListener("mouseup", up); };
    window.addEventListener("mousemove", go); window.addEventListener("mouseup", up);
  };
  return (
    <div data-graph-ui="" onMouseDown={down} title="Drag to pan"
      style={{ position: "absolute", right: "10px", bottom: "10px", width: MW + "px", height: MH + "px", overflow: "hidden", cursor: "crosshair", borderRadius: "var(--radius-panel)",
        background: "var(--surface-dock)", border: "1px solid var(--edge-sheet)", boxShadow: "0 6px 16px rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.05)", zIndex: 5 }}>
      {nodes.map(n => { const L = layouts[n.id]; const on = sel.indexOf(n.id) >= 0; return (
        <span key={n.id} style={{ position: "absolute", left: ox + n.x * s + "px", top: oy + n.y * s + "px", width: Math.max(2, L.w * s) + "px", height: Math.max(2, L.h * s) + "px",
          background: on ? "var(--accent)" : "var(--node-" + (n.category || "flow") + ")", boxShadow: on ? "none" : "inset 0 0 0 1px rgba(255,255,255,0.08)" }}></span>); })}
      <span style={{ position: "absolute", left: ox + vx * s + "px", top: oy + vy * s + "px", width: vw * s + "px", height: vh * s + "px", boxSizing: "border-box",
        border: "1px solid var(--ink-glyph)", background: "rgba(255,255,255,0.04)", pointerEvents: "none" }}></span>
    </div>
  );
}

export function NodeCanvas({ graph: graphProp, defaultGraph, onGraphChange, selection: selProp, onSelectionChange, defaultView, onViewChange,
  minimap = true, controls = true, fitOnMount = true, overlay, library, searchThreshold = 12, style }) {
  const el = React.useRef(null);
  const cb = React.useRef({}); cb.current = { onGraphChange, onSelectionChange, onViewChange };
  const [gState, setGState] = React.useState(() => defaultGraph || { nodes: [], edges: [] });
  const graph = graphProp || gState;
  const gRef = React.useRef(graph); gRef.current = graph;
  const setGraph = g => { gRef.current = g; if (!graphProp) setGState(g); cb.current.onGraphChange && cb.current.onGraphChange(g); };
  const [sState, setSState] = React.useState([]);
  const sel = selProp || sState;
  const selRef = React.useRef(sel); selRef.current = sel;
  const setSel = s => { selRef.current = s; if (!selProp) setSState(s); cb.current.onSelectionChange && cb.current.onSelectionChange(s); };
  const [view, setViewS] = React.useState(defaultView || { x: 0, y: 0, zoom: 1 });
  const vRef = React.useRef(view);
  const setView = v => { vRef.current = v; setViewS(v); cb.current.onViewChange && cb.current.onViewChange(v); };
  const [size, setSize] = React.useState({ w: 0, h: 0 });
  const [mode, setMode] = React.useState(null);
  const [box, setBox] = React.useState(null);
  const [draft, setDraft] = React.useState(null);
  const [wireSel, setWireSel] = React.useState(null);
  const space = React.useRef(false);
  const [search, setSearch] = React.useState(null);
  const mRef = React.useRef(null);

  const conn = React.useMemo(() => connectedPorts(graph.edges), [graph.edges]);
  const typed = React.useMemo(() => typeReroutes(graph), [graph]);
  const tRef = React.useRef(typed); tRef.current = typed;
  const isReroute = id => { const n = gRef.current.nodes.find(x => x.id === id); return !!n && n.kind === "reroute"; };
  const layouts = React.useMemo(() => { const o = {}; graph.nodes.forEach(n => { o[n.id] = layoutNode(n, conn); }); return o; }, [graph.nodes, conn]);
  const layRef = React.useRef(layouts); layRef.current = layouts;
  const portPos = (ref, side) => { const n = graph.nodes.find(x => x.id === ref.node); const L = n && layouts[n.id]; const p = L && L.ports[side + ":" + ref.port]; return p ? { x: n.x + p.x, y: n.y + p.y } : null; };

  const track = (move, up) => {
    const u = e => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", u); up && up(e); };
    window.addEventListener("mousemove", move); window.addEventListener("mouseup", u);
  };
  const fit = ids => {
    const g = gRef.current, c = connectedPorts(g.edges), r = el.current.getBoundingClientRect();
    const ns = g.nodes.filter(n => !ids || !ids.length || ids.indexOf(n.id) >= 0);
    if (!ns.length || !r.width) return;
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    ns.forEach(n => { const L = layoutNode(n, c); x0 = Math.min(x0, n.x); y0 = Math.min(y0, n.y); x1 = Math.max(x1, n.x + L.w); y1 = Math.max(y1, n.y + L.h); });
    const pad = 56, z = clamp(Math.min((r.width - pad * 2) / (x1 - x0), (r.height - pad * 2) / (y1 - y0)), MINZ, 1);
    setView({ zoom: z, x: Math.round(r.width / 2 - (x0 + x1) / 2 * z), y: Math.round(r.height / 2 - (y0 + y1) / 2 * z) });
  };
  const zoomAt = (z, mx, my) => { const v = vRef.current; z = clamp(z, MINZ, MAXZ); setView({ zoom: z, x: mx - (mx - v.x) * z / v.zoom, y: my - (my - v.y) * z / v.zoom }); };

  React.useLayoutEffect(() => {
    const node = el.current;
    const ro = new ResizeObserver(() => setSize({ w: node.clientWidth, h: node.clientHeight }));
    ro.observe(node);
    if (fitOnMount && !defaultView) fit();
    const wheel = e => { if (e.target.closest && e.target.closest("[data-graph-ui]")) return; e.preventDefault(); const r = node.getBoundingClientRect(); zoomAt(vRef.current.zoom * Math.exp(-e.deltaY * 0.0015), e.clientX - r.left, e.clientY - r.top); };
    node.addEventListener("wheel", wheel, { passive: false });
    return () => { ro.disconnect(); node.removeEventListener("wheel", wheel); };
  }, []);

  const startPan = e => {
    e.preventDefault();
    const v0 = vRef.current, sx = e.clientX, sy = e.clientY;
    setMode("pan");
    track(ev => setView({ ...v0, x: v0.x + ev.clientX - sx, y: v0.y + ev.clientY - sy }), () => setMode(space.current ? "space" : null));
  };

  const onRootDown = e => {
    el.current.focus({ preventScroll: true });
    if (e.button === 1 || (e.button === 0 && (space.current || e.altKey))) return startPan(e);
    if (e.button !== 0) return;
    e.preventDefault();
    const r = el.current.getBoundingClientRect(), sx = e.clientX - r.left, sy = e.clientY - r.top;
    const add = e.shiftKey, tog = e.ctrlKey || e.metaKey, base = add || tog ? selRef.current : [];
    let moved = false;
    setWireSel(null);
    track(ev => {
      const x = ev.clientX - r.left, y = ev.clientY - r.top;
      if (!moved && Math.hypot(x - sx, y - sy) < 3) return;
      moved = true;
      setBox({ x0: sx, y0: sy, x1: x, y1: y });
      const v = vRef.current, wx0 = (Math.min(sx, x) - v.x) / v.zoom, wx1 = (Math.max(sx, x) - v.x) / v.zoom, wy0 = (Math.min(sy, y) - v.y) / v.zoom, wy1 = (Math.max(sy, y) - v.y) / v.zoom;
      const hits = gRef.current.nodes.filter(n => { const L = layRef.current[n.id]; return n.x < wx1 && n.x + L.w > wx0 && n.y < wy1 && n.y + L.h > wy0; }).map(n => n.id);
      setSel(tog ? base.filter(id => hits.indexOf(id) < 0).concat(hits.filter(id => base.indexOf(id) < 0)) : base.concat(hits.filter(id => base.indexOf(id) < 0)));
    }, () => { setBox(null); if (!moved && !add && !tog) setSel([]); });
  };

  const onNodeDown = (id, e) => {
    if (e.button !== 0 || space.current || e.altKey) return;
    e.stopPropagation();
    el.current.focus({ preventScroll: true });
    setWireSel(null);
    const multi = e.shiftKey || e.ctrlKey || e.metaKey, cur = selRef.current;
    if (multi && cur.indexOf(id) >= 0) { setSel(cur.filter(x => x !== id)); return; }
    const s = multi ? cur.concat(id) : cur.indexOf(id) >= 0 ? cur.filter(x => x !== id).concat(id) : [id];
    setSel(s);
    if (e.target.closest && e.target.closest("[data-field]")) return;
    e.preventDefault();
    const p0 = {}; gRef.current.nodes.forEach(n => { if (s.indexOf(n.id) >= 0) p0[n.id] = { x: n.x, y: n.y }; });
    const sx = e.clientX, sy = e.clientY, z = vRef.current.zoom;
    let moved = false;
    track(ev => {
      if (!moved && Math.hypot(ev.clientX - sx, ev.clientY - sy) < 3) return;
      if (!moved) { moved = true; setMode("move"); }
      const dx = (ev.clientX - sx) / z, dy = (ev.clientY - sy) / z, g = gRef.current;
      setGraph({ ...g, nodes: g.nodes.map(n => p0[n.id] ? { ...n, x: Math.round(p0[n.id].x + dx), y: Math.round(p0[n.id].y + dy) } : n) });
    }, () => { setMode(null); if (!moved && !multi && s.length > 1) setSel([id]); });
  };

  const onPortDown = (nodeId, portId, side, e) => {
    if (e.button !== 0) return;
    e.stopPropagation(); e.preventDefault();
    el.current.focus({ preventScroll: true });
    const g = gRef.current, port = pinOf(tRef.current, { node: nodeId, port: portId }, side);
    let anchor = { node: nodeId, port: portId, side, type: side === "in" && isReroute(nodeId) ? "any" : port.type }, skip = null;
    const single = side === "in" ? port.type !== "exec" : port.type === "exec";
    if (single) {
      const ex = g.edges.find(ed => side === "in" ? ed.to.node === nodeId && ed.to.port === portId : ed.from.node === nodeId && ed.from.port === portId);
      if (ex) { skip = ex.id; const o = side === "in" ? ex.from : ex.to, os = side === "in" ? "out" : "in"; anchor = { node: o.node, port: o.port, side: os, type: os === "in" && isReroute(o.node) ? "any" : pinOf(tRef.current, o, os).type }; }
    }
    const r = el.current.getBoundingClientRect();
    const at = ev => { const v = vRef.current; return { x: (ev.clientX - r.left - v.x) / v.zoom, y: (ev.clientY - r.top - v.y) / v.zoom }; };
    const hit = ev => {
      const t = document.elementFromPoint(ev.clientX, ev.clientY), pe = t && t.closest ? t.closest("[data-port-id]") : null;
      if (!pe) return null;
      const tn = pe.getAttribute("data-node"), tp = pe.getAttribute("data-port-id"), ts = pe.getAttribute("data-side"), tt = pe.getAttribute("data-type");
      if (ts === anchor.side || (tn === anchor.node && tp === anchor.port)) return null;
      const ok = tn !== anchor.node && ((ts === "in" && isReroute(tn)) || anchor.side === "out" ? compatible(anchor.type, tt) : compatible(tt, anchor.type));
      return { node: tn, port: tp, side: ts, type: tt, ok };
    };
    let d = { anchor, skip, target: null, ...at(e) };
    setDraft(d);
    track(ev => { d = { ...d, ...at(ev), target: hit(ev) }; setDraft(d); }, ev => {
      const t = d.target, g2 = gRef.current;
      if (!t && !skip && library && library.length) { openSearch(ev.clientX - r.left, ev.clientY - r.top, { node: anchor.node, port: anchor.port, side: anchor.side, type: anchor.type }); return; }
      let edges = g2.edges.filter(x => x.id !== skip);
      if (t && t.ok) {
        const out = anchor.side === "out" ? anchor : t, inn = anchor.side === "out" ? t : anchor;
        const from = { node: out.node, port: out.port }, to = { node: inn.node, port: inn.port };
        edges = edges.filter(x => !(inn.type !== "exec" && x.to.node === to.node && x.to.port === to.port) && !(out.type === "exec" && x.from.node === from.node && x.from.port === from.port)
          && !(x.from.node === from.node && x.from.port === from.port && x.to.node === to.node && x.to.port === to.port));
        setGraph({ ...g2, edges: edges.concat({ id: "e" + Date.now().toString(36), from, to }) });
      } else if (skip) setGraph({ ...g2, edges });
      setDraft(null);
    });
  };

  const del = () => {
    const g = gRef.current;
    if (wireSel) { setGraph({ ...g, edges: g.edges.filter(x => x.id !== wireSel) }); setWireSel(null); return; }
    const ids = selRef.current;
    if (!ids.length) return;
    let edges = g.edges;
    g.nodes.forEach(n => {
      if (ids.indexOf(n.id) < 0 || n.kind !== "reroute") return;
      const inE = edges.find(x => x.to.node === n.id), outs = edges.filter(x => x.from.node === n.id);
      edges = edges.filter(x => x.to.node !== n.id && x.from.node !== n.id);
      if (inE) edges = edges.concat(outs.map(o => ({ id: o.id + "h", from: inE.from, to: o.to })));
    });
    setGraph({ nodes: g.nodes.filter(n => ids.indexOf(n.id) < 0), edges: edges.filter(x => ids.indexOf(x.from.node) < 0 && ids.indexOf(x.to.node) < 0) });
    setSel([]);
  };
  const onKey = e => {
    if (e.target !== el.current && /INPUT|TEXTAREA|SELECT/.test(e.target.tagName)) return;
    const k = e.key;
    if (k === " ") { e.preventDefault(); if (!space.current) { space.current = true; setMode(m => m || "space"); } }
    else if (k === "f" || k === "F") fit(selRef.current);
    else if (k === "Home") fit();
    else if ((e.ctrlKey || e.metaKey) && (k === "a" || k === "A")) { e.preventDefault(); setSel(gRef.current.nodes.map(n => n.id)); }
    else if (k === "Delete" || k === "Backspace") { e.preventDefault(); del(); }
    else if (k === "Escape") { setSel([]); setWireSel(null); }
    else if (k === "Tab" && library && library.length) { e.preventDefault(); const m = mRef.current || { x: size.w / 2, y: size.h / 2 }; openSearch(m.x, m.y, null); }
  };
  const releaseSpace = () => { space.current = false; setMode(m => m === "space" ? null : m); };
  const openSearch = (sx, sy, from) => {
    const v = vRef.current;
    setSearch({ sx, sy, wx: (sx - v.x) / v.zoom, wy: (sy - v.y) / v.zoom, from });
  };
  const closeSearch = () => { setSearch(null); setDraft(null); el.current && el.current.focus({ preventScroll: true }); };
  const pickNode = (tpl, portId) => {
    const s = search, g = gRef.current, a = s.from, id = (tpl.type || "node") + "_" + Date.now().toString(36);
    const node = tpl.kind === "reroute" ? { id, kind: "reroute", x: 0, y: 0 }
      : { ...tpl, id, inputs: (tpl.inputs || []).map(p => ({ ...p })), outputs: (tpl.outputs || []).map(p => ({ ...p })) };
    const pk = a && portId ? (a.side === "out" ? "in:" : "out:") + portId : null;
    const L = layoutNode(node, new Set(pk ? [pk.replace(":", ":" + id + ":")] : []));
    const pp = pk ? L.ports[pk] : null;
    node.x = Math.round(pp ? s.wx - pp.x : s.wx);
    node.y = Math.round(s.wy - (pp ? pp.y : HEADER / 2));
    let edges = g.edges;
    if (pp) edges = edges.concat({ id: "e" + Date.now().toString(36), from: a.side === "out" ? { node: a.node, port: a.port } : { node: id, port: portId }, to: a.side === "out" ? { node: id, port: portId } : { node: a.node, port: a.port } });
    setGraph({ nodes: g.nodes.concat(node), edges });
    setSel([id]);
    closeSearch();
  };
  const insertReroute = (ed, e) => {
    e.stopPropagation();
    const r = el.current.getBoundingClientRect(), v = vRef.current, g = gRef.current, id = "r" + Date.now().toString(36);
    const x = Math.round((e.clientX - r.left - v.x) / v.zoom - REROUTE.w / 2), y = Math.round((e.clientY - r.top - v.y) / v.zoom - REROUTE.h / 2);
    setGraph({ nodes: g.nodes.concat({ id, kind: "reroute", x, y }),
      edges: g.edges.filter(q => q.id !== ed.id).concat({ id: ed.id + "i", from: ed.from, to: { node: id, port: "in" } }, { id: ed.id + "o", from: { node: id, port: "out" }, to: ed.to }) });
    setWireSel(null); setSel([id]);
  };
  const patchNode = (id, fn) => { const g = gRef.current; setGraph({ ...g, nodes: g.nodes.map(n => n.id === id ? fn(n) : n) }); };

  const portState = n => (side, portId, type) => {
    if (!draft) return "idle";
    const a = draft.anchor, t = draft.target;
    if (a.node === n.id && a.port === portId && a.side === side) return "hover";
    if (t && t.node === n.id && t.port === portId && t.side === side) return t.ok ? "target" : "refused";
    if (side === a.side || n.id === a.node) return "dim";
    if (n.kind === "reroute" && side === "in") return "idle";
    return (a.side === "out" ? compatible(a.type, type) : compatible(type, a.type)) ? "idle" : "dim";
  };

  const v = view, primary = sel[sel.length - 1];
  const g1 = 20 * v.zoom, g5 = 100 * v.zoom, bp = v.x + "px " + v.y + "px";
  const minorOn = v.zoom >= 0.5;
  const bgImg = ["linear-gradient(var(--graph-grid-major) 1px, transparent 1px)", "linear-gradient(90deg, var(--graph-grid-major) 1px, transparent 1px)"]
    .concat(minorOn ? ["linear-gradient(var(--graph-grid-minor) 1px, transparent 1px)", "linear-gradient(90deg, var(--graph-grid-minor) 1px, transparent 1px)"] : []);
  const bgSize = [g5 + "px " + g5 + "px", g5 + "px " + g5 + "px"].concat(minorOn ? [g1 + "px " + g1 + "px", g1 + "px " + g1 + "px"] : []);

  let draftWire = null;
  if (draft) {
    const a = portPos(draft.anchor, draft.anchor.side), t = draft.target, tp = t && t.ok ? portPos(t, t.side) : null;
    const end = tp || { x: draft.x, y: draft.y };
    const st = t ? (t.ok ? "hot" : "refused") : "draft";
    const outT = draft.anchor.side === "out" ? draft.anchor.type : t ? t.type : draft.anchor.type;
    const inT = draft.anchor.side === "out" ? (t ? t.type : null) : draft.anchor.type;
    if (a) draftWire = draft.anchor.side === "out"
      ? <GraphWire id="draft" x1={a.x} y1={a.y} x2={end.x} y2={end.y} type={outT} toType={inT} state={st} />
      : <GraphWire id="draft" x1={end.x} y1={end.y} x2={a.x} y2={a.y} type={outT} toType={inT} state={st} />;
  }

  return (
    <div ref={el} tabIndex={0} onMouseDown={onRootDown} onKeyDown={onKey} onKeyUp={e => { if (e.key === " ") releaseSpace(); }} onBlur={releaseSpace} onContextMenu={e => e.preventDefault()}
      onMouseMove={e => { const r = el.current.getBoundingClientRect(); mRef.current = { x: e.clientX - r.left, y: e.clientY - r.top }; }}
      onDoubleClick={e => { if (!library || !library.length || (e.target.closest && e.target.closest("[data-node-id], [data-graph-ui]"))) return; const r = el.current.getBoundingClientRect(); openSearch(e.clientX - r.left, e.clientY - r.top, null); }}
      style={{ position: "relative", overflow: "hidden", outline: "none", userSelect: "none", backgroundColor: "var(--graph-bg)", backgroundImage: bgImg.join(", "), backgroundSize: bgSize.join(", "),
        backgroundPosition: bgImg.map(() => bp).join(", "), cursor: mode === "pan" ? "grabbing" : mode === "space" ? "grab" : "default", ...style }}>
      <div style={{ position: "absolute", left: 0, top: 0, transform: "translate(" + v.x + "px, " + v.y + "px) scale(" + v.zoom + ")", transformOrigin: "0 0" }}>
        <svg style={{ position: "absolute", left: 0, top: 0, width: 1, height: 1, overflow: "visible", pointerEvents: "none" }}>
          {graph.edges.map(ed => {
            if (draft && draft.skip === ed.id) return null;
            const a = portPos(ed.from, "out"), b = portPos(ed.to, "in");
            if (!a || !b) return null;
            const ft = (pinOf(typed, ed.from, "out") || {}).type, tt = (pinOf(typed, ed.to, "in") || {}).type;
            const hot = sel.indexOf(ed.from.node) >= 0 || sel.indexOf(ed.to.node) >= 0;
            return <GraphWire key={ed.id} id={ed.id} x1={a.x} y1={a.y} x2={b.x} y2={b.y} type={ft} toType={tt} state={wireSel === ed.id ? "selected" : hot ? "hot" : draft ? "dim" : "idle"}
              onMouseDown={e => { if (e.button !== 0 || space.current) return; e.stopPropagation(); el.current.focus({ preventScroll: true }); setWireSel(ed.id); setSel([]); }}
              onDoubleClick={e => insertReroute(ed, e)} />;
          })}
        </svg>
        {typed.nodes.map(n => (
          <GraphNode key={n.id} node={n} layout={layouts[n.id]} connected={conn} selected={sel.indexOf(n.id) >= 0} primary={primary === n.id} lifted={mode === "move" && sel.indexOf(n.id) >= 0}
            portState={portState(n)} onMouseDown={e => onNodeDown(n.id, e)} onPortMouseDown={(pid, side, e) => onPortDown(n.id, pid, side, e)}
            onToggleCollapse={c => patchNode(n.id, x => ({ ...x, collapsed: c }))}
            onFieldChange={(pid, val) => patchNode(n.id, x => ({ ...x, inputs: x.inputs.map(p => p.id === pid ? { ...p, value: val } : p) }))} />
        ))}
        <svg style={{ position: "absolute", left: 0, top: 0, width: 1, height: 1, overflow: "visible", pointerEvents: "none", zIndex: 10 }}>{draftWire}</svg>
      </div>
      {box ? <div style={{ position: "absolute", left: Math.min(box.x0, box.x1) + "px", top: Math.min(box.y0, box.y1) + "px", width: Math.abs(box.x1 - box.x0) + "px", height: Math.abs(box.y1 - box.y0) + "px",
        border: "1px solid var(--accent)", background: "var(--accent-ring)", pointerEvents: "none", zIndex: 6 }}></div> : null}
      {overlay ? <div data-graph-ui="" onMouseDown={stop} style={{ position: "absolute", left: "10px", top: "10px", zIndex: 5 }}>{overlay}</div> : null}
      {controls ? (
        <div data-graph-ui="" onMouseDown={stop} style={{ position: "absolute", left: "10px", bottom: "10px", zIndex: 5, display: "flex", alignItems: "center", gap: "var(--gap-keys)", padding: "3px",
          background: "var(--surface-dock)", border: "1px solid var(--edge-sheet)", borderRadius: "var(--radius-panel)", boxShadow: "0 6px 16px rgba(0,0,0,0.5), inset 0 1px 0 rgba(255,255,255,0.05)" }}>
          <IconKey glyph="−" size={17} tone="ghost" title="Zoom out" onClick={() => zoomAt(v.zoom / 1.25, size.w / 2, size.h / 2)} />
          <span title="Reset to 100%" onClick={() => zoomAt(1, size.w / 2, size.h / 2)}
            style={{ minWidth: "38px", textAlign: "center", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-2)", cursor: "pointer" }}>{Math.round(v.zoom * 100)}%</span>
          <IconKey glyph="+" size={17} tone="ghost" title="Zoom in" onClick={() => zoomAt(v.zoom * 1.25, size.w / 2, size.h / 2)} />
          <span style={{ width: "1px", alignSelf: "stretch", margin: "2px 2px", background: "var(--rule)" }}></span>
          <IconKey glyph="⛶" size={17} tone="ghost" title={sel.length ? "Frame selection (F)" : "Frame all (Home)"} onClick={() => fit(sel)} />
        </div>
      ) : null}
      {minimap ? <Minimap nodes={graph.nodes} layouts={layouts} view={v} size={size} sel={sel}
        onCenter={(wx, wy) => { const c = vRef.current; setView({ ...c, x: size.w / 2 - wx * c.zoom, y: size.h / 2 - wy * c.zoom }); }} /> : null}
      {search ? <NodeSearch x={search.sx} y={search.sy} library={search.from ? [REROUTE_TPL].concat(library) : library} from={search.from} threshold={searchThreshold} onPick={pickNode} onClose={closeSearch} /> : null}
    </div>
  );
}
