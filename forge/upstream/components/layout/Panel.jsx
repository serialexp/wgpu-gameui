import React from "react";

// Grouped container on the app ground. Optional mono caption.
export function Panel({ title, aside, children, gap = 11, padding = 14, style }) {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: gap + "px", padding: padding + "px", borderRadius: "var(--radius-panel)",
      background: "var(--surface-card)", border: "1px solid rgba(0,0,0,0.55)", boxShadow: "var(--hi-card)", ...style }}>
      {title ? (
        <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
          <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: "var(--ink-caption)" }}>{title}</span>
          {aside ? <span style={{ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-caption)" }}>{aside}</span> : null}
        </div>
      ) : null}
      {children}
    </div>
  );
}
