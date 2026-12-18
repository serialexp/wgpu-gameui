import React from "react";
import { renderGlyph } from "../keys/Icon.jsx";

// Edge dock: 24px tab header, 21px zebra rows. rows = [{ glyph, label, meta?, warn?, mono? }]
// or pass children for a custom body.
function HeaderKey({ glyph, onClick, title }) {
  const [h, setH] = React.useState(false);
  return <span title={title} onClick={onClick} onMouseEnter={() => setH(true)} onMouseLeave={() => setH(false)}
    style={{ display: "flex", alignItems: "center", justifyContent: "center", width: "var(--key-header)", height: "var(--key-header)", borderRadius: "var(--radius)", fontSize: "10px", cursor: "pointer",
      background: h ? "#34383b" : "transparent", color: h ? "var(--ink-value)" : "var(--ink-body-2)" }}>{renderGlyph(glyph)}</span>;
}

const Slot = () => <span style={{ flex: "none", width: "2px", height: "16px", margin: "0 -1.5px", position: "relative", zIndex: 1, background: "var(--accent-tick)", boxShadow: "0 0 7px var(--accent-glow)" }} />;

export function DockPanel({ tabs = [], value, onTab, rows, children, width, height, onMaximize, onClose, style,
  onTabDragStart, draggingTab, dropSlot = null, dropTarget = false, dropRefused = null, emptyHint = "Drag a tab here", dockRef , tabGap, tabInset, tabPadding }) {
  const pxv = v => typeof v === "number" ? v + "px" : v;
  const [hov, setHov] = React.useState(null);
  return (
    <div ref={dockRef} data-dock="" style={{ position: "relative", display: "flex", flexDirection: "column", width: width ? width + "px" : undefined, height: height ? height + "px" : undefined, minHeight: 0, background: "var(--surface-dock)", overflow: "hidden", ...style }}>
      <div data-dock-strip="" style={{ display: "flex", alignItems: "center", gap: tabGap != null ? pxv(tabGap) : "var(--tab-gap)", overflow: "hidden", height: "var(--h-dock-header)", padding: "0 " + (tabInset != null ? pxv(tabInset) : "var(--tab-strip-pad)"), flexShrink: 0, boxSizing: "border-box", background: "var(--surface-dock-header)",
        borderBottom: "1px solid #0a0b0d", boxShadow: "inset 0 1px 0 rgba(255,255,255,0.09), inset 0 -1px 0 rgba(255,255,255,0.02)" }}>
        {tabs.map((t, i) => {
          const id = t.id || t, label = t.label || t, count = t.count, a = value === id, h = hov === id;
          return (
            <React.Fragment key={id}>
            {dropSlot === i ? <Slot /> : null}
            <span data-dock-tab={i} onClick={() => onTab && onTab(id)} onMouseDown={onTabDragStart ? e => onTabDragStart(id, e) : undefined} onMouseEnter={() => setHov(id)} onMouseLeave={() => setHov(null)}
              style={{ display: "flex", alignItems: "center", gap: "5px", flexShrink: 0, whiteSpace: "nowrap", height: "var(--h-chip)", padding: "0 " + (tabPadding != null ? pxv(tabPadding) : "var(--tab-pad-x)"), boxSizing: "border-box", borderRadius: "var(--radius)", fontSize: "11px", cursor: "pointer", userSelect: "none",
                background: a ? "linear-gradient(180deg, rgba(255,255,255,0.15), rgba(255,255,255,0.055))" : h ? "rgba(255,255,255,0.07)" : "transparent",
                border: "1px solid " + (a ? "rgba(0,0,0,0.5)" : "transparent"), boxShadow: a ? "var(--tab-active-inset)" : "none",
                color: a ? "var(--ink-max)" : "var(--ink-tab)", textShadow: "var(--carve)", opacity: draggingTab === id ? 0.35 : 1 }}>{label}{count != null ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", fontVariantNumeric: "tabular-nums", textShadow: "none", color: a ? "var(--ink-2)" : "var(--ink-dim)" }}>{count}</span> : null}</span>
            </React.Fragment>
          );
        })}
        {dropSlot != null && dropSlot >= tabs.length ? <Slot /> : null}
        <span style={{ marginLeft: "auto", display: "flex", gap: "1px" }}>
          {onMaximize ? <HeaderKey glyph="⤢" onClick={onMaximize} title="Maximize" /> : null}
          {onClose ? <HeaderKey glyph="×" onClick={onClose} title="Close" /> : null}
        </span>
      </div>
      <div style={{ flex: 1, minHeight: 0, overflowY: "auto", scrollbarWidth: "none" }}>
        {rows ? rows.map((r, i) => (
          <div key={i} style={{ display: "flex", alignItems: "center", gap: "6px", height: "var(--h-panel-row)", padding: "0 9px", background: i % 2 ? "var(--row-zebra)" : "transparent" }}>
            {r.glyph != null ? <span style={{ width: "10px", fontFamily: "var(--font-mono)", fontSize: "10px", color: "#6f7880", textAlign: "center" }}>{renderGlyph(r.glyph)}</span> : null}
            <span style={{ flex: 1, minWidth: 0, fontSize: "11px", color: "var(--ink-row)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontFamily: r.mono ? "var(--font-mono)" : "var(--font-sans)", textShadow: "var(--carve)" }}>{r.label}</span>
            {r.meta ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", color: r.warn ? "var(--warn-meta)" : "var(--ink-caption)", whiteSpace: "nowrap" }}>{r.meta}</span> : null}
          </div>
        )) : tabs.length ? children : (
          <div style={{ height: "100%", minHeight: "90px", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "8px", color: "var(--ink-dim)", fontSize: "11px" }}>
            <span style={{ fontSize: "20px", color: "var(--ink-empty)" }}>◫</span>{emptyHint}
          </div>
        )}
      </div>
      {dropTarget ? (
        <div style={{ position: "absolute", left: "3px", right: "3px", top: "calc(var(--h-dock-header) + 3px)", bottom: "3px", pointerEvents: "none", borderRadius: "var(--radius)",
          border: "1px solid var(--accent)", background: "oklch(0.74 0.11 var(--hue-accent) / 0.07)", boxShadow: "inset 0 0 14px oklch(0.74 0.11 var(--hue-accent) / 0.16)",
          display: "flex", alignItems: "center", justifyContent: "center" }}>
          <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: "var(--accent)" }}>dock as tab</span>
        </div>
      ) : null}
      {dropRefused ? (
        <div style={{ position: "absolute", left: "3px", right: "3px", top: "calc(var(--h-dock-header) + 3px)", bottom: "3px", pointerEvents: "none", borderRadius: "var(--radius)",
          border: "1px solid var(--ink-disabled-key)", background: "var(--surface-dock-opaque)", boxShadow: "var(--well-inset-tall)",
          display: "flex", flexDirection: "column", alignItems: "center", gap: "4px", paddingTop: "14px", boxSizing: "border-box" }}>
          <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-section)", textTransform: "uppercase", color: "var(--ink-body-2)" }}>can't dock</span>
          <span style={{ fontSize: "10.5px", color: "var(--ink-dim)", textAlign: "center", padding: "0 10px" }}>{dropRefused}</span>
        </div>
      ) : null}
    </div>
  );
}
