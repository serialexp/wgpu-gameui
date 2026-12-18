import React from "react";
import { Icon } from "../keys/Icon.jsx";

// A badge pinned to a world point projected to screen (x, y within the positioned parent).
// On screen: badge sits above the point on a 1px stem with a dot at the anchor. Off screen: clamps to the
// `bounds` edge inset by `margin` and grows an arrow pointing at where the point really is. Hover shows `label`.
const TONES = {
  warn: { bg: "linear-gradient(180deg, var(--warn-chip-bottom), var(--warn-chip-top))", ink: "var(--warn-chip-ink)", edge: "var(--warn-rule)" },
  danger: { bg: "linear-gradient(180deg, var(--danger-chip-bottom), var(--danger-chip-top))", ink: "var(--danger-chip-ink)", edge: "var(--danger-rule)" },
  ok: { bg: "linear-gradient(180deg, var(--ok-chip-bottom), var(--ok-chip-top))", ink: "var(--ok-chip-ink)", edge: "var(--ok)" },
  info: { bg: "rgba(16,20,24,0.86)", ink: "var(--ink-emph)", edge: "rgba(255,255,255,0.2)" },
};
export function WorldMarker({ x, y, bounds, margin = 16, icon = "warning", tone = "warn", label, detail, onClick, size = 20 }) {
  const [hot, setHot] = React.useState(false);
  const t = TONES[tone] || TONES.warn;
  const W = bounds ? bounds.width : Infinity, H = bounds ? bounds.height : Infinity;
  const off = x < margin || y < margin + size || x > W - margin || y > H - margin;
  const cx = off ? Math.max(margin, Math.min(W - margin, x)) : x, cy = off ? Math.max(margin, Math.min(H - margin, y)) : y;
  const ang = off ? Math.atan2(y - cy, x - cx) : 0;
  const bx = cx - size / 2, by = off ? cy - size / 2 : cy - size - 8;
  const tipLeft = cx < W / 2;
  return (
    <div style={{ position: "absolute", left: 0, top: 0, width: 0, height: 0, zIndex: hot ? "var(--z-tooltip)" : "var(--z-overlay)", pointerEvents: "none" }}>
      {!off ? <>
        <span style={{ position: "absolute", left: x - 0.5 + "px", top: y - 8 + "px", width: "1px", height: "8px", background: t.edge, boxShadow: "0 0 2px #000" }} />
        <span style={{ position: "absolute", left: x - 2 + "px", top: y - 2 + "px", width: "4px", height: "4px", borderRadius: "50%", background: t.edge, boxShadow: "0 0 0 1px rgba(0,0,0,0.7)" }} />
      </> : <span style={{ position: "absolute", left: cx + "px", top: cy + "px", width: 0, height: 0, transform: "rotate(" + ang + "rad)" }}>
        <span style={{ position: "absolute", left: size / 2 + 1 + "px", top: "-5px", width: 0, height: 0, borderTop: "5px solid transparent", borderBottom: "5px solid transparent", borderLeft: "7px solid " + t.edge, filter: "drop-shadow(0 0 1px #000)" }} />
      </span>}
      <button type="button" onClick={onClick} onMouseEnter={() => setHot(true)} onMouseLeave={() => setHot(false)} aria-label={label}
        style={{ position: "absolute", left: bx + "px", top: by + "px", width: size + "px", height: size + "px", padding: 0, pointerEvents: "auto", cursor: onClick ? "pointer" : "default",
          borderRadius: "var(--radius-panel)", border: "1px solid rgba(0,0,0,0.7)", background: t.bg, color: t.ink, display: "flex", alignItems: "center", justifyContent: "center",
          boxShadow: (hot ? "0 0 0 1px " + t.edge + ", " : "") + "inset 0 1px 0 rgba(255,255,255,0.18), 0 2px 6px rgba(0,0,0,0.5)" }}>
        <Icon name={icon} weight="fill" size={Math.round(size * 0.62)} />
      </button>
      {hot && label ? <div style={{ position: "absolute", top: by - 2 + "px", ...(tipLeft ? { left: bx + size + 8 + "px" } : { right: -bx + 8 + "px" }), transform: "translateY(-100%)", minWidth: "120px", maxWidth: "240px",
        padding: "6px 8px", borderRadius: "var(--radius)", background: "var(--surface-tooltip)", backdropFilter: "var(--blur-tooltip)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--shadow-tooltip)", display: "flex", flexDirection: "column", gap: "2px" }}>
        <span style={{ fontSize: "11px", color: "var(--ink-max)", fontWeight: 500 }}>{label}</span>
        {detail ? <span style={{ fontSize: "11px", color: "var(--ink-2)" }}>{detail}</span> : null}
        {off ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>Off screen{onClick ? " · click to go" : ""}</span> : null}
      </div> : null}
    </div>
  );
}
