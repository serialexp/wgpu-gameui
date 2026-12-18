import React from "react";
import { Key } from "../keys/Key.jsx";

// A well, not a button — the linked file is a value. … browse (always), × clear (only when linked).
// Clicking the empty well also browses. Meta line indented to the value column.
export function FileField({ label = "File", file, mixed = false, mixedCount, accept = "png · ktx2 · exr", onBrowse, onClear, labelWidth = 52 }) {
  const linked = !!file && !mixed;
  const name = mixed ? "Mixed" : linked ? file.name : "No file — click to browse";
  const meta = mixed ? (mixedCount ? mixedCount + " different files" : "multiple values") : linked ? file.meta : accept;
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "3px" }}>
      <div style={{ display: "grid", gridTemplateColumns: labelWidth + "px minmax(0, 1fr)", alignItems: "center", gap: "7px" }}>
        <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-prop)", textTransform: "uppercase", color: "var(--ink-label)" }}>{label}</span>
        <span onClick={() => !linked && !mixed && onBrowse && onBrowse()} style={{ display: "flex", alignItems: "center", gap: "6px", height: "23px", padding: "0 2px 0 6px", boxSizing: "border-box", borderRadius: "var(--radius)",
          background: "var(--well)", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset-row)", cursor: linked || mixed ? "default" : "pointer", minWidth: 0 }}>
          <span style={{ fontSize: "11px", color: linked ? "var(--accent-glyph)" : "var(--ink-disabled-glyph)" }}>◧</span>
          <span style={{ flex: 1, minWidth: 0, fontFamily: linked ? "var(--font-mono)" : "var(--font-sans)", fontSize: "var(--text-dense)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis",
            color: linked ? "var(--ink-value)" : mixed ? "var(--ink-disabled)" : "var(--ink-caption)" }}>{name}</span>
          <span onClick={e => e.stopPropagation()} style={{ display: "flex", gap: "1px" }}>
            {linked ? <Key tone="ghost" size={17} pad="0" travel={1} onClick={onClear} title="Clear">×</Key> : null}
            <Key tone="ghost" size={17} pad="0" travel={1} onClick={onBrowse} title="Browse">…</Key>
          </span>
        </span>
      </div>
      <span style={{ paddingLeft: labelWidth + 7 + "px", fontFamily: "var(--font-mono)", fontSize: "9px", color: linked ? "var(--ink-dim)" : "var(--ink-disabled)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{meta}</span>
    </div>
  );
}
