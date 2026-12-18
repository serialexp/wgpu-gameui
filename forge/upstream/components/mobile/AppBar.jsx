import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

// Touch top bar. Actions are cut into the bar, not set on it: full-height 44pt cells divided from
// the title by a carved seam. Raised plates that press flush with the bar floor — never through it. Menubar surface, carved centred title.
const INK = { accent: "var(--accent-tick)", danger: "oklch(0.72 0.15 var(--hue-danger))" };
function Cell({ a, side }) {
  const [p, setP] = React.useState(false);
  const down = p || a.held;
  return (
    <span role="button" aria-label={a.label} title={a.label} tabIndex={0} onClick={a.onClick}
      onPointerDown={() => setP(true)} onPointerUp={() => setP(false)} onPointerLeave={() => setP(false)}
      onKeyDown={e => { if ((e.key === " " || e.key === "Enter") && a.onClick) { e.preventDefault(); a.onClick(); } }}
      style={{ position: "relative", width: "48px", alignSelf: "stretch", flex: "none", display: "flex", alignItems: "center", justifyContent: "center", cursor: "pointer", userSelect: "none", outline: "none", WebkitTapHighlightColor: "transparent",
        [side === "l" ? "borderRight" : "borderLeft"]: "1px solid rgba(0,0,0,0.7)",
        boxShadow: (side === "l" ? "1px 0 0 rgba(255,255,255,0.05)" : "-1px 0 0 rgba(255,255,255,0.05)") + (down ? ", inset 0 1px 2px rgba(0,0,0,0.35)" : ", inset 0 1px 0 rgba(255,255,255,0.1), inset 0 -1px 0 rgba(0,0,0,0.35)"),
        background: down ? "rgba(0,0,0,0.12)" : "var(--surface-dock-header)",
        fontSize: "19px", paddingTop: down ? "1px" : 0, color: INK[a.tone] || (down ? "var(--ink-value)" : "var(--ink-icon)"), textShadow: "var(--carve)" }}>
      {renderGlyph(a.glyph, "20px")}
      {a.dot ? <span style={{ position: "absolute", top: "9px", right: "10px", display: "flex" }}>{a.dot}</span> : null}
    </span>
  );
}

export function AppBar({ title, subtitle, status, leading = [], trailing = [], safeTop = 0 }) {
  const side = Math.max(leading.length, trailing.length) * 48;
  return (
    <div style={{ flex: "none", background: "var(--surface-menubar)", borderBottom: "1px solid #040506", boxShadow: "inset 0 -1px 0 rgba(255,255,255,0.05), var(--cast-down)", position: "relative", zIndex: 2 }}>
      {safeTop ? <div style={{ height: safeTop + "px", background: "var(--surface-app)" }} /> : null}
      <div style={{ height: "48px", display: "flex", alignItems: "stretch", borderTop: safeTop ? "1px solid #040506" : "none", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.07)", boxSizing: "border-box" }}>
        <div style={{ width: side + "px", display: "flex", flex: "none" }}>{leading.map(a => <Cell key={a.id} a={a} side="l" />)}</div>
        <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "1px", padding: "0 8px" }}>
          <div style={{ display: "flex", alignItems: "center", gap: "7px", maxWidth: "100%" }}>
            {status ? <span style={{ display: "flex", flex: "none" }}>{status}</span> : null}
            <span style={{ fontSize: "16px", fontWeight: 600, color: "var(--ink-value)", textShadow: "var(--carve)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{title}</span>
          </div>
          {subtitle ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "11px", color: "var(--ink-caption)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", maxWidth: "100%" }}>{subtitle}</span> : null}
        </div>
        <div style={{ width: side + "px", display: "flex", justifyContent: "flex-end", flex: "none" }}>{trailing.map(a => <Cell key={a.id} a={a} side="r" />)}</div>
      </div>
    </div>
  );
}
