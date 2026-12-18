import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

// Touch list row. 44pt single-line, 60pt with a subtitle. Rows are flat on the list floor — they
// darken while pressed, never raise. Leading slot is 22px (Thumb, StatusDot, swatch, glyph); meta is mono.
const TRAIL = { chevron: "caret-right", check: "check" };
export function ListRow({ title, subtitle, leading, status, badge, meta, metaTone, trailing, selected, disabled, onClick, height }) {
  const [p, setP] = React.useState(false);
  const live = !!onClick && !disabled;
  const t = typeof trailing === "string" && TRAIL[trailing]
    ? <span style={{ display: "flex", color: trailing === "check" ? "var(--accent-tick)" : "var(--ink-caption)" }}>{renderGlyph(TRAIL[trailing], trailing === "check" ? "18px" : "16px")}</span>
    : trailing;
  return (
    <div role={live ? "button" : undefined} aria-selected={selected || undefined} aria-disabled={disabled || undefined} tabIndex={live ? 0 : undefined}
      onClick={live ? onClick : undefined}
      onKeyDown={live ? e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); onClick(); } } : undefined}
      onPointerDown={() => live && setP(true)} onPointerUp={() => setP(false)} onPointerLeave={() => setP(false)}
      style={{ minHeight: (height || (subtitle ? 60 : 44)) + "px", display: "flex", alignItems: "center", gap: "12px", padding: "8px 16px", boxSizing: "border-box",
        cursor: live ? "pointer" : "default", userSelect: "none", WebkitTapHighlightColor: "transparent", outline: "none", opacity: disabled ? 0.45 : 1,
        background: p ? "rgba(0,0,0,0.28)" : selected ? "rgba(70,194,209,0.07)" : "transparent",
        borderBottom: "1px solid rgba(0,0,0,0.6)", boxShadow: "0 1px 0 rgba(255,255,255,0.03)" }}>
      {status !== undefined ? <span style={{ width: "10px", flex: "none", display: "flex", justifyContent: "center" }}>{status}</span> : null}
      {leading ? <span style={{ width: "22px", flex: "none", display: "flex", alignItems: "center", justifyContent: "center", color: "var(--ink-icon)" }}>{renderGlyph(leading, "18px")}</span> : null}
      <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "3px" }}>
        <span style={{ display: "flex", alignItems: "center", gap: "8px", minWidth: 0 }}>
          <span style={{ fontSize: "15px", fontWeight: subtitle ? 600 : 400, color: selected ? "var(--accent-tick)" : "var(--ink-value)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", minWidth: 0 }}>{title}</span>
          {badge ? <span style={{ flex: "none", display: "flex" }}>{badge}</span> : null}
        </span>
        {subtitle ? <span style={{ fontSize: "12px", color: "var(--ink-caption)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{subtitle}</span> : null}
      </div>
      {meta != null ? <span style={{ flex: "none", fontFamily: "var(--font-mono)", fontSize: "12px", whiteSpace: "nowrap", color: metaTone === "warn" ? "var(--warn-text, oklch(0.8 0.13 var(--hue-warn, 80)))" : metaTone === "accent" ? "var(--accent-tick)" : "var(--ink-caption)" }}>{meta}</span> : null}
      {t ? <span style={{ flex: "none", display: "flex", alignItems: "center" }}>{t}</span> : null}
    </div>
  );
}
