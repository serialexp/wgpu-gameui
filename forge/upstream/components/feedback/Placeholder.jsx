import React from "react";

const W = ["100%", "92%", "97%", "64%", "88%", "76%"];

// Authoring stand-in: marks where real content goes. Static (Skeleton is the animated loading state).
// kind="image": hatched well with a crossed frame and a mono caption. kind="text": flat bars.
export function Placeholder({ kind = "image", label, width = "100%", height, lines = 3, ratio = "16 / 9", round = false }) {
  if (kind === "text") return (
    <div role="img" aria-label={label || "Text placeholder"} style={{ width, display: "flex", flexDirection: "column", gap: "6px", padding: "2px 0" }}>
      {label ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "0.08em", textTransform: "uppercase", color: "var(--ink-dim)" }}>{label}</span> : null}
      {Array.from({ length: lines }, (_, i) => <span key={i} style={{ height: "6px", width: i === lines - 1 && lines > 1 ? "58%" : W[i % W.length], borderRadius: "1px", background: "rgba(255,255,255,0.07)", boxShadow: "inset 0 -1px 0 rgba(0,0,0,0.3)" }}></span>)}
    </div>
  );
  return (
    <div role="img" aria-label={label || "Image placeholder"} style={{ position: "relative", width, height, aspectRatio: height ? undefined : ratio, boxSizing: "border-box", overflow: "hidden",
      borderRadius: round ? "50%" : "var(--radius)", border: "1px dashed rgba(255,255,255,0.16)",
      background: "repeating-linear-gradient(135deg, rgba(255,255,255,0.035) 0 1px, transparent 1px 6px), var(--well-deep)", boxShadow: "var(--well-inset-tall)",
      display: "flex", alignItems: "center", justifyContent: "center" }}>
      <svg aria-hidden="true" width="100%" height="100%" preserveAspectRatio="none" style={{ position: "absolute", inset: 0 }}>
        <line x1="0" y1="0" x2="100%" y2="100%" stroke="rgba(255,255,255,0.06)" strokeWidth="1"></line>
        <line x1="100%" y1="0" x2="0" y2="100%" stroke="rgba(255,255,255,0.06)" strokeWidth="1"></line>
      </svg>
      {label !== "" ? <span style={{ position: "relative", padding: "2px 6px", borderRadius: "2px", background: "rgba(0,0,0,0.55)", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "0.08em", textTransform: "uppercase", color: "var(--ink-caption)", whiteSpace: "nowrap" }}>{label || "Image"}</span> : null}
    </div>
  );
}
