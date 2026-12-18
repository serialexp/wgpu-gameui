import React from "react";
import { portColor, wirePath } from "./graphGeometry.js";

// One connection, drawn as an SVG <g> — render inside an <svg>. Horizontal-tangent bezier,
// out-port (left) to in-port (right). Stroke = source type colour; an implicit conversion
// (toType ≠ type) fades to the target colour. A dark under-stroke keeps wires legible over grid and nodes.
// States: idle · hot (hovered, or an end node is selected) · selected (accent halo) · draft (dashed, in hand) ·
// refused (dashed danger — over an incompatible port) · dim. NodeCanvas inserts a reroute on double-click.
export function GraphWire({ id = "w", x1, y1, x2, y2, type = "float", toType, state = "idle", onMouseDown, onDoubleClick }) {
  const [h, setH] = React.useState(false);
  const st = state === "idle" && h ? "hot" : state;
  const d = wirePath(x1, y1, x2, y2);
  const a = portColor(type), b = portColor(toType || type);
  const grad = toType && toType !== type && st !== "refused";
  const gid = "gw-" + String(id).replace(/[^\w-]/g, "");
  const w = (type === "exec" ? 2.5 : 2) + (st === "hot" || st === "selected" ? 0.75 : 0);
  const dash = st === "draft" || st === "refused" ? "6 4" : undefined;
  return (
    <g style={{ opacity: st === "dim" ? 0.3 : st === "idle" ? 0.82 : 1 }}>
      {grad ? <defs><linearGradient id={gid} gradientUnits="userSpaceOnUse" x1={x1} y1={y1} x2={x2} y2={y2}><stop offset="0" style={{ stopColor: a }}></stop><stop offset="1" style={{ stopColor: b }}></stop></linearGradient></defs> : null}
      {st === "selected" ? <path d={d} style={{ fill: "none", stroke: "var(--accent)", strokeWidth: w + 5, strokeOpacity: 0.35, strokeLinecap: "round" }}></path> : null}
      <path d={d} style={{ fill: "none", stroke: "var(--wire-shadow)", strokeWidth: w + 2.5, strokeLinecap: "round", strokeDasharray: dash }}></path>
      <path d={d} style={{ fill: "none", stroke: st === "refused" ? "var(--danger-text)" : grad ? "url(#" + gid + ")" : a, strokeWidth: w, strokeLinecap: "round", strokeDasharray: dash }}></path>
      {onMouseDown ? <path d={d} onMouseDown={onMouseDown} onDoubleClick={onDoubleClick} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
        style={{ fill: "none", stroke: "transparent", strokeWidth: 12, pointerEvents: "stroke", cursor: "pointer" }}></path> : null}
    </g>
  );
}
