import React from "react";

// A titled section inside a dock. The header is a raised 22px bar with a two-line top edge, so
// sections read as separate stacked panes even when their bodies are both lists.
// Optional `toolbar` sits under the header in a recessed strip (search, scope, filters).
// Rendered inside DockStack, which supplies `collapsed`/`onToggle` and the splitters.
export function DockSection({ title, count, actions, toolbar, children, collapsed = false, onToggle, first = false, scroll = false, pad = false }) {
  const [h, setH] = React.useState(false);
  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%", minHeight: 0 }}>
      <div onClick={onToggle} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
        style={{ flex: "none", display: "flex", alignItems: "center", gap: "6px", height: "22px", padding: "0 4px 0 7px", boxSizing: "border-box", cursor: onToggle ? "pointer" : "default", userSelect: "none",
          background: h ? "linear-gradient(180deg, rgba(255,255,255,0.08), rgba(255,255,255,0.025))" : "linear-gradient(180deg, rgba(255,255,255,0.055), rgba(255,255,255,0.015))",
          borderTop: first ? "none" : "1px solid #0a0b0d", borderBottom: collapsed ? "none" : "1px solid rgba(0,0,0,0.6)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.07)" }}>
        <span style={{ width: "8px", fontSize: "7px", color: "var(--ink-body-2)", display: "inline-block", transform: collapsed ? "rotate(-90deg)" : "none" }}>▾</span>
        <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: h ? "var(--ink-2)" : "var(--ink-glyph)", textShadow: "var(--carve)", whiteSpace: "nowrap" }}>{title}</span>
        {count != null ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", color: "var(--ink-dim)" }}>{count}</span> : null}
        <span onClick={e => e.stopPropagation()} style={{ marginLeft: "auto", display: "flex", alignItems: "center", gap: "2px" }}>{actions}</span>
      </div>
      {collapsed ? null : (
        <React.Fragment>
          {toolbar ? <div style={{ flex: "none", display: "flex", flexDirection: "column", gap: "5px", padding: "6px", background: "rgba(0,0,0,0.14)", borderBottom: "1px solid rgba(0,0,0,0.5)", boxShadow: "inset 0 -1px 0 rgba(255,255,255,0.035)" }}>{toolbar}</div> : null}
          <div style={{ flex: 1, minHeight: 0, overflowY: scroll ? "auto" : "hidden", scrollbarWidth: "none", padding: pad ? "10px var(--pad-panel)" : 0, display: "flex", flexDirection: "column" }}>{children}</div>
        </React.Fragment>
      )}
    </div>
  );
}
