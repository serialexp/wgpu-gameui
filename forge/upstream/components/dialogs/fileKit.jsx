import React from "react";
import { Thumb } from "../data/Thumb.jsx";

// Helpers + glyphs for FileDialog. Entries: { name, kind: "folder"|"file", size?, modified?, hidden?, thumb?, count?, info?, dir? }
export const extOf = n => { const i = n.lastIndexOf("."); return i > 0 ? n.slice(i + 1).toLowerCase() : ""; };
export const baseOf = n => { const i = n.lastIndexOf("."); return i > 0 ? n.slice(0, i) : n; };
export const isHidden = e => e.hidden || e.name.startsWith(".");
export const samePath = (a, b) => !!a && !!b && a.length === b.length && a.every((s, i) => s === b[i]);
export function fmtSize(b) {
  if (b == null) return "—";
  if (b < 1024) return b + " B";
  if (b < 1048576) return (b / 1024).toFixed(b < 10240 ? 1 : 0) + " KB";
  if (b < 1073741824) return (b / 1048576).toFixed(1) + " MB";
  return (b / 1073741824).toFixed(1) + " GB";
}
export function fmtDate(t, now = Date.now()) {
  if (t == null) return "—";
  const d = new Date(t), n = new Date(now), hm = String(d.getHours()).padStart(2, "0") + ":" + String(d.getMinutes()).padStart(2, "0");
  if (d.toDateString() === n.toDateString()) return "Today " + hm;
  if (new Date(now - 864e5).toDateString() === d.toDateString()) return "Yesterday " + hm;
  return d.toLocaleDateString("en", d.getFullYear() === n.getFullYear() ? { month: "short", day: "numeric" } : { month: "short", day: "numeric", year: "numeric" });
}
export function FolderGlyph({ size = 14, on }) {
  const w = Math.round(size * 1.05), h = Math.round(size * 0.78), c = on ? "var(--ink-on-accent-2)" : "oklch(0.68 0.06 230)";
  return <span aria-hidden="true" style={{ position: "relative", width: w + "px", height: size + "px", flex: "none", display: "inline-block" }}>
    <span style={{ position: "absolute", left: 0, top: size - h - Math.max(1, Math.round(size * 0.12)) + "px", width: Math.round(w * 0.45) + "px", height: Math.max(2, Math.round(size * 0.2)) + "px", borderRadius: "1px 1px 0 0", background: c, opacity: 0.8 }}></span>
    <span style={{ position: "absolute", left: 0, bottom: 0, width: w + "px", height: h + "px", borderRadius: size >= 28 ? "3px" : "1.5px", background: on ? c : "linear-gradient(180deg, oklch(0.72 0.06 230), oklch(0.56 0.06 230))",
      boxShadow: "inset 0 1px 0 rgba(255,255,255,0.3), 0 1px 1px rgba(0,0,0,0.45)" }}></span>
  </span>;
}
export function FileGlyph({ size = 14, ext = "", on }) {
  const w = Math.round(size * 0.78);
  return <span aria-hidden="true" style={{ width: Math.round(size * 1.05) + "px", height: size + "px", flex: "none", display: "inline-flex", justifyContent: "center" }}>
    <span style={{ width: w + "px", height: size + "px", boxSizing: "border-box", borderRadius: size >= 28 ? "3px" : "1.5px", display: "flex", alignItems: "flex-end", justifyContent: "center", paddingBottom: Math.round(size * 0.14) + "px",
      background: "linear-gradient(180deg, rgba(255,255,255,0.16), rgba(255,255,255,0.05))", border: "1px solid " + (on ? "rgba(4,20,24,0.45)" : "rgba(255,255,255,0.22)"), boxShadow: "0 1px 1px rgba(0,0,0,0.45)" }}>
      {size >= 28 && ext ? <span style={{ fontFamily: "var(--font-mono)", fontSize: Math.max(8, Math.round(size * 0.17)) + "px", fontWeight: 600, letterSpacing: "0.04em", textTransform: "uppercase", color: on ? "var(--ink-on-accent)" : "var(--ink-glyph)" }}>{ext}</span> : null}
    </span>
  </span>;
}
export function EntryIcon({ e, size = 14, on }) {
  if (e.thumb) return <Thumb size={size} {...e.thumb} selected={on} />;
  return e.kind === "folder" ? <FolderGlyph size={size} on={on} /> : <FileGlyph size={size} ext={extOf(e.name)} on={on} />;
}
export const capStyle = { fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" };
