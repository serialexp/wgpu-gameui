import React from "react";
import { useFocusRing, ringStyle, isActivate } from "../layout/focus.js";

// A latching pill key: up when off, held down in the well when on. Multi-select.
// Touch: the pill is drawn at --h-filter-chip; the outer span pads the tap area out to --hit-min.
export function FilterChip({ on = false, onChange, children }) {
  const [ring, fp] = useFocusRing();
  return (
    <span onClick={() => onChange && onChange(!on)} tabIndex={0} role="button" aria-pressed={on} {...fp}
      onKeyDown={e => { if (isActivate(e)) { e.preventDefault(); onChange && onChange(!on); } }}
      style={{ display: "inline-flex", alignItems: "center", justifyContent: "center", minHeight: "var(--hit-min)", minWidth: "var(--hit-min)", outline: "none" }}>
    <span style={{
      display: "inline-flex", alignItems: "center", boxSizing: "border-box", minHeight: "var(--h-filter-chip)", padding: "2px 9px 3px", borderRadius: "var(--radius-pill)", fontSize: "10.5px",
      cursor: "pointer", userSelect: "none", fontFamily: "var(--font-sans)",
      background: on ? "linear-gradient(180deg, var(--accent-chip-top), var(--accent-chip-bottom))" : "var(--key-face)",
      border: "1px solid rgba(0,0,0," + (on ? 0.65 : 0.5) + ")",
      boxShadow: on ? "inset 0 2px 4px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.07)" : "inset 0 1px 0 rgba(255,255,255,0.2), 0 1px 0 rgba(0,0,0,0.45)",
      color: on ? "var(--accent-chip-ink)" : "var(--ink-icon)", textShadow: "0 -1px 0 rgba(0,0,0,0.6)",
      ...ringStyle(ring),
    }}>{children}</span>
    </span>
  );
}
