import React from "react";

export function Breadcrumb({ items = [], onSelect }) {
  const [hov, setHov] = React.useState(null);
  return (
    <div style={{ display: "flex", alignItems: "center", flexWrap: "wrap", gap: "2px", padding: "4px 6px", borderRadius: "var(--radius)", background: "rgba(0,0,0,0.36)", border: "1px solid var(--well-border)", boxShadow: "inset 0 2px 4px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.06)" }}>
      {items.map((c, i) => {
        const last = i === items.length - 1;
        return (
          <span key={i} style={{ display: "flex", alignItems: "center" }}>
            <span onClick={() => onSelect && onSelect(c, i)} onMouseEnter={() => setHov(i)} onMouseLeave={() => setHov(null)}
              style={{ padding: "2px 6px", borderRadius: "var(--radius)", fontSize: "11px", cursor: "pointer", whiteSpace: "nowrap", background: hov === i ? "rgba(255,255,255,0.09)" : "transparent",
                color: last ? "var(--ink-value)" : "var(--ink-glyph)", fontWeight: last ? 500 : 400 }}>{c}</span>
            {last ? null : <span style={{ padding: "0 1px", fontSize: "10px", color: "var(--ink-disabled-glyph)" }}>›</span>}
          </span>
        );
      })}
    </div>
  );
}
