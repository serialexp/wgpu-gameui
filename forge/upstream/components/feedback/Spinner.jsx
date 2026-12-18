import React from "react";

export function Spinner({ size = 16 }) {
  return <span style={{ display: "block", width: size + "px", height: size + "px", boxSizing: "border-box", borderRadius: "50%", border: "2px solid rgba(255,255,255,0.12)", borderTopColor: "var(--accent-tick)", animation: "var(--motion-spin)" }} />;
}
