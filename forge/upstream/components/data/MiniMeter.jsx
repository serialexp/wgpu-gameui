import React from "react";

// Row-scale meter: 30×5 sunken well + mono percentage. Turns amber at warnAt (default 80%).
export function MiniMeter({ value = 0, warnAt = 0.8, width = 30, label = true }) {
  const v = Math.max(0, Math.min(1, value || 0)), warn = v >= warnAt;
  const fill = warn ? "var(--warn-meta)" : "var(--accent)";
  return (
    <span style={{ display: "inline-flex", alignItems: "center", gap: "6px", flexShrink: 0 }}>
      <span style={{ position: "relative", width: width + "px", height: "5px", borderRadius: "1px", overflow: "hidden", background: "var(--well-deep)", border: "1px solid var(--well-border)",
        boxShadow: "var(--well-inset-row)", boxSizing: "content-box" }}>
        <span style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: v * 100 + "%", background: fill, boxShadow: "inset 0 1px 0 rgba(255,255,255,0.25)" }} />
      </span>
      {label ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", fontVariantNumeric: "tabular-nums", minWidth: "4ch", textAlign: "right", color: warn ? "var(--warn-meta)" : "var(--ink-glyph)" }}>{Math.round(v * 100)}%</span> : null}
    </span>
  );
}
