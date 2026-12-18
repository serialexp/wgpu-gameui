import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

const hueOf = s => { let h = 0; for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0; return h % 360; };
const initials = s => { const w = s.replace(/[^a-zA-Z0-9]+/g, " ").trim().split(" ").filter(Boolean); return (w.length > 1 ? w[0][0] + w[1][0] : (w[0] || "?").slice(0, 2)).toUpperCase(); };

// Leading visual for a row: a tiny tile that sits where the glyph would. Resolution order:
// src (image) → fill (sample paint) → color (swatch) → name (monogram on a hashed-hue plate) → glyph → slot.
// Every tile gets the same hard 1px edge + top highlight as AssetGrid tiles, so mixed rows line up.
export function Thumb({ src, fill, color, name, glyph, slot = false, size = 14, round = false, selected = false, title, fit = "cover" }) {
  const r = round ? "50%" : size >= 24 ? "3px" : "2px";
  const edge = selected ? "1px solid rgba(4,20,24,0.55)" : "1px solid var(--edge-hard)";
  const box = { width: size + "px", height: size + "px", flex: "none", boxSizing: "border-box", borderRadius: r, display: "inline-flex", alignItems: "center", justifyContent: "center", overflow: "hidden", position: "relative" };
  const lit = "inset 0 1px 0 rgba(255,255,255,0.14), 0 1px 1px rgba(0,0,0,0.45)";
  // Raised in both fits: the highlight/shade is an overlay on top of the image, so the photo can't paint over it.
  // contain = transparent icons: drawn inset on a raised plate instead of cropped edge-to-edge.
  const sheen = <span aria-hidden="true" style={{ position: "absolute", inset: 0, borderRadius: "inherit", pointerEvents: "none", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3), inset 1px 0 0 rgba(255,255,255,0.1), inset -1px 0 0 rgba(0,0,0,0.25), inset 0 -1px 0 rgba(0,0,0,0.45)" }}></span>;
  const plate = "linear-gradient(180deg, rgba(255,255,255,0.2), rgba(255,255,255,0.06) 55%, rgba(0,0,0,0.12)), #1d2328";
  // The image never reaches the bevel: cover keeps a 1px lip, contain a margin that scales with size.
  const pad = fit === "contain" ? Math.max(2, Math.round(size / 8)) : 1;
  if (src || fill) return <span title={title} style={{ ...box, border: edge, boxShadow: "0 1px 1px rgba(0,0,0,0.5)", background: fill || plate }}>
    {src ? <img src={src} alt="" draggable={false} style={{ position: "absolute", inset: pad + "px", width: "calc(100% - " + pad * 2 + "px)", height: "calc(100% - " + pad * 2 + "px)", objectFit: fit, display: "block", borderRadius: fit === "cover" ? "1px" : 0, filter: fit === "contain" ? "drop-shadow(0 1px 0.5px rgba(0,0,0,0.55))" : "none" }} /> : null}{sheen}</span>;
  if (color) return <span title={title} style={{ ...box, border: edge, boxShadow: lit, background: color }}></span>;
  if (name && !slot) {
    const h = hueOf(name);
    return <span title={title} style={{ ...box, border: edge, boxShadow: lit, background: "linear-gradient(180deg, oklch(0.46 0.06 " + h + "), oklch(0.36 0.05 " + h + "))",
      fontFamily: "var(--font-mono)", fontSize: Math.max(6.5, Math.round(size * 0.46)) + "px", fontWeight: 600, letterSpacing: "-0.02em", color: "oklch(0.93 0.04 " + h + ")", textShadow: "0 1px 0 rgba(0,0,0,0.35)" }}>{size < 12 ? initials(name)[0] : initials(name)}</span>;
  }
  if (glyph && !slot) return <span title={title} style={{ ...box, fontSize: Math.round(size * 0.72) + "px", color: selected ? "var(--ink-on-accent-2)" : "var(--ink-muted)" }}>{renderGlyph(glyph)}</span>;
  return <span title={title || "No image"} style={{ ...box, border: "1px dashed " + (selected ? "rgba(4,20,24,0.45)" : "rgba(255,255,255,0.16)"),
    background: "repeating-linear-gradient(135deg, rgba(255,255,255,0.05) 0 1px, transparent 1px 3px), var(--well-deep)" }}></span>;
}
