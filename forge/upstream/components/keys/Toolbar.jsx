import React from "react";
import { renderGlyph } from "./Icon.jsx";
import { Key } from "./Key.jsx";

// A strip of latching tool keys sunk in a well. One tool is held at a time.
export function Toolbar({ tools = [], value, onChange, vertical = false, tone = "default" }) {
  return (
    <div style={{
      display: "inline-flex", flexDirection: vertical ? "column" : "row", gap: "var(--gap-keys)", padding: "3px",
      borderRadius: "var(--radius-panel)", background: "var(--well)", border: "1px solid var(--well-border)",
      boxShadow: "inset 0 2px 4px rgba(0,0,0,0.55), 0 1px 0 rgba(255,255,255,0.06)",
    }}>
      {tools.map(t => t.separator
        ? <span key={t.id} style={vertical
            ? { height: "1px", margin: "2px 3px", background: "var(--rule)", boxShadow: "var(--rule-hi)" }
            : { width: "1px", margin: "3px 2px", background: "var(--rule)", boxShadow: "var(--rule-hi-v)" }} />
        : <Key key={t.id} tone={tone} hollow held={value === t.id} size={24} fontSize={12} title={t.title}
            onClick={() => onChange && onChange(t.id)}>{renderGlyph(t.glyph)}</Key>)}
    </div>
  );
}
