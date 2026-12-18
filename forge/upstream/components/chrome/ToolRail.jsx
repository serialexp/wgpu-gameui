import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { Tooltip } from "../feedback/Tooltip.jsx";

// Docked tool rail: a chrome band on the viewport's edge (not a well). Tools latch to accent;
// toggle items latch independently. Tooltip opens outward, away from the docked edge.
// Drag the grip to re-dock: the nearest edge of the parent (by X-shaped diagonal zones) wins, live.
const OUT = { left: "right", right: "left", top: "bottom", bottom: "top" };
const FLOW = { left: "row", right: "row-reverse", top: "column", bottom: "column-reverse" };
export function dockFlow(edge) { return FLOW[edge] || "row"; }

export function ToolRail({ tools = [], value, onChange, toggles = {}, onToggle, edge = "left", onEdgeChange, grip = true, style }) {
  const ref = React.useRef(null);
  const edgeRef = React.useRef(edge);
  edgeRef.current = edge;
  const [dragging, setDragging] = React.useState(false);
  const onGripDown = e => {
    if (!onEdgeChange || e.button !== 0) return;
    e.preventDefault();
    const host = ref.current && ref.current.parentElement;
    if (!host) return;
    setDragging(true);
    const move = ev => {
      const r = host.getBoundingClientRect();
      const x = (ev.clientX - r.left) / r.width, y = (ev.clientY - r.top) / r.height;
      const d = { left: x, right: 1 - x, top: y, bottom: 1 - y };
      const next = Object.keys(d).reduce((a, b) => d[a] <= d[b] ? a : b);
      if (next !== edgeRef.current) { edgeRef.current = next; onEdgeChange(next); }
    };
    const up = () => { setDragging(false); window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", up); };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };
  const vertical = edge === "left" || edge === "right";
  const border = "1px solid rgba(0,0,0,0.7)";
  const cast = { left: "2px 0 8px", right: "-2px 0 8px", top: "0 2px 8px", bottom: "0 -2px 8px" }[edge] + " rgba(0,0,0,0.35)";
  const lip = { left: "inset -1px 0 0", right: "inset 1px 0 0", top: "inset 0 -1px 0", bottom: "inset 0 1px 0" }[edge] + " rgba(255,255,255,0.05)";
  return (
    <div ref={ref} role="toolbar" aria-orientation={vertical ? "vertical" : "horizontal"} style={{
      position: "relative", display: "flex", flexDirection: vertical ? "column" : "row", alignItems: "center", gap: "2px",
      padding: "3px", flexShrink: 0, boxSizing: "border-box", zIndex: 20,
      background: vertical ? "var(--surface-toolbar-v)" : "var(--surface-toolbar)",
      [{ left: "borderRight", right: "borderLeft", top: "borderBottom", bottom: "borderTop" }[edge]]: border,
      boxShadow: lip + ", " + cast + (dragging ? ", inset 0 0 0 1px var(--accent-glow)" : ""), ...style,
    }}>
      {grip ? <span onPointerDown={onGripDown} title={onEdgeChange ? "Drag to dock" : undefined} style={{ display: "block", cursor: onEdgeChange ? (dragging ? "grabbing" : "grab") : "default", padding: vertical ? "3px 4px" : "4px 3px", backgroundClip: "content-box", touchAction: "none", flexShrink: 0, borderRadius: "1px", boxShadow: vertical ? "0 1px 0 rgba(0,0,0,0.5)" : "1px 0 0 rgba(0,0,0,0.5)",
        width: vertical ? "14px" : "3px", height: vertical ? "3px" : "14px", margin: vertical ? "2px 0 4px" : "0 4px 0 2px",
        background: "repeating-linear-gradient(" + (vertical ? "90deg" : "180deg") + ", " + (dragging ? "var(--accent-grip)" : "rgba(255,255,255,0.28)") + " 0 1px, transparent 1px 3px)" }} /> : null}
      {tools.map((t, i) => t.separator
        ? <span key={t.id || "sep" + i} style={vertical
            ? { alignSelf: "stretch", height: "1px", margin: "3px 3px", background: "var(--rule)", boxShadow: "var(--rule-hi)" }
            : { alignSelf: "stretch", width: "1px", margin: "3px 3px", background: "var(--rule)", boxShadow: "var(--rule-hi-v)" }} />
        : <Tooltip key={t.id} label={t.label || t.id} shortcut={t.shortcut} side={OUT[edge]}>
            <Key tone="latch" hollow size={24} fontSize={12} disabled={t.disabled}
              held={t.toggle ? !!toggles[t.id] : value === t.id}
              onClick={() => t.toggle ? onToggle && onToggle(t.id, !toggles[t.id]) : onChange && onChange(t.id)}>{renderGlyph(t.glyph)}</Key>
          </Tooltip>)}
    </div>
  );
}
