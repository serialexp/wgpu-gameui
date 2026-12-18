import React from "react";

// Two lines: dark rule + light line beneath. Variants: rule, labelled, vertical, groove.
export function Separator({ variant = "rule", label }) {
  const h = { height: "1px", background: "var(--rule)", boxShadow: "var(--rule-hi)" };
  if (variant === "vertical") return <span style={{ width: "1px", alignSelf: "stretch", background: "var(--rule)", boxShadow: "var(--rule-hi-v)" }} />;
  if (variant === "groove") return <div style={{ height: "3px", borderRadius: "var(--radius)", background: "var(--well)", borderTop: "1px solid var(--rule)", boxShadow: "inset 0 1px 2px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.06)" }} />;
  if (variant === "labelled" || label) return (
    <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
      <span style={{ flex: 1, ...h }} />
      <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>{label}</span>
      <span style={{ flex: 1, ...h }} />
    </div>
  );
  return <div style={h} />;
}
