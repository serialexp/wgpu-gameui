import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";
import { CountBubble } from "../data/CountBubble.jsx";

// Touch bottom bar made of keys: N tabs = N full-width 52pt keys that ARE the bar, joined by 1px seams.
// Below them, the home-indicator inset is dead space: a plain dark strip under a seam.
// The bar floats over content, so nothing may sink below it: idle tabs are raised plates on the
// bar; the active (or pressed) tab drops flush with the bar floor — down, but never through.
function Tab({ t, on, onPick, first, rail }) {
  const [p, setP] = React.useState(false);
  const down = on || p;
  return (
    <span role="tab" aria-selected={on} aria-label={t.label} tabIndex={on ? 0 : -1}
      onPointerDown={() => setP(true)} onPointerUp={() => setP(false)} onPointerLeave={() => setP(false)} onClick={onPick}
      onKeyDown={e => { if (e.key === " " || e.key === "Enter") { e.preventDefault(); onPick(); } }}
      style={{ flex: rail ? "none" : 1, height: rail ? "64px" : undefined, minWidth: "44px", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", paddingTop: down ? "1px" : 0, gap: "4px", boxSizing: "border-box",
        cursor: "pointer", userSelect: "none", WebkitTapHighlightColor: "transparent", outline: "none", borderLeft: first || rail ? "none" : "1px solid #040506", borderBottom: rail ? "1px solid #040506" : "none",
        background: down ? "transparent" : "var(--surface-dock-header)",
        boxShadow: down ? "inset 0 1px 2px rgba(0,0,0,0.35)" : "inset 0 1px 0 rgba(255,255,255,0.1), inset 0 -1px 0 rgba(0,0,0,0.35)" }}>
      <span style={{ position: "relative", height: "22px", display: "flex", alignItems: "center", fontSize: "18px", color: on ? "var(--accent-tick)" : "var(--ink-icon)", textShadow: "var(--carve)" }}>
        {renderGlyph(t.glyph, "22px")}
        {t.badge != null ? <span style={{ position: "absolute", top: "-5px", left: "100%", marginLeft: "-4px" }}><CountBubble count={t.badge} /></span> : null}
      </span>
      <span style={{ fontSize: "10.5px", fontWeight: 600, color: on ? "var(--accent-tick)" : "var(--ink-caption)", textShadow: "var(--carve)", whiteSpace: "nowrap" }}>{t.label}</span>
    </span>
  );
}

// Rail: the same keys stacked down the left edge (tablet landscape / split view), full height;
// keys stack from the top under the status-bar inset, the rest of the rail is bar floor.
export function TabBar({ tabs = [], value, onChange, safeBottom = 0, orientation = "bar", safeTop = 0, width = 76 }) {
  if (orientation === "rail") return (
    <div style={{ flex: "none", width: width + "px", display: "flex", flexDirection: "column", borderRight: "1px solid #040506", boxShadow: "6px 0 14px -6px rgba(0,0,0,0.55)", position: "relative", zIndex: 3, background: "var(--surface-status-opaque)" }}>
      {safeTop ? <div style={{ height: safeTop + "px", flex: "none", borderBottom: "1px solid #040506", background: "var(--surface-app)" }} /> : null}
      <div role="tablist" aria-orientation="vertical" style={{ display: "flex", flexDirection: "column" }}>
        {tabs.map((tb, i) => <Tab key={tb.id} t={tb} first={!i} rail on={tb.id === value} onPick={() => onChange && onChange(tb.id)} />)}
      </div>
    </div>
  );
  return (
    <div style={{ flex: "none", borderTop: "1px solid #040506", boxShadow: "var(--cast-up)", position: "relative", zIndex: 2, background: "var(--surface-status-opaque)" }}>
      <div role="tablist" style={{ display: "flex", height: "52px" }}>
        {tabs.map((t, i) => <Tab key={t.id} t={t} first={!i} on={t.id === value} onPick={() => onChange && onChange(t.id)} />)}
      </div>
      {safeBottom ? <div style={{ height: safeBottom - 1 + "px", borderTop: "1px solid #040506", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.04)", background: "var(--surface-app)" }} /> : null}
    </div>
  );
}
