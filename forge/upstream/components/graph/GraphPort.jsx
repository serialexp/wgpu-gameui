import React from "react";
import { portColor } from "./graphGeometry.js";

// Typed socket. Colour = data type (dot and wire share it). Filled = connected, hollow ring = open.
// exec ports are arrowheads (control flow), everything else a 9px dot. The 15px hit box carries
// data-port-id / data-node / data-side / data-type so a host can hit-test with elementFromPoint.
// States: idle · hover (grows + type-colour halo) · target (valid drop under a dragged wire) ·
// refused (incompatible drop — danger rim) · dim (not a legal target for the wire in hand).
export function GraphPort({ type = "float", connected = false, state = "idle", nodeId, portId, side = "in", title, onMouseDown, style }) {
  const [h, setH] = React.useState(false);
  const st = state === "idle" && h && onMouseDown ? "hover" : state;
  const c = portColor(type), big = st === "hover" || st === "target", refused = st === "refused";
  const rim = refused ? "var(--danger-text)" : c;
  const S = big ? 11 : 9;
  const arrow = "polygon(0 0, 55% 0, 100% 50%, 55% 100%, 0 100%)";
  const dot = type === "exec" ? (
    <span style={{ position: "relative", width: S, height: S + 1, clipPath: arrow, background: rim, filter: big ? "brightness(1.15)" : undefined }}>
      {connected ? null : <span style={{ position: "absolute", inset: "2px", clipPath: arrow, background: "var(--port-hollow)" }}></span>}
    </span>
  ) : (
    <span style={{ width: S, height: S, boxSizing: "border-box", borderRadius: "50%", background: connected ? c : "var(--port-hollow)",
      border: connected ? (refused ? "1.5px solid var(--danger-text)" : "1px solid rgba(0,0,0,0.7)") : "2px solid " + rim,
      boxShadow: big ? "0 0 0 3px color-mix(in oklab, " + c + " 30%, transparent)" : refused ? "0 0 0 3px var(--danger-ring)" : "0 1px 2px rgba(0,0,0,0.6)" }}></span>
  );
  return (
    <span data-port-id={portId} data-node={nodeId} data-side={side} data-type={type} title={title}
      onMouseDown={onMouseDown} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
      style={{ width: "15px", height: "15px", display: "flex", alignItems: "center", justifyContent: "center", cursor: onMouseDown ? "crosshair" : "default", opacity: st === "dim" ? 0.3 : 1, ...style }}>
      {dot}
    </span>
  );
}
