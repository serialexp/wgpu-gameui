import React from "react";
import { useFocusRing, ringStyle, isActivate } from "../layout/focus.js";

export function Switch({ on = false, onChange }) {
  const [ring, fp] = useFocusRing();
  // Outer span pads the tap area to --hit-min; the track is drawn at --switch-w × --switch-h.
  return (
    <span onClick={() => onChange && onChange(!on)} tabIndex={0} role="switch" aria-checked={on} {...fp}
      onKeyDown={e => { if (isActivate(e)) { e.preventDefault(); onChange && onChange(!on); } }}
      style={{ display: "inline-flex", alignItems: "center", justifyContent: "center", minHeight: "var(--hit-min)", minWidth: "var(--hit-min)", outline: "none", cursor: "pointer" }}>
    <span style={{
      display: "inline-flex", alignItems: "center", width: "var(--switch-w)", height: "var(--switch-h)", padding: "1px", boxSizing: "border-box",
      borderRadius: "calc(var(--switch-h) / 2)", cursor: "pointer", justifyContent: on ? "flex-end" : "flex-start",
      background: on ? "var(--accent-switch)" : "rgba(0,0,0,0.5)", border: "1px solid var(--edge-hard)", boxShadow: "inset 0 1px 3px rgba(0,0,0,0.5)",
      ...ringStyle(ring),
    }}>
      <span style={{ display: "block", width: "calc(var(--switch-h) - 4px)", height: "calc(var(--switch-h) - 4px)", borderRadius: "50%", background: "linear-gradient(180deg, #ffffff, #c6ced5)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.9), 0 1px 2px rgba(0,0,0,0.6)" }} />
    </span>
    </span>
  );
}
