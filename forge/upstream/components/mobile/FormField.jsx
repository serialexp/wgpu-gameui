import React from "react";

// Touch form field. Stacked: label over a full-width control, help under it. Inline: label (and help)
// left, a compact control (Switch, short Dropdown) right. Fields sit flat on the pane floor with
// the same seam as ListRow, so a ListSection of FormFields reads as one grouped list.
export function FormField({ label, help, error, inline = false, readout, children }) {
  const lab = <span style={{ display: "flex", alignItems: "baseline", gap: "8px", fontSize: "14px", fontWeight: 500, color: "var(--ink-row)" }}>
    {label}{readout != null ? <span style={{ marginLeft: "auto", fontFamily: "var(--font-mono)", fontSize: "12px", fontWeight: 400, color: "var(--ink-caption)" }}>{readout}</span> : null}</span>;
  const sub = error ? <span style={{ fontSize: "12.5px", lineHeight: 1.4, color: "var(--danger-text, oklch(0.75 0.14 25))" }}>{error}</span>
    : help ? <span style={{ fontSize: "12.5px", lineHeight: 1.4, color: "var(--ink-caption)", textWrap: "pretty" }}>{help}</span> : null;
  return (
    <div style={{ display: "flex", flexDirection: inline ? "row" : "column", alignItems: inline ? "center" : "stretch", gap: inline ? "16px" : "6px", minHeight: "44px", padding: "10px 16px", boxSizing: "border-box",
      borderBottom: "1px solid rgba(0,0,0,0.6)", boxShadow: "0 1px 0 rgba(255,255,255,0.03)" }}>
      {inline ? <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "4px" }}>{lab}{sub}</div> : lab}
      {inline ? <div style={{ flex: "none", display: "flex", alignItems: "center" }}>{children}</div> : <div style={{ display: "flex", flexDirection: "column" }}>{children}</div>}
      {inline ? null : sub}
    </div>
  );
}
