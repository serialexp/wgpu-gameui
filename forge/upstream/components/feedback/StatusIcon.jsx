import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

const TONES = {
  info: { glyph: "info:bold", ink: "var(--accent-glyph)", label: "Info" },
  ok: { glyph: "check:bold", ink: "var(--ok)", label: "Success" },
  warn: { glyph: "exclamation-mark:bold", ink: "var(--warn-meta)", label: "Warning" },
  error: { glyph: "x:bold", ink: "var(--danger-text)", label: "Error" },
};

// Round raised badge carrying a tone glyph. Same edge + top highlight as Thumb/AssetGrid tiles.
export function StatusIcon({ tone = "info", size = 22, glyph, title }) {
  const t = TONES[tone] || TONES.info;
  return (
    <span role="img" aria-label={title || t.label} title={title} style={{ flex: "none", width: size + "px", height: size + "px", boxSizing: "border-box", borderRadius: "50%",
      display: "inline-flex", alignItems: "center", justifyContent: "center", fontSize: Math.round(size * 0.55) + "px", fontWeight: 700, lineHeight: 1, color: t.ink,
      background: "linear-gradient(180deg, rgba(255,255,255,0.1), rgba(255,255,255,0.02))", border: "1px solid var(--edge-hard)",
      boxShadow: "inset 0 1px 0 rgba(255,255,255,0.14), 0 1px 1px rgba(0,0,0,0.5)" }}>{renderGlyph(glyph || t.glyph, Math.round(size * 0.55) + "px")}</span>
  );
}
