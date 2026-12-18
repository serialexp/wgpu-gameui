import React from "react";

// Labelled meter for game stats and needs: label · sunken track · value. Colour only when it means something:
// neutral fill normally, warn below `low`, danger below `critical` (label and value turn danger too). Threshold ticks sit in the track.
// tone overrides: "neutral" | "good" | "warn" | "bad" | "accent".
const FILLS = {
  neutral: "linear-gradient(180deg, #cdd5dc, #959da5)", good: "linear-gradient(180deg, oklch(0.76 0.13 var(--hue-ok)), oklch(0.6 0.13 var(--hue-ok)))",
  warn: "linear-gradient(180deg, var(--warn-meta), var(--warn-chip-bottom))", bad: "linear-gradient(180deg, var(--danger-text), var(--danger-chip-bottom))",
  accent: "linear-gradient(180deg, var(--accent-fill-top), var(--accent-fill-bottom))",
};
export function StatBar({ label, value = 0, max = 1, low, critical, format, labelWidth = 72, showValue = true, tone, height = 6, title, onMouseEnter, onMouseLeave }) {
  const f = max > 0 ? Math.max(0, Math.min(1, value / max)) : 0;
  const st = tone || (critical != null && value < critical ? "bad" : low != null && value < low ? "warn" : "neutral");
  const fmt = format || (v => max === 1 ? Math.round(v * 100) + "%" : String(Math.round(v)));
  const tick = (t, c) => t == null || !(max > 0) ? null : <span style={{ position: "absolute", top: "-2px", bottom: "-2px", left: "calc(" + (t / max * 100) + "% - 0.5px)", width: "1px", background: c, opacity: 0.8 }} />;
  return (
    <div title={title} onMouseEnter={onMouseEnter} onMouseLeave={onMouseLeave}
      style={{ display: "grid", gridTemplateColumns: (label != null ? labelWidth + "px " : "") + "minmax(0,1fr)" + (showValue ? " auto" : ""), alignItems: "center", columnGap: "8px", minHeight: "18px" }}>
      {label != null ? <span style={{ fontSize: "var(--text-row)", color: st === "bad" ? "var(--danger-text)" : "var(--ink-row)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{label}</span> : null}
      <span style={{ position: "relative", height: height + "px", borderRadius: "var(--radius)", background: "var(--well)", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset-row)" }}>
        <span style={{ position: "absolute", left: 0, top: 0, bottom: 0, width: f * 100 + "%", background: FILLS[st] || FILLS.neutral, boxShadow: "inset 0 1px 0 rgba(255,255,255,0.28)", borderRadius: "var(--radius)" }} />
        {tick(low, "var(--warn-rule)")}{tick(critical, "var(--danger-rule)")}
      </span>
      {showValue ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", fontVariantNumeric: "tabular-nums", minWidth: "28px", textAlign: "right",
        color: st === "bad" ? "var(--danger-text)" : st === "warn" ? "var(--warn-meta)" : "var(--ink-2)" }}>{fmt(value)}</span> : null}
    </div>
  );
}
