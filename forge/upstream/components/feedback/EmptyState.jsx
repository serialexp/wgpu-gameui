import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";

export function EmptyState({ glyph = "tray", title, hint, action, onAction, height = 142 }) {
  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "9px", height: height + "px", padding: "14px", boxSizing: "border-box", borderRadius: "var(--radius)",
      background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "inset 0 2px 5px rgba(0,0,0,0.6)" }}>
      <span style={{ fontSize: "20px", color: "var(--ink-empty)" }}>{renderGlyph(glyph, "24px")}</span>
      {title ? <span style={{ fontSize: "var(--text-menu)", color: "var(--ink-tab)" }}>{title}</span> : null}
      {hint ? <span style={{ fontSize: "var(--text-dense)", textAlign: "center", lineHeight: 1.5, color: "var(--ink-caption)", textWrap: "pretty" }}>{hint}</span> : null}
      {action ? <Key tone="accent" pad="5px 9px" onClick={onAction}>{action}</Key> : null}
    </div>
  );
}
