import React from "react";
import { FieldLabel } from "./FieldLabel.jsx";

// Determinate fill, or indeterminate: a 34% sweep stepped from a 120ms clock (not a CSS animation).
export function ProgressBar({ label, value, indeterminate = false }) {
  const [tick, setTick] = React.useState(0);
  React.useEffect(() => {
    if (!indeterminate) return;
    const id = setInterval(() => setTick(t => t + 1), 120);
    return () => clearInterval(id);
  }, [indeterminate]);
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "6px" }}>
      {label ? <FieldLabel value={indeterminate ? null : Math.round((value || 0) * 100) + "%"}>{label}</FieldLabel> : null}
      <div style={{ position: "relative", height: "7px", borderRadius: "var(--radius)", background: "rgba(0,0,0,0.55)", border: "1px solid var(--edge-hard)",
        boxShadow: "inset 0 2px 4px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.06)", overflow: "hidden" }}>
        {indeterminate
          ? <div style={{ position: "absolute", top: 0, bottom: 0, width: "34%", left: (((tick * 3) % 134) - 34) + "%", background: "linear-gradient(90deg, transparent, var(--accent-sweep), transparent)", opacity: 0.85 }} />
          : <div style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: (value || 0) * 100 + "%", background: "linear-gradient(180deg, var(--accent-progress-top), var(--accent-progress-bottom))", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.35)" }} />}
      </div>
    </div>
  );
}
