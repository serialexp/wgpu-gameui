import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

// Non-modal tool window floating over the viewport. No backdrop — the scene stays live
// underneath. Title bar is the drag handle (clamped so it can never leave its parent);
// double-click or the disclosure glyph shades it to the title bar. Sits above docks,
// below menus and tooltips (--z-window). Inactive windows dim their title and lighten
// their shadow; the live drag lights the title's top edge in accent.
// Two kinds, visibly different so nobody tries to dock the wrong one:
//   operation (default) — a one-off task with a commit footer. Glassy sheet surface, plain
//     bright title, never docks. Dragged over a dock, the host sets `refusing` (not-allowed cursor).
//   panel — a torn-off dock tab. Opaque dock surface, and the title IS a dock tab chip with a ⠿
//     grip, grab cursor. It reads as a piece of a dock because it is one.
// Docking: a host drives `live` while a torn-off dock tab follows the pointer, sets `docking`
// while the pointer is over a valid dock target (window goes translucent so the target reads),
// and receives onMove(p, event) / onDragEnd(p, event) to hit-test docks.
function TitleKey({ glyph, onClick, title }) {
  const [h, setH] = React.useState(false);
  return <span title={title} onMouseDown={e => e.stopPropagation()} onClick={onClick} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
    style={{ display: "flex", alignItems: "center", justifyContent: "center", flex: "none", width: "var(--key-header)", height: "var(--key-header)", borderRadius: "var(--radius)", fontSize: "10px", cursor: "pointer",
      background: h ? "#34383b" : "transparent", color: h ? "var(--ink-value)" : "var(--ink-body-2)" }}>{renderGlyph(glyph)}</span>;
}

export function FloatingWindow({
  title, children, footer, meta, x = 24, y = 24, width = 264, height,
  minWidth = 200, minHeight = 120, active = true, collapsed, defaultCollapsed = false,
  kind = "operation", live: liveProp = false, docking = false, refusing = false, flush = false, dockGlyph = "⇲", onDock, onDragEnd,
  onCollapse, onClose, onFocus, onMove, onResize, resizable = true, style,
}) {
  const ref = React.useRef(null);
  const [pos, setPos] = React.useState({ x, y });
  const [size, setSize] = React.useState({ w: width, h: height });
  const [shadeState, setShade] = React.useState(defaultCollapsed);
  const [liveState, setLive] = React.useState(null);
  const live = liveProp ? "move" : liveState;
  const shaded = collapsed != null ? collapsed : shadeState;
  const panel = kind === "panel";
  React.useEffect(() => setPos({ x, y }), [x, y]);
  React.useEffect(() => { if (width != null) setSize(s => ({ ...s, w: width })); }, [width]);

  const toggle = () => { const n = !shaded; setShade(n); onCollapse && onCollapse(n); };
  const begin = (mode, e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    const el = ref.current, parent = el.offsetParent, r0 = el.getBoundingClientRect();
    const sx = e.clientX, sy = e.clientY, p0 = { ...pos }, s0 = { w: r0.width, h: r0.height };
    setLive(mode);
    let last = mode === "move" ? p0 : s0;
    const mv = ev => {
      const dx = ev.clientX - sx, dy = ev.clientY - sy;
      const W = parent ? parent.clientWidth : window.innerWidth, H = parent ? parent.clientHeight : window.innerHeight;
      if (mode === "move") {
        const np = { x: Math.round(Math.min(Math.max(0, p0.x + dx), W - s0.w)), y: Math.round(Math.min(Math.max(0, p0.y + dy), H - 24)) };
        last = np; setPos(np); onMove && onMove(np, ev);
      } else {
        const ns = { w: Math.round(Math.min(Math.max(minWidth, s0.w + dx), W - p0.x)), h: Math.round(Math.min(Math.max(minHeight, s0.h + dy), H - p0.y)) };
        last = ns; setSize(ns); onResize && onResize(ns);
      }
    };
    const up = ev => { setLive(null); if (mode === "move" && onDragEnd) onDragEnd(last, ev); window.removeEventListener("mousemove", mv); window.removeEventListener("mouseup", up); };
    window.addEventListener("mousemove", mv); window.addEventListener("mouseup", up);
  };

  const shadow = live === "move"
    ? "0 24px 56px rgba(0,0,0,0.75), 0 3px 8px rgba(0,0,0,0.55), inset 0 -1px 0 rgba(0,0,0,0.5)"
    : active ? "0 16px 40px rgba(0,0,0,0.7), 0 2px 6px rgba(0,0,0,0.5), inset 0 -1px 0 rgba(0,0,0,0.5)"
    : "0 8px 22px rgba(0,0,0,0.5), inset 0 -1px 0 rgba(0,0,0,0.5)";

  return (
    <div ref={ref} onMouseDown={() => onFocus && onFocus()}
      style={{ position: "absolute", left: pos.x + "px", top: pos.y + "px", width: size.w + "px", height: !shaded && size.h ? size.h + "px" : undefined,
        zIndex: "var(--z-window)", display: "flex", flexDirection: "column", boxSizing: "border-box", borderRadius: "var(--radius-panel)",
        background: panel ? "var(--surface-dock-opaque)" : "var(--surface-sheet)", backdropFilter: panel ? undefined : "var(--blur-sheet)", border: "1px solid var(--edge-sheet)", boxShadow: shadow, overflow: "hidden", opacity: docking ? 0.55 : 1, ...style }}>
      <div onMouseDown={e => begin("move", e)} onDoubleClick={toggle}
        style={{ display: "flex", alignItems: "center", gap: "4px", height: "var(--h-dock-header)", padding: "0 3px 0 5px", flexShrink: 0, boxSizing: "border-box",
          background: panel ? "var(--surface-dock-header-opaque)" : active ? "linear-gradient(180deg, rgba(255,255,255,0.075), rgba(255,255,255,0.02))" : "var(--surface-dock-header)",
          borderBottom: shaded ? "none" : "1px solid #0a0b0d",
          boxShadow: live === "move" ? "inset 0 1px 0 var(--accent-glow)" : "inset 0 1px 0 rgba(255,255,255," + (active ? 0.12 : 0.07) + ")",
          cursor: refusing ? "not-allowed" : live === "move" ? "grabbing" : panel ? "grab" : "default", userSelect: "none" }}>
        <TitleKey glyph={shaded ? "▸" : "▾"} onClick={toggle} title={shaded ? "Expand" : "Collapse"} />
        {panel ? (
          <span style={{ flex: 1, minWidth: 0, display: "flex" }}>
            <span style={{ display: "flex", alignItems: "center", gap: "5px", minWidth: 0, height: "var(--h-chip)", padding: "0 7px 0 5px", boxSizing: "border-box", borderRadius: "var(--radius)", fontSize: "11px",
              background: active ? "linear-gradient(180deg, rgba(255,255,255,0.15), rgba(255,255,255,0.055))" : "rgba(255,255,255,0.05)", border: "1px solid rgba(0,0,0,0.5)", boxShadow: active ? "var(--tab-active-inset)" : "none",
              color: active ? "var(--ink-max)" : "var(--ink-tab)", textShadow: "var(--carve)" }}>
              <span style={{ fontSize: "9px", color: "var(--ink-disabled-glyph)", textShadow: "none" }}>⠿</span>
              <span style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{title}</span>
            </span>
          </span>
        ) : <span style={{ flex: 1, minWidth: 0, fontSize: "var(--text-row)", fontWeight: 500, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis",
          color: active ? "var(--ink-title)" : "var(--ink-body-2)", textShadow: "var(--carve)" }}>{title}</span>}
        {onDock ? <TitleKey glyph={dockGlyph} onClick={onDock} title="Return to dock" /> : null}
        {onClose ? <TitleKey glyph="×" onClick={onClose} title="Close" /> : null}
      </div>
      {shaded ? null : (
        <React.Fragment>
          <div style={{ flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "none", padding: flush ? 0 : "12px var(--pad-panel) var(--pad-panel)", display: "flex", flexDirection: "column", gap: flush ? 0 : "var(--gap-section)" }}>{children}</div>
          {footer || meta ? (
            <div style={{ position: "relative", display: "flex", alignItems: "center", gap: "6px", padding: "8px 12px", flexShrink: 0, background: "var(--surface-status-opaque)", borderTop: "1px solid var(--rule)", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.05)" }}>
              <span style={{ flex: 1, minWidth: 0, fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: "var(--ink-muted)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{meta}</span>
              {footer}
            </div>
          ) : null}
          {resizable ? (
            <span onMouseDown={e => { e.stopPropagation(); begin("size", e); }}
              style={{ position: "absolute", right: 0, bottom: 0, width: "11px", height: "11px", cursor: "nwse-resize", display: "flex", alignItems: "flex-end", justifyContent: "flex-end", padding: "0 1px 0 0", boxSizing: "border-box",
                fontSize: "7px", lineHeight: 1, color: live === "size" ? "var(--accent-grip)" : "var(--ink-disabled-glyph)" }}>◢</span>
          ) : null}
        </React.Fragment>
      )}
    </div>
  );
}
