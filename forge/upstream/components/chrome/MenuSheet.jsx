import React from "react";
import { useSheetPlacement } from "../layout/placement.js";

function Submenu({ items, onSelect }) {
  const [ref, place] = useSheetPlacement(true, { axis: "x", gap: 2, offset: -4 });
  return <MenuSheet sheetRef={ref} items={items} onSelect={onSelect} style={place} />;
}

// Dropdown / context / popover sheet. Rows: tick · label · shortcut · submenu arrow.
// items = [{ label, shortcut?, checked?, radio?, disabled?, reason?, danger?, submenu?: items, separator? }]
// Disabled rows stay visible (menus keep their shape) but never hover, open, or fire.
export function MenuSheet({ items = [], onSelect, minWidth = 218, title, style, sheetRef }) {
  const [hot, setHot] = React.useState(null);
  return (
    <div ref={sheetRef} onMouseDown={e => e.stopPropagation()} style={{ minWidth: minWidth + "px", padding: "var(--pad-sheet)", borderRadius: "var(--radius)", background: "var(--surface-sheet)", backdropFilter: "var(--blur-sheet)",
      border: "1px solid #030405", boxShadow: "var(--shadow-sheet)", zIndex: "var(--z-sheet)", boxSizing: "border-box", ...style }}>
      {title ? <div style={{ padding: "5px 8px 4px", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-caption)" }}>{title}</div> : null}
      {items.map((it, i) => {
        if (it.separator) return <div key={i} style={{ height: "1px", margin: "3px 6px", background: "#0a0c0d", boxShadow: "0 1px 0 #262b2f" }} />;
        const off = !!it.disabled;
        const h = hot === i && !off;
        const ink = off ? "var(--ink-disabled)" : h ? "var(--ink-on-accent)" : it.danger ? "var(--danger-text)" : "var(--ink-menu)";
        return (
          <div key={i} title={off && it.reason ? it.reason : undefined} style={{ position: "relative" }} onMouseEnter={() => setHot(i)} onMouseLeave={() => !(it.submenu && !off) && setHot(null)}>
            <div onClick={e => { e.stopPropagation(); if (!off && !it.submenu && onSelect) onSelect(it.label); }}
              style={{ display: "flex", alignItems: "center", gap: "7px", height: "var(--h-menu-row)", padding: "0 8px", borderRadius: "var(--radius)", cursor: off ? "default" : "pointer", userSelect: "none",
                background: h ? "var(--accent)" : "transparent", boxShadow: h ? "var(--row-hover-inset)" : "none", textShadow: h ? "none" : "var(--carve)" }}>
              <span style={{ width: "10px", fontSize: "10px", color: off ? "var(--ink-disabled-glyph)" : h ? "var(--ink-on-accent)" : "var(--accent-tick)" }}>{it.checked ? "✓" : it.radio ? "•" : ""}</span>
              <span style={{ flex: 1, fontSize: "var(--text-menu)", whiteSpace: "nowrap", color: ink }}>{it.label}</span>
              {it.shortcut ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "10px", whiteSpace: "nowrap", color: off ? "var(--ink-disabled-key)" : h ? "var(--ink-on-accent-2)" : "var(--ink-shortcut)" }}>{it.shortcut}</span> : null}
              <span style={{ width: "8px", fontSize: "7px", color: off ? "var(--ink-disabled-key)" : h ? "var(--ink-on-accent)" : "var(--ink-shortcut)" }}>{it.submenu ? "▸" : ""}</span>
            </div>
            {it.submenu && h ? <Submenu items={it.submenu} onSelect={onSelect} /> : null}
          </div>
        );
      })}
    </div>
  );
}
