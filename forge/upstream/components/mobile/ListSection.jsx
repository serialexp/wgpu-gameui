import React from "react";

// Touch list group. "bar": 44pt opaque header that sticks while its rows scroll under it — it must be
// opaque. "caption": the 28px mono caps header (10px above) used in Settings and sheets. Both take an
// action slot on the right. Optional fold row at the end ("▸ 4 older").
export function ListSection({ title, caption, leading, count, action, variant = "bar", sticky = true, fold, children }) {
  const bar = variant === "bar";
  const head = bar ? (
    <div style={{ position: sticky ? "sticky" : "relative", top: 0, zIndex: 1, height: "44px", flex: "none", display: "flex", alignItems: "center", gap: "10px", padding: "0 8px 0 16px", boxSizing: "border-box",
      background: "var(--surface-dock-header-opaque)", borderTop: "1px solid rgba(0,0,0,0.6)", borderBottom: "1px solid rgba(0,0,0,0.6)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.06), 0 1px 0 rgba(255,255,255,0.03)" }}>
      {leading ? <span style={{ flex: "none", display: "flex" }}>{leading}</span> : null}
      <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "12px", fontWeight: 600, letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-glyph)", textShadow: "var(--carve)" }}>{title}</span>
      {caption ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "11px", color: "var(--ink-caption)", minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>{caption}</span> : null}
      <span style={{ marginLeft: "auto", display: "flex", alignItems: "center", gap: "8px", flex: "none" }}>
        {count != null ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "11px", color: "var(--ink-caption)" }}>{count}</span> : null}
        {action}
      </span>
    </div>
  ) : (
    <div style={{ height: "28px", marginTop: "10px", flex: "none", display: "flex", alignItems: "center", gap: "8px", padding: "0 16px", boxSizing: "border-box" }}>
      {leading ? <span style={{ flex: "none", display: "flex" }}>{leading}</span> : null}
      <span style={{ fontFamily: "var(--font-mono)", fontSize: "11px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)", whiteSpace: "nowrap" }}>{title}</span>
      <span style={{ marginLeft: "auto", display: "flex", alignItems: "center", gap: "8px", fontSize: "12px", color: "var(--ink-caption)" }}>
        {caption ? <span>{caption}</span> : null}
        {count != null ? <span style={{ fontFamily: "var(--font-mono)" }}>{count}</span> : null}
        {action}
      </span>
    </div>
  );
  return (
    <div role="group" style={{ display: "flex", flexDirection: "column" }}>
      {head}
      {children}
      {fold && fold.count ? (
        <div role="button" tabIndex={0} aria-expanded={!!fold.open} onClick={fold.onToggle}
          onKeyDown={e => { if ((e.key === "Enter" || e.key === " ") && fold.onToggle) { e.preventDefault(); fold.onToggle(); } }}
          style={{ height: "44px", display: "flex", alignItems: "center", gap: "6px", paddingLeft: "38px", fontSize: "13px", color: "var(--ink-caption)", cursor: "pointer", userSelect: "none", outline: "none", WebkitTapHighlightColor: "transparent",
            borderBottom: "1px solid rgba(0,0,0,0.6)", boxShadow: "0 1px 0 rgba(255,255,255,0.03)" }}>
          <span style={{ fontSize: "9px" }}>{fold.open ? "▾" : "▸"}</span>{fold.open ? (fold.openLabel || "Hide older") : (fold.label || fold.count + " older")}
        </div>
      ) : null}
    </div>
  );
}
