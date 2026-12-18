import React from "react";

// Sunken mono chip — stamped into the surface. Identical size in every context.
// tone = fixed state vocabulary; hue = any oklch hue angle for identity chips (model, project, owner).
const TONES = {
  draft: { bg: "linear-gradient(180deg, rgba(0,0,0,0.45), rgba(255,255,255,0.05))", ink: "var(--ink-chip)", border: "rgba(0,0,0,0.6)", sh: "var(--chip-inset-neutral)", ts: "var(--carve-deep)" },
  baked: { bg: "linear-gradient(180deg, var(--ok-chip-top), var(--ok-chip-bottom))", ink: "var(--ok-chip-ink)" },
  stale: { bg: "linear-gradient(180deg, var(--warn-chip-top), var(--warn-chip-bottom))", ink: "var(--warn-chip-ink)" },
  error: { bg: "linear-gradient(180deg, var(--danger-chip-top), var(--danger-chip-bottom))", ink: "var(--danger-chip-ink)", border: "rgba(0,0,0,0.7)", sh: "inset 0 1px 3px rgba(0,0,0,0.55), 0 1px 0 rgba(255,255,255,0.07)" },
  live: { bg: "linear-gradient(180deg, var(--live-top), var(--live-bottom))", ink: "var(--live-ink)" },
};

export function Badge({ tone = "draft", hue, caps, icon, children, title }) {
  const t = hue != null
    ? { bg: `linear-gradient(180deg, oklch(0.36 0.06 ${hue}), oklch(0.44 0.08 ${hue}))`, ink: `oklch(0.9 0.08 ${hue})` }
    : TONES[tone] || TONES.draft;
  const upper = caps != null ? caps : hue == null;
  return (
    <span title={title} style={{ display: "inline-flex", alignItems: "center", gap: "5px", padding: "1px 7px 2px", borderRadius: "var(--radius)", fontFamily: "var(--font-mono)", fontSize: upper ? "9px" : "9.5px",
      letterSpacing: upper ? "var(--track-badge)" : 0, textTransform: upper ? "uppercase" : "none", whiteSpace: "nowrap", background: t.bg, border: "1px solid " + (t.border || "var(--edge-hard)"),
      boxShadow: t.sh || "var(--chip-inset)", color: t.ink, textShadow: t.ts || "0 -1px 0 rgba(0,0,0,0.6)" }}>
      {icon ? <span style={{ fontSize: "8px" }}>{icon}</span> : null}{children}
    </span>
  );
}
