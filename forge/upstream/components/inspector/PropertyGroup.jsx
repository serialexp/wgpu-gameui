import React from "react";

// 21px group header: 7px chevron, mono label, right-aligned summary. Summary must read "—" when mixed.
export function PropertyGroup({ title, summary, defaultOpen = true, children }) {
  const [open, setOpen] = React.useState(defaultOpen);
  const [h, setH] = React.useState(false);
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "5px" }}>
      <div onClick={() => setOpen(!open)} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
        style={{ display: "flex", alignItems: "center", gap: "6px", height: "var(--h-panel-row)", padding: "0 3px", cursor: "pointer", userSelect: "none",
          background: h ? "rgba(255,255,255,0.05)" : "transparent", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.45)" }}>
        <span style={{ fontSize: "7px", color: "var(--ink-body-2)", display: "inline-block", transform: open ? "none" : "rotate(-90deg)" }}>▾</span>
        <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: "var(--ink-glyph)" }}>{title}</span>
        {summary != null ? <span style={{ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-disabled)" }}>{summary}</span> : null}
      </div>
      {open ? <div style={{ display: "flex", flexDirection: "column", gap: "4px" }}>{children}</div> : null}
    </div>
  );
}
