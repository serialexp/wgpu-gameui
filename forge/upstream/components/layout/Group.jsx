import React from "react";

// Collapsible sub-panel with a mono caps header and a right-aligned count/summary.
export function Group({ title, summary, defaultOpen = true, children }) {
  const [open, setOpen] = React.useState(defaultOpen);
  return (
    <div style={{ borderRadius: "var(--radius-panel)", border: "1px solid var(--well-border)", background: "rgba(0,0,0,0.22)", boxShadow: "inset 0 1px 3px rgba(0,0,0,0.4), 0 1px 0 rgba(255,255,255,0.055)" }}>
      <div onClick={() => setOpen(!open)} style={{ display: "flex", alignItems: "center", gap: "7px", padding: "6px 9px", borderBottom: open ? "1px solid rgba(0,0,0,0.5)" : "none", boxShadow: open ? "inset 0 -1px 0 rgba(255,255,255,0.045)" : "none", cursor: "pointer", userSelect: "none" }}>
        <span style={{ fontSize: "7px", color: "var(--ink-body-2)", display: "inline-block", transform: open ? "rotate(90deg)" : "none" }}>▸</span>
        <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-glyph)" }}>{title}</span>
        {summary != null ? <span style={{ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-dim)" }}>{summary}</span> : null}
      </div>
      {open ? <div style={{ display: "flex", flexDirection: "column", gap: "8px", padding: "9px" }}>{children}</div> : null}
    </div>
  );
}
