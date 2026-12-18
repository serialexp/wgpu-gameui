import React from "react";
import { useDrag } from "../forms/useDrag.js";

// Stops hang below the bar on a stem so they never cover the colour they set.
// Selected stop takes the white double ring. stops = [{ at: 0–1, color }].
export function GradientRamp({ stops = [], onChange, selected, onSelect }) {
  const bar = React.useRef(null);
  const dragI = React.useRef(null);
  const [, start] = useDrag(e => {
    if (dragI.current == null) return;
    const r = bar.current.getBoundingClientRect();
    const next = stops.map((s, i) => i === dragI.current ? { ...s, at: Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) } : s);
    onChange && onChange(next);
  });
  const sorted = stops.slice().sort((a, b) => a.at - b.at);
  const css = "linear-gradient(90deg, " + sorted.map(s => s.color + " " + (s.at * 100).toFixed(1) + "%").join(", ") + ")";
  return (
    <div ref={bar} style={{ position: "relative", paddingBottom: "13px" }}>
      <span style={{ display: "block", height: "18px", borderRadius: "var(--radius)", background: css, border: "1px solid var(--edge-sheet)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.18), 0 1px 0 rgba(255,255,255,0.06)" }} />
      {stops.map((s, i) => {
        const sel = selected === i;
        return (
          <span key={i} onMouseDown={e => { e.preventDefault(); dragI.current = i; onSelect && onSelect(i); start(e); }}
            style={{ position: "absolute", top: "14px", left: s.at * 100 + "%", marginLeft: "-6px", width: "12px", display: "flex", flexDirection: "column", alignItems: "center", cursor: "ew-resize" }}>
            <span style={{ width: "1px", height: "6px", background: sel ? "#f1f5f9" : "rgba(255,255,255,0.45)" }} />
            <span style={{ width: "10px", height: "10px", borderRadius: "var(--radius)", background: s.color, border: "1px solid rgba(0,0,0,0.7)",
              boxShadow: sel ? "0 0 0 1px #f1f5f9, 0 0 0 2px rgba(0,0,0,0.7)" : "inset 0 1px 0 rgba(255,255,255,0.3), 0 1px 2px rgba(0,0,0,0.6)" }} />
          </span>
        );
      })}
    </div>
  );
}
