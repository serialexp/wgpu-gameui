import React from "react";
import { Icon, renderGlyph } from "../keys/Icon.jsx";
import { Thumb } from "./Thumb.jsx";

// Outliner tree. 22px rows, 11px indent per depth, caret for groups, eye at the right.
// nodes = [{ id, label, glyph, children?, disabled?, reason? }]
// Disabled rows are dimmed and never select; a disabled group still expands so its children stay reachable.
export function Tree({ nodes = [], selected, onSelect, defaultOpen = {}, visibility = true }) {
  const [open, setOpen] = React.useState(defaultOpen);
  const [hov, setHov] = React.useState(null);
  const flat = [];
  const walk = (list, d) => list.forEach(n => { flat.push({ n, d }); if (n.children && open[n.id]) walk(n.children, d + 1); });
  walk(nodes, 0);
  return (
    <div>
      {flat.map(({ n, d }) => {
        const off = !!n.disabled, sel = selected === n.id && !off, h = hov === n.id && !(off && !n.children), group = !!n.children;
        return (
          <div key={n.id} title={off && n.reason ? n.reason : undefined} onMouseEnter={() => setHov(n.id)} onMouseLeave={() => setHov(null)}
            onClick={() => { if (group) setOpen(o => ({ ...o, [n.id]: !o[n.id] })); if (!off && onSelect) onSelect(n.id); }}
            style={{ display: "flex", alignItems: "center", gap: "5px", height: "var(--h-list-row)", padding: "0 calc(8px + var(--scroll-gutter, 0px)) 0 4px", cursor: off && !group ? "default" : "pointer", userSelect: "none",
              background: sel ? "var(--accent)" : h ? "var(--row-hover)" : "transparent", boxShadow: sel ? "var(--row-select-inset)" : "none" }}>
            <span style={{ display: "block", width: d * 11 + "px", flexShrink: 0 }} />
            <span style={{ width: "9px", fontSize: "7px", color: sel ? "rgba(4,20,24,0.75)" : "var(--ink-caption)" }}>{group ? (open[n.id] ? "▾" : "▸") : ""}</span>
            {n.thumb ? <span style={{ display: "flex", opacity: off ? 0.45 : 1 }}><Thumb size={14} {...n.thumb} selected={sel} /></span> : <span style={{ fontSize: "10px", color: off ? "var(--ink-disabled-glyph)" : sel ? "var(--ink-on-accent)" : "var(--ink-muted)" }}>{renderGlyph(n.glyph || (group ? "stack" : "file"))}</span>}
            <span style={{ fontSize: "var(--text-menu)", color: off ? "var(--ink-disabled)" : sel ? "var(--ink-on-accent)" : "var(--ink-title)", fontWeight: sel ? 500 : 400, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{n.label}</span>
            {visibility ? <span style={{ marginLeft: "auto", display: "flex", color: sel ? "rgba(4,20,24,0.6)" : h ? "var(--ink-muted)" : "var(--ink-empty)" }}><Icon name="eye" size="var(--icon-row)" /></span> : null}
          </div>
        );
      })}
    </div>
  );
}
