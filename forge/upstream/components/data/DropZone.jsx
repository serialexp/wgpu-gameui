import React from "react";

// Drop targets outline rather than fill, so the content underneath stays readable.
export function DropZone({ active = false, children, width = 124, height = 78 }) {
  return (
    <div style={{ width: width + "px", height: height + "px", display: "flex", alignItems: "center", justifyContent: "center", textAlign: "center", padding: "8px", boxSizing: "border-box", borderRadius: "var(--radius)",
      background: active ? "oklch(0.74 0.11 var(--hue-accent) / 0.1)" : "rgba(0,0,0,0.3)", border: "1px dashed " + (active ? "var(--accent-tick)" : "rgba(255,255,255,0.18)"),
      boxShadow: active ? "inset 0 0 0 1px oklch(0.74 0.11 var(--hue-accent) / 0.35)" : "none", fontSize: "11px", color: "var(--ink-glyph)" }}>{children}</div>
  );
}
