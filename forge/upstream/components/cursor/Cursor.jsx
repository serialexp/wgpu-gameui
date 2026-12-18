import React from "react";
import { CURSORS, CURSOR_GROUPS, cursorUrl, cursorCss } from "./cursors.js";

// Draws a Forge cursor at (x, y) inside a positioned parent, hotspot on the point. For remote/multiplayer cursors,
// tutorial overlays, and placement feedback that follows the pointer (label chip). For the real OS pointer use the
// --cursor-* tokens or ForgeCursors.css(name, fill).
export function Cursor({ name = "default", x = 0, y = 0, colour, label, scale = 1, style }) {
  const c = CURSORS[name] || CURSORS["default"];
  const s = 32 * scale;
  const src = React.useMemo(() => cursorUrl(name, colour), [name, colour]);
  return (
    <div style={{ position: "absolute", left: x - c.hot[0] * scale + "px", top: y - c.hot[1] * scale + "px", width: s + "px", height: s + "px", pointerEvents: "none", zIndex: "var(--z-tooltip)", ...style }}>
      <img src={src} width={s} height={s} alt="" draggable={false} style={{ display: "block" }} />
      {label ? <span style={{ position: "absolute", left: (c.hot[0] + 14) * scale + "px", top: (c.hot[1] + 18) * scale + "px", whiteSpace: "nowrap",
        padding: "2px 6px", borderRadius: "var(--radius)", fontFamily: "var(--font-sans)", fontSize: "11px", fontWeight: 500, lineHeight: "15px",
        background: colour || "var(--surface-tooltip)", color: colour ? "#05070a" : "var(--ink-max)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "0 2px 6px rgba(0,0,0,0.45)" }}>{label}</span> : null}
    </div>
  );
}

export const ForgeCursors = { names: Object.keys(CURSORS), groups: CURSOR_GROUPS, hotspot: (n) => (CURSORS[n] || CURSORS["default"]).hot, css: cursorCss, url: cursorUrl };
