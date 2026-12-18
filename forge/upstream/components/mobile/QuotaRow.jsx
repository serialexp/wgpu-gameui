import React from "react";

// Quota / rate-limit row: label + % on one line, a sunken track with the used fill and a pace tick
// (how far through the window we are — fill past the tick means burning faster than the window
// refills), and a mono caption (resets in…, plan). Warn at 80%, danger at 95%, or when ahead of pace by > 25pt.
export function QuotaRow({ label, used = 0, pace, caption, format = v => Math.round(v * 100) + "%" }) {
  const u = Math.max(0, Math.min(1, used));
  const hot = u >= 0.95 ? "bad" : u >= 0.8 || (pace != null && u - pace > 0.25) ? "warn" : null;
  const fill = hot === "bad" ? "oklch(0.66 0.17 var(--hue-danger, 25))" : hot === "warn" ? "oklch(0.75 0.14 var(--hue-warn, 75))" : "var(--ink-icon)";
  const ink = hot === "bad" ? "oklch(0.75 0.15 var(--hue-danger, 25))" : hot === "warn" ? "oklch(0.8 0.13 var(--hue-warn, 75))" : "var(--ink-value)";
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "6px", padding: "10px 16px 12px", borderBottom: "1px solid rgba(0,0,0,0.6)", boxShadow: "0 1px 0 rgba(255,255,255,0.03)" }}>
      <div style={{ display: "flex", alignItems: "baseline", gap: "8px" }}>
        <span style={{ flex: 1, minWidth: 0, fontSize: "15px", color: "var(--ink-value)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{label}</span>
        <span style={{ fontFamily: "var(--font-mono)", fontSize: "14px", color: ink }}>{format(u)}</span>
      </div>
      <div role="meter" aria-valuenow={Math.round(u * 100)} aria-valuemin={0} aria-valuemax={100} style={{ position: "relative", height: "8px", borderRadius: "2px", background: "rgba(0,0,0,0.6)", boxShadow: "inset 0 1px 2px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.05)" }}>
        <div style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: u * 100 + "%", minWidth: u > 0 ? "3px" : 0, borderRadius: "2px", background: fill, boxShadow: "inset 0 1px 0 rgba(255,255,255,0.25)" }} />
        {pace != null ? <div title={"Window " + Math.round(pace * 100) + "% elapsed"} style={{ position: "absolute", left: "calc(" + Math.max(0, Math.min(1, pace)) * 100 + "% - 1px)", top: "-3px", bottom: "-3px", width: "2px", background: "var(--ink-row)", boxShadow: "0 0 0 1px rgba(0,0,0,0.7)" }} /> : null}
      </div>
      {caption ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "12px", color: "var(--ink-caption)" }}>{caption}</span> : null}
    </div>
  );
}
