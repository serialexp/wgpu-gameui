import React from "react";

// Shortcut display. "cap" = raised caps (the key IS the instruction: tooltips, cheat sheets).
// "flat" = mono footnote (menu rows, status bar). Never both in one row.
const FLAT_INK = { idle: "var(--ink-shortcut)", disabled: "var(--ink-disabled-key)", tooltip: "var(--ink-tip-hint)", accent: "var(--ink-on-accent-2)" };

export function Keycap({ keys = [], variant = "cap", context = "idle" }) {
  if (variant === "flat") {
    return <span style={{ fontFamily: "var(--font-mono)", fontSize: "10px", whiteSpace: "nowrap", color: FLAT_INK[context] || FLAT_INK.idle }}>{keys.join(" ")}</span>;
  }
  return (
    <span style={{ display: "inline-flex", alignItems: "center", gap: "var(--gap-chips)" }}>
      {keys.map((k, i) => (
        <span key={i} style={{
          display: "inline-flex", alignItems: "center", justifyContent: "center", minWidth: "18px", boxSizing: "border-box",
          padding: "2px 5px 3px", borderRadius: "var(--radius)", fontFamily: "var(--font-mono)", fontSize: "10px", lineHeight: 1,
          color: "var(--ink-menu)", background: "linear-gradient(180deg, rgba(255,255,255,0.17), rgba(255,255,255,0.06))",
          border: "1px solid rgba(0,0,0,0.6)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.22), 0 1px 0 rgba(0,0,0,0.5)",
        }}>{k}</span>
      ))}
    </span>
  );
}
