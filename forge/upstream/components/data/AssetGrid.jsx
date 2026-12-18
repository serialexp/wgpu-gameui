import React from "react";

// Thumbnail grid in a tall well. items = [{ id, label, icon, fill? }]. fill is sample content, not a token.
export function AssetGrid({ items = [], selected, onSelect, min = 82 }) {
  const [hov, setHov] = React.useState(null);
  return (
    <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(" + min + "px, 1fr))", gap: "7px", padding: "8px", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)" }}>
      {items.map(a => {
        const sel = selected === a.id, h = hov === a.id;
        return (
          <span key={a.id} onClick={() => onSelect && onSelect(a.id)} onMouseEnter={() => setHov(a.id)} onMouseLeave={() => setHov(null)}
            style={{ display: "flex", flexDirection: "column", gap: "5px", padding: "4px", borderRadius: "var(--radius)", cursor: "pointer", userSelect: "none",
              background: sel ? "var(--accent)" : h ? "rgba(255,255,255,0.06)" : "transparent", boxShadow: sel ? "var(--row-select-inset)" : "none" }}>
            <span style={{ display: "flex", alignItems: "center", justifyContent: "center", aspectRatio: "1 / 1", borderRadius: "var(--radius)", background: a.fill || "radial-gradient(circle at 30% 30%, #24505c, #0d1e26)",
              border: "1px solid var(--edge-hard)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.12), 0 1px 2px rgba(0,0,0,0.5)" }}>
              <span style={{ fontSize: "18px", color: "rgba(255,255,255,0.55)" }}>{a.icon || "◧"}</span>
            </span>
            <span style={{ fontSize: "10.5px", textAlign: "center", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", color: sel ? "var(--ink-on-accent)" : "var(--ink-row)" }}>{a.label}</span>
          </span>
        );
      })}
    </div>
  );
}
