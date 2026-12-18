import React from "react";
import { Key } from "../keys/Key.jsx";
import { renderGlyph } from "../keys/Icon.jsx";
import { StatusDot } from "../feedback/StatusDot.jsx";

// Touch message composer, docked to the bottom edge (TabBar is hidden on a pushed conversation).
// Send is the accent key in the well's row; while a turn runs, Stop takes the slot and Send appears
// beside it only when there's text. The status line under it carries run / connection state and a
// tappable context meter — Compact lives behind the meter, not as a key. Offline (no server
// connection) disables Send and says so; being connected is the norm and shows nothing.
const fmt = n => n >= 1e6 ? (n / 1e6).toFixed(1) + "M" : n >= 1e3 ? Math.round(n / 1e3) + "k" : String(n);
export function Composer({ value = "", onChange, onSend, onStop, running = false, offline = false, context, onContext, placeholder = "Send a message…", safeBottom = 0, disabled = false }) {
  const ta = React.useRef(null);
  React.useLayoutEffect(() => { const t = ta.current; if (!t) return; t.style.height = "0px"; t.style.height = Math.min(t.scrollHeight, 132) + "px"; }, [value]);
  const has = value.trim().length > 0;
  const send = () => { if (has && onSend && !disabled && !offline) onSend(value); };
  const pct = context ? Math.min(1, context.used / context.max) : 0;
  const hot = pct >= 0.8;
  const big = { faceStyle: { height: "44px", width: "44px", padding: 0, justifyContent: "center" } };
  return (
    <div style={{ flex: "none", display: "flex", flexDirection: "column", gap: "6px", padding: "10px 12px " + (6 + safeBottom) + "px", background: "var(--surface-status-opaque)", borderTop: "1px solid #040506", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05), var(--cast-up)", position: "relative", zIndex: 2 }}>
      <div style={{ display: "flex", alignItems: "flex-end", gap: "8px" }}>
        <div style={{ flex: 1, minWidth: 0, minHeight: "44px", display: "flex", alignItems: "center", padding: "0 12px", boxSizing: "border-box", background: "var(--surface-well, #07090b)", border: "1px solid rgba(0,0,0,0.85)", borderRadius: "var(--radius)", boxShadow: "inset 0 1px 2px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.05)" }}>
          <textarea ref={ta} rows={1} value={value} disabled={disabled} placeholder={placeholder} onChange={e => onChange && onChange(e.target.value)}
            onKeyDown={e => { if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) { e.preventDefault(); send(); } }}
            style={{ flex: 1, minWidth: 0, resize: "none", background: "none", border: "none", outline: "none", padding: "11px 0", margin: 0, color: "var(--ink-value)", fontSize: "16px", lineHeight: "22px", fontFamily: "var(--font-sans)" }} />
        </div>
        {running ? <Key tone="danger" title="Stop turn" onClick={onStop} {...big}>{renderGlyph("stop:fill", "18px")}</Key> : null}
        {!running || has ? <Key tone="accent" title={offline ? "Offline — can't send" : "Send"} disabled={!has || disabled || offline} onClick={send} {...big}>{renderGlyph("arrow-up:bold", "20px")}</Key> : null}
      </div>
      <div style={{ height: "24px", display: "flex", alignItems: "center", gap: "8px", fontFamily: "var(--font-mono)", fontSize: "11px", color: "var(--ink-caption)" }}>
        {offline ? <><StatusDot tone="error" size={7} title="No connection to the server" /><span style={{ color: "var(--ink-row)" }}>Offline — reconnecting</span></>
          : running ? <><StatusDot tone="running" size={7} /><span style={{ color: "var(--ink-row)" }}>Running</span></> : null}
        {context ? (
          <span role="button" tabIndex={0} onClick={onContext} onKeyDown={e => { if ((e.key === "Enter" || e.key === " ") && onContext) { e.preventDefault(); onContext(); } }}
            title="Context — tap to compact" style={{ marginLeft: "auto", height: "24px", display: "flex", alignItems: "center", gap: "8px", padding: "0 2px 0 10px", cursor: onContext ? "pointer" : "default", outline: "none", WebkitTapHighlightColor: "transparent" }}>
            <span style={{ width: "64px", height: "5px", borderRadius: "1px", background: "rgba(0,0,0,0.6)", boxShadow: "inset 0 1px 1px rgba(0,0,0,0.6), 0 1px 0 rgba(255,255,255,0.05)", overflow: "hidden", display: "flex" }}>
              <span style={{ width: pct * 100 + "%", background: hot ? "oklch(0.75 0.14 var(--hue-warn, 75))" : "var(--ink-icon)" }} />
            </span>
            <span style={{ color: hot ? "oklch(0.8 0.13 var(--hue-warn, 75))" : "var(--ink-row)" }}>{fmt(context.used)}</span><span>/ {fmt(context.max)}</span>
          </span>) : null}
      </div>
    </div>
  );
}
