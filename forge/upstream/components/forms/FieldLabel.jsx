import React from "react";

export function FieldLabel({ children, value, style }) {
  return (
    <span style={{ display: "flex", justifyContent: "space-between", gap: "8px", fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)",
      letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-label)", ...style }}>
      <span>{children}</span>
      {value != null ? <span style={{ color: "var(--ink-2)" }}>{value}</span> : null}
    </span>
  );
}
