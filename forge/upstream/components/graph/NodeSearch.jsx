import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { compatible, portColor } from "./graphGeometry.js";
import { FIELD_H } from "../forms/wellStyle.js";

// Add-node popup at a canvas point. With `from` (a wire dropped on empty canvas) it lists only nodes
// with a compatible port on the far side, and names the port the wire will land on. Short lists
// (≤ threshold) show whole, grouped by category, no search field; longer ones get a focused search
// that filters and ranks as you type. ↑/↓ move · Enter adds · Esc / outside click closes.
const CAT = { input: "Input", texture: "Texture", color: "Color", math: "Math", vector: "Vector", shader: "Shader", output: "Output", event: "Events", flow: "Flow" };
const EDGE = 8;
const caption = { fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-label)" };

export function matchPort(tpl, from) {
  if (!from) return { ok: true, port: null };
  if (tpl.kind === "reroute") return { ok: true, port: from.side === "out" ? "in" : "out", type: from.type };
  const list = from.side === "out" ? tpl.inputs || [] : tpl.outputs || [];
  const ok = list.filter(p => from.side === "out" ? compatible(from.type, p.type) : compatible(p.type, from.type));
  const p = ok.find(q => q.type === from.type) || ok[0];
  return p ? { ok: true, port: p.id, label: p.label, type: p.type } : { ok: false };
}

function score(t, q) {
  const s = t.title.toLowerCase();
  if (s.startsWith(q)) return 0;
  if (s.split(/[\s/]+/).some(w => w.startsWith(q))) return 1;
  if (s.indexOf(q) >= 0) return 2;
  return ((t.tags || []).join(" ") + " " + (t.group || CAT[t.category] || "")).toLowerCase().indexOf(q) >= 0 ? 3 : -1;
}

function Hi({ text, q, on }) {
  const i = q ? text.toLowerCase().indexOf(q) : -1;
  if (i < 0) return text;
  return <>{text.slice(0, i)}<span style={{ color: on ? "var(--ink-on-accent)" : "var(--accent-tick)", fontWeight: 600 }}>{text.slice(i, i + q.length)}</span>{text.slice(i + q.length)}</>;
}

export function NodeSearch({ x = 0, y = 0, library = [], from, threshold = 12, onPick, onClose, style }) {
  const ref = React.useRef(null), inp = React.useRef(null), list = React.useRef(null);
  const close = React.useRef(onClose); close.current = onClose;
  const [q, setQ] = React.useState("");
  const [act, setAct] = React.useState(0);
  const [pos, setPos] = React.useState(null);
  const cands = React.useMemo(() => library.map(t => ({ t, m: matchPort(t, from) })).filter(c => c.m.ok), [library, from]);
  const searchable = cands.length > threshold;
  const query = searchable ? q.trim().toLowerCase() : "";
  const rows = React.useMemo(() => {
    if (query) return cands.map(c => ({ ...c, s: score(c.t, query) })).filter(c => c.s >= 0).sort((a, b) => a.s - b.s).map(c => ({ kind: "item", ...c }));
    const order = [], by = {};
    cands.forEach(c => { const g = c.t.kind === "reroute" ? "" : c.t.group || CAT[c.t.category] || "Other"; if (!by[g]) { by[g] = []; order.push(g); } by[g].push(c); });
    const out = [];
    order.forEach(g => { if (g) out.push({ kind: "head", label: g }); by[g].forEach(c => out.push({ kind: "item", ...c })); });
    return out;
  }, [cands, query]);
  const items = rows.filter(r => r.kind === "item");
  React.useEffect(() => setAct(0), [query]);
  React.useEffect(() => { const f = searchable ? inp.current : ref.current; f && f.focus({ preventScroll: true }); }, []);
  React.useEffect(() => {
    const d = e => { if (ref.current && !ref.current.contains(e.target)) close.current && close.current(); };
    window.addEventListener("mousedown", d);
    return () => window.removeEventListener("mousedown", d);
  }, []);
  React.useLayoutEffect(() => {
    const s = ref.current; if (!s) return;
    const par = s.offsetParent, W = par ? par.clientWidth : window.innerWidth, H = par ? par.clientHeight : window.innerHeight;
    const w = s.offsetWidth, h = s.offsetHeight;
    let l = x + w > W - EDGE ? x - w : x, t = y + h > H - EDGE ? y - h : y;
    setPos({ l: Math.max(EDGE, Math.min(l, W - w - EDGE)), t: Math.max(EDGE, Math.min(t, H - h - EDGE)) });
  }, [x, y, rows.length]);
  React.useEffect(() => {
    const L = list.current, r = L && L.querySelector('[data-i="' + act + '"]');
    if (!r) return;
    if (r.offsetTop < L.scrollTop) L.scrollTop = r.offsetTop - 4;
    else if (r.offsetTop + r.offsetHeight > L.scrollTop + L.clientHeight) L.scrollTop = r.offsetTop + r.offsetHeight - L.clientHeight + 4;
  }, [act]);
  const pick = c => onPick && onPick(c.t, c.m.port);
  const key = e => {
    e.stopPropagation();
    if (e.key === "ArrowDown") { e.preventDefault(); setAct(a => Math.min(items.length - 1, a + 1)); }
    else if (e.key === "ArrowUp") { e.preventDefault(); setAct(a => Math.max(0, a - 1)); }
    else if (e.key === "Enter") { e.preventDefault(); if (items[act]) pick(items[act]); }
    else if (e.key === "Escape" || e.key === "Tab") { e.preventDefault(); onClose && onClose(); }
  };
  let idx = -1;
  return (
    <div ref={ref} tabIndex={-1} data-graph-ui="" onKeyDown={key} onMouseDown={e => e.stopPropagation()} onDoubleClick={e => e.stopPropagation()}
      style={{ position: "absolute", left: (pos ? pos.l : x) + "px", top: (pos ? pos.t : y) + "px", visibility: pos ? "visible" : "hidden", width: "236px", zIndex: 20, outline: "none",
        display: "flex", flexDirection: "column", padding: "var(--pad-sheet)", borderRadius: "var(--radius)", fontFamily: "var(--font-sans)",
        background: "var(--surface-dropdown)", backdropFilter: "var(--blur-sheet)", border: "1px solid var(--edge-sheet)", boxShadow: "var(--shadow-dropdown)", ...style }}>
      <div style={{ display: "flex", alignItems: "center", gap: "6px", padding: "4px 8px 4px" }}>
        <span style={{ ...caption, flex: 1 }}>add node</span>
        {from ? <span style={{ display: "flex", alignItems: "center", gap: "5px", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-2)" }}>
          <span style={{ width: "7px", height: "7px", borderRadius: "50%", background: portColor(from.type) }}></span>{from.side === "out" ? "takes " : "gives "}{from.type}</span> : null}
      </div>
      {searchable ? (
        <div style={{ display: "flex", alignItems: "center", gap: "6px", height: FIELD_H, boxSizing: "border-box", margin: "0 2px 4px", padding: "0 8px", borderRadius: "var(--radius-search)",
          background: "var(--well-focus)", border: "1px solid var(--accent)", boxShadow: "var(--well-focus-ring)" }}>
          <span style={{ display: "flex", color: "var(--ink-muted)" }}><Icon name="magnifying-glass" size="var(--icon-key-sm)" /></span>
          <input ref={inp} type="text" value={q} placeholder={"Search " + cands.length + " nodes…"} onChange={e => setQ(e.target.value)}
            style={{ flex: 1, minWidth: 0, background: "transparent", border: "none", outline: "none", fontFamily: "var(--font-sans)", fontSize: "var(--text-body)", color: "var(--ink-value)" }} />
        </div>
      ) : null}
      <div ref={list} style={{ position: "relative", maxHeight: "300px", overflowY: "auto", scrollbarWidth: "thin", scrollbarColor: "rgba(255,255,255,0.18) transparent" }}>
        {rows.map((r, k) => {
          if (r.kind === "head") return <div key={"h" + k} style={{ ...caption, padding: k ? "7px 8px 2px" : "2px 8px 2px", color: "var(--ink-caption)" }}>{r.label}</div>;
          idx++;
          const i = idx, on = i === act, t = r.t, m = r.m;
          return (
            <div key={t.type || t.title} data-i={i} onMouseEnter={() => setAct(i)} onClick={() => pick(r)}
              style={{ display: "flex", alignItems: "center", gap: "7px", height: "var(--h-menu-row)", padding: "0 8px", borderRadius: "var(--radius)", cursor: "default",
                background: on ? "var(--accent)" : "transparent", boxShadow: on ? "var(--row-hover-inset)" : "none", color: on ? "var(--ink-on-accent)" : "var(--ink-menu)", fontSize: "var(--text-menu)" }}>
              {t.kind === "reroute"
                ? <span style={{ width: "8px", height: "8px", margin: "0 0 0 -1px", borderRadius: "50%", background: portColor(from ? from.type : "any"), boxShadow: "0 0 0 1px rgba(0,0,0,0.5)" }}></span>
                : <span style={{ width: "6px", height: "12px", borderRadius: "1px", background: "var(--node-" + (t.category || "flow") + ")", boxShadow: "inset 0 0 0 1px rgba(255,255,255,0.14)" }}></span>}
              <span style={{ flex: 1, minWidth: 0, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}><Hi text={t.title} q={query} on={on} /></span>
              {from && m.label ? <span style={{ display: "flex", alignItems: "center", gap: "4px", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: on ? "var(--ink-on-accent-2)" : "var(--ink-shortcut)" }}>
                {from.side === "out" ? "→ " : ""}{m.label}<span style={{ width: "6px", height: "6px", borderRadius: "50%", background: portColor(m.type), boxShadow: "0 0 0 1px rgba(0,0,0,0.4)" }}></span></span>
                : query ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: on ? "var(--ink-on-accent-2)" : "var(--ink-shortcut)" }}>{t.group || CAT[t.category]}</span> : null}
            </div>
          );
        })}
        {!items.length ? <div style={{ padding: "6px 8px 8px", fontSize: "var(--text-menu)", color: "var(--ink-dim)" }}>{query ? "No nodes match “" + q.trim() + "”" : "No node takes " + (from ? from.type : "this")}</div> : null}
      </div>
    </div>
  );
}
