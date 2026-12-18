import React from "react";
import { Key } from "../keys/Key.jsx";

// Anchored sheet with a stem — heavier than a tooltip, lighter than a modal; holds live controls.
export function Popover({ title, onClose, width = 212, children, style }) {
  return (
    <div style={{ position: "relative", width: width + "px", display: "flex", flexDirection: "column", borderRadius: "var(--radius)", zIndex: "var(--z-sheet)",
      background: "var(--surface-sheet)", backdropFilter: "var(--blur-sheet)", border: "1px solid var(--edge-sheet)", boxShadow: "0 16px 40px rgba(0,0,0,0.7), inset 0 1px 0 rgba(255,255,255,0.12)", ...style }}>
      <span style={{ position: "absolute", top: "-4px", left: "50%", marginLeft: "-4px", width: "7px", height: "7px", transform: "rotate(45deg)", background: "rgba(32,37,42,0.97)", borderLeft: "1px solid var(--edge-sheet)", borderTop: "1px solid var(--edge-sheet)" }} />
      {title ? (
        <span style={{ display: "flex", alignItems: "center", justifyContent: "space-between", padding: "7px 9px", borderBottom: "1px solid rgba(0,0,0,0.55)", boxShadow: "inset 0 -1px 0 rgba(255,255,255,0.05)" }}>
          <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-glyph)" }}>{title}</span>
          {onClose ? <Key tone="ghost" size={15} pad="0" travel={1} onClick={onClose}>×</Key> : null}
        </span>
      ) : null}
      <span style={{ display: "flex", flexDirection: "column", gap: "9px", padding: "9px" }}>{children}</span>
    </div>
  );
}
