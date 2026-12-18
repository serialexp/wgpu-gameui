import React from "react";
import { GraphPort } from "./GraphPort.jsx";
import { layoutNode, HEADER, REROUTE, portColor } from "./graphGeometry.js";
import { NumberField } from "../forms/NumberField.jsx";
import { Dropdown } from "../forms/Dropdown.jsx";
import { Checkbox } from "../forms/Checkbox.jsx";
import { Slider } from "../forms/Slider.jsx";

// A graph node: category-tinted 22px header (▾ collapses to the header; ports then merge to one
// stub per side), output rows, optional preview well, input rows. An unconnected input with a
// `field` edits its value inline; once wired, the field gives way to the bare label (the wire
// owns the value). Positioned absolutely at node.x / node.y in world space. Geometry comes from
// layoutNode(), so the host can place wires without measuring the DOM.
// Selected: accent edge; primary (last-picked): brighter edge + glow. lifted: deeper drop while moving.
const stop = e => e.stopPropagation();
const labelStyle = { flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", fontSize: "var(--text-row)", color: "var(--ink-row)", textShadow: "var(--carve)" };

function Field({ port, onChange }) {
  const lab = <span style={labelStyle}>{port.label}</span>;
  const box = c => <span data-field="" style={{ flex: "none", width: "56%" }}>{c}</span>;
  if (port.field === "number") return <>{lab}{box(<NumberField value={port.value != null ? port.value : 0} step={port.step != null ? port.step : 0.1} precision={port.precision != null ? port.precision : 2} min={port.min} max={port.max} onChange={onChange} />)}</>;
  if (port.field === "dropdown") return <>{lab}{box(<Dropdown options={port.options || []} value={port.value} onChange={onChange} />)}</>;
  if (port.field === "checkbox") return <span data-field=""><Checkbox checked={!!port.value} label={port.label} onChange={onChange} /></span>;
  if (port.field === "color") return <>{lab}<span data-field="" title={port.value} style={{ flex: "none", width: "56%", height: "14px", boxSizing: "border-box", borderRadius: "var(--radius)", border: "1px solid var(--well-border)", boxShadow: "inset 0 0 0 1px rgba(255,255,255,0.08)", background: port.value || "#808080" }}></span></>;
  if (port.field === "slider") {
    const v = port.value != null ? port.value : 0.5;
    return (
      <span data-field="" style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "2px" }}>
        <span style={{ display: "flex", alignItems: "center", height: "18px" }}>{lab}<span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-2)" }}>{v.toFixed(2)}</span></span>
        <Slider value={v} onChange={onChange} />
      </span>
    );
  }
  return lab;
}

// Reroute: a type-coloured dot sitting on its wire. Drag the dot to move it; its in/out nubs appear on hover
// (and while a wire is dragged over it) — drag a nub to wire, drop a wire on a nub to connect.
function Reroute({ node, L, connected, selected, primary, portState, onMouseDown, onPortMouseDown }) {
  const [h, setH] = React.useState(false);
  const t = ((node.outputs || [])[0] || {}).type || "any", c = portColor(t), W = REROUTE.w, H = REROUTE.h;
  const inC = !!(connected && connected.has("in:" + node.id + ":in")), outC = !!(connected && connected.has("out:" + node.id + ":out"));
  const ps = side => portState ? portState(side, side, t) : "idle";
  return (
    <div data-node-id={node.id} onMouseDown={onMouseDown} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)} title={"Reroute · " + t}
      style={{ position: "absolute", left: node.x + "px", top: node.y + "px", width: W + "px", height: H + "px", zIndex: selected ? 3 : 1, cursor: "move" }}>
      {inC || outC ? <span style={{ position: "absolute", left: inC ? 0 : W / 2 + "px", right: outC ? 0 : W / 2 + "px", top: H / 2 - 1 + "px", height: "2px", background: c, opacity: 0.82 }}></span> : null}
      <span style={{ position: "absolute", left: (W - 12) / 2 + "px", top: (H - 12) / 2 + "px", width: "12px", height: "12px", boxSizing: "border-box", borderRadius: "50%", background: c,
        border: "1px solid rgba(0,0,0,0.7)", boxShadow: selected ? "0 0 0 2px " + (primary ? "var(--accent-tick)" : "var(--accent)") + ", 0 0 0 4px var(--accent-ring)" : h ? "0 0 0 3px color-mix(in oklab, " + c + " 30%, transparent)" : "0 1px 3px rgba(0,0,0,0.6)" }}></span>
      {["in", "out"].map(side => {
        const s = ps(side), show = h || selected || s === "target" || s === "refused" || s === "hover";
        return <GraphPort key={side} type={t} connected={side === "in" ? inC : outC} state={s} nodeId={node.id} portId={side} side={side} title={side + " · " + t}
          onMouseDown={onPortMouseDown ? e => onPortMouseDown(side, side, e) : undefined}
          style={{ position: "absolute", left: (side === "in" ? 0 : W) - 4.5 + "px", top: H / 2 - 4.5 + "px", width: "9px", height: "9px", opacity: show ? (s === "dim" ? 0.3 : 1) : 0 }} />;
      })}
    </div>
  );
}

export function GraphNode({ node, layout, connected, selected = false, primary = false, lifted = false, portState, onMouseDown, onPortMouseDown, onToggleCollapse, onFieldChange, style }) {
  const L = layout || layoutNode(node, connected);
  if (node.kind === "reroute") return <Reroute node={node} L={L} connected={connected} selected={selected} primary={primary} portState={portState} onMouseDown={onMouseDown} onPortMouseDown={onPortMouseDown} />;
  const cat = node.category || "flow", collapsed = !!node.collapsed;
  const isConn = (side, p) => (connected && connected.has(side + ":" + node.id + ":" + p.id)) || !!p.connected;
  const ps = (side, p) => portState ? portState(side, p.id, p.type) : "idle";
  const [hk, setHk] = React.useState(false);
  const toggle = () => onToggleCollapse && onToggleCollapse(!collapsed);
  const edge = selected ? (primary ? "var(--accent-tick)" : "var(--accent)") : "var(--edge-sheet)";
  const stub = (side, list) => {
    if (!list.length) return null;
    const c = list.find(p => isConn(side, p)) || list[0];
    const pt = L.ports[side + ":" + c.id];
    return <GraphPort key={side} type={c.type} connected={list.some(p => isConn(side, p))} side={side} style={{ position: "absolute", left: pt.x - 7.5 + "px", top: pt.y - 7.5 + "px" }} />;
  };
  return (
    <div data-node-id={node.id} onMouseDown={onMouseDown}
      style={{ position: "absolute", left: node.x + "px", top: node.y + "px", width: L.w + "px", height: L.h + "px", boxSizing: "border-box", borderRadius: "var(--radius-panel)",
        background: "var(--surface-dock-opaque)", zIndex: primary ? 3 : selected ? 2 : 1, fontFamily: "var(--font-sans)", userSelect: "none",
        boxShadow: lifted ? "0 18px 40px rgba(0,0,0,0.7), 0 3px 8px rgba(0,0,0,0.55)" : "0 6px 18px rgba(0,0,0,0.55), 0 1px 3px rgba(0,0,0,0.5)", ...style }}>
      <div onDoubleClick={toggle}
        style={{ position: "absolute", left: 0, right: 0, top: 0, height: HEADER + "px", display: "flex", alignItems: "center", gap: "3px", padding: "0 8px 0 3px", boxSizing: "border-box",
          borderRadius: collapsed ? "var(--radius-panel)" : "var(--radius-panel) var(--radius-panel) 0 0",
          background: "linear-gradient(180deg, rgba(255,255,255,0.1), rgba(0,0,0,0.16)), var(--node-" + cat + ")",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.12)" + (collapsed ? "" : ", inset 0 -1px 0 #0a0b0d") }}>
        <span onMouseDown={stop} onClick={toggle} onMouseEnter={() => setHk(true)} onMouseLeave={() => setHk(false)} title={collapsed ? "Expand" : "Collapse"}
          style={{ flex: "none", width: "var(--key-header)", height: "var(--key-header)", display: "flex", alignItems: "center", justifyContent: "center", borderRadius: "var(--radius)", fontSize: "10px", cursor: "pointer",
            background: hk ? "rgba(255,255,255,0.1)" : "transparent", color: hk ? "var(--ink-value)" : "var(--ink-body-2)" }}>{collapsed ? "▸" : "▾"}</span>
        <span title={node.title} style={{ flex: 1, minWidth: 0, fontSize: "var(--text-row)", fontWeight: 500, color: "var(--ink-title)", textShadow: "var(--carve-deep)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{node.title}</span>
        {node.meta ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-body-2)" }}>{node.meta}</span> : null}
      </div>
      {L.rows.map(r => (
        <div key={r.side + r.port.id}
          style={{ position: "absolute", left: 0, right: 0, top: r.y + "px", height: r.h + "px", display: "flex", gap: "6px", boxSizing: "border-box",
            alignItems: r.field && r.port.field === "slider" ? "flex-start" : "center", justifyContent: r.side === "out" ? "flex-end" : "flex-start",
            padding: r.side === "out" ? "0 12px 0 8px" : (r.field && r.port.field === "slider" ? "2px" : "0") + " 8px 0 12px" }}>
          {r.field ? <Field port={r.port} onChange={v => onFieldChange && onFieldChange(r.port.id, v)} /> : <span style={{ ...labelStyle, flex: "none", maxWidth: "100%" }}>{r.port.label}</span>}
        </div>
      ))}
      {L.previewY != null ? (
        <div style={{ position: "absolute", left: "8px", right: "8px", top: L.previewY + "px", height: (node.previewHeight || 96) + "px", boxSizing: "border-box", overflow: "hidden",
          borderRadius: "var(--radius)", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset)", background: "#000" }}>{node.preview}</div>
      ) : null}
      {collapsed ? [stub("in", node.inputs || []), stub("out", node.outputs || [])] : L.rows.map(r => {
        const pt = L.ports[r.side + ":" + r.port.id];
        return <GraphPort key={"p" + r.side + r.port.id} type={r.port.type} connected={isConn(r.side, r.port)} state={ps(r.side, r.port)} nodeId={node.id} portId={r.port.id} side={r.side}
          title={r.port.label ? r.port.label + " · " + r.port.type : r.port.type}
          onMouseDown={onPortMouseDown ? e => onPortMouseDown(r.port.id, r.side, e) : undefined}
          style={{ position: "absolute", left: pt.x - 7.5 + "px", top: pt.y - 7.5 + "px" }} />;
      })}
      <div style={{ position: "absolute", inset: 0, borderRadius: "var(--radius-panel)", border: "1px solid " + edge, pointerEvents: "none",
        boxShadow: selected ? "0 0 0 1px " + (primary ? "var(--accent-glow)" : "var(--accent-ring)") : "inset 0 1px 0 rgba(255,255,255,0.04)" }}></div>
    </div>
  );
}
