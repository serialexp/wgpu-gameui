import React from "react";

export function Skeleton({ lines = ["90%", "70%", "48%"] }) {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "6px", padding: "9px", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "inset 0 2px 5px rgba(0,0,0,0.6)" }}>
      {lines.map((w, i) => <span key={i} style={{ display: "block", height: "9px", width: w, borderRadius: "var(--radius)", background: "linear-gradient(90deg, rgba(255,255,255,0.05) 0%, rgba(255,255,255,0.12) 50%, rgba(255,255,255,0.05) 100%)", backgroundSize: "180px 100%", animation: "var(--motion-shimmer)" }} />)}
    </div>
  );
}
