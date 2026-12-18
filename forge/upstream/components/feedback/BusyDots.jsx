import React from "react";

// The 0.15s per-dot stagger is load-bearing: without it the dots blink in unison.
export function BusyDots() {
  return (
    <span style={{ display: "flex", alignItems: "center", gap: "4px" }}>
      {[0, 1, 2].map(i => <span key={i} style={{ display: "block", width: "5px", height: "5px", borderRadius: "3px", background: "var(--accent-tick)", animation: "var(--motion-pulse)", animationDelay: i * 0.15 + "s" }} />)}
    </span>
  );
}
