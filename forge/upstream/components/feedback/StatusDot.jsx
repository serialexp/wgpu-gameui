import React from "react";

// Small lit dot for session / job state. Lit tones glow; active tones (running, waiting) breathe.
// off = empty socket. Reduced motion: no breathing.
const C = {
  idle: "oklch(0.62 0.01 250)",
  running: "var(--accent-tick)",
  waiting: "oklch(0.8 0.14 var(--hue-warn))",
  ok: "var(--ok)",
  error: "oklch(0.68 0.17 var(--hue-danger))",
};
const G = {
  idle: "transparent",
  running: "var(--accent-glow)",
  waiting: "oklch(0.8 0.14 var(--hue-warn) / 0.55)",
  ok: "var(--ok-glow)",
  error: "oklch(0.68 0.17 var(--hue-danger) / 0.55)",
};
let injected = false;
function inject() {
  if (injected || typeof document === "undefined") return; injected = true;
  const s = document.createElement("style");
  s.textContent = "@keyframes forge-dot-breathe{0%,100%{opacity:1}50%{opacity:.45}}@media (prefers-reduced-motion:reduce){[data-forge-dot]{animation:none!important}}";
  document.head.appendChild(s);
}

export function StatusDot({ tone = "idle", size = 7, pulse, title }) {
  React.useEffect(inject, []);
  const breathe = pulse != null ? pulse : tone === "running" || tone === "waiting";
  if (tone === "off") return <span title={title} role={title ? "img" : undefined} aria-label={title} style={{ display: "inline-block", flex: "none", width: size + "px", height: size + "px", boxSizing: "border-box", borderRadius: "50%",
    background: "var(--socket-fill)", border: "1px solid var(--socket-border)", boxShadow: "var(--socket-inset), var(--socket-rim)" }} />;
  const c = C[tone] || C.idle;
  return (
    <span title={title} role={title ? "img" : undefined} aria-label={title} data-forge-dot="" style={{ display: "inline-block", flex: "none", width: size + "px", height: size + "px", borderRadius: "50%", background: c,
      boxShadow: `inset 0 1px 0 rgba(255,255,255,0.35), 0 0 0 1px rgba(0,0,0,0.55), 0 0 ${Math.round(size * 0.9)}px ${G[tone] || "transparent"}`,
      animation: breathe ? "forge-dot-breathe 1.6s ease-in-out infinite" : "none" }} />
  );
}
