import React from "react";
import { Icon } from "../keys/Icon.jsx";
import { Key } from "../keys/Key.jsx";
import { useSheetPlacement } from "../layout/placement.js";
import { FIELD_H } from "./wellStyle.js";

// Magnifier well with ghost clear key. With `scopes`, a latching scope key sits inside the well on the
// left and opens a small sheet — the search target is always visible where you type.
export function SearchField({ value = "", onChange, placeholder, scopes, scope, onScope }) {
  const [focus, setFocus] = React.useState(false);
  const [open, setOpen] = React.useState(false);
  const [hov, setHov] = React.useState(null);
  const [sheet, place] = useSheetPlacement(open);
  const cur = scopes ? scopes.find(s => s.id === scope) || scopes[0] : null;
  const ph = placeholder || (cur ? "Search " + cur.label.toLowerCase() + "…" : "Filter");
  React.useEffect(() => {
    if (!open) return;
    const c = () => setOpen(false);
    const k = e => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", c); window.addEventListener("keydown", k);
    return () => { window.removeEventListener("mousedown", c); window.removeEventListener("keydown", k); };
  }, [open]);
  return (
    <div style={{ position: "relative", display: "flex", alignItems: "center", gap: "6px", height: FIELD_H, boxSizing: "border-box", padding: cur ? "0 4px 0 2px" : "0 4px 0 10px", borderRadius: "var(--radius-search)",
      background: focus ? "var(--well-focus)" : "var(--well)", border: "1px solid " + (focus ? "var(--accent)" : "var(--well-border)"),
      boxShadow: focus ? "var(--well-focus-ring)" : "var(--well-inset)" }}>
      {cur ? (
        <span onMouseDown={e => e.stopPropagation()} style={{ display: "flex", borderRadius: "var(--radius-search) 3px 3px var(--radius-search)", overflow: "hidden" }}>
          <Key held={open} travel={1} pad="2px 6px 2px 7px" fontSize={10.5} onClick={() => setOpen(!open)} title="Search in">
            <span>{cur.label}</span><span style={{ fontSize: "7px", color: "var(--ink-body-2)" }}>▾</span>
          </Key>
        </span>
      ) : <span style={{ display: "flex", color: "var(--ink-muted)" }}><Icon name="magnifying-glass" size="var(--icon-key-sm)" /></span>}
      <input type="text" value={value} placeholder={ph} onChange={e => onChange && onChange(e.target.value)}
        onFocus={() => setFocus(true)} onBlur={() => setFocus(false)}
        style={{ flex: 1, minWidth: 0, background: "transparent", border: "none", outline: "none", fontFamily: "var(--font-sans)", fontSize: "var(--text-body)", color: "var(--ink-value)" }} />
      {value ? <span style={{ display: "flex", borderRadius: "var(--radius-search)", overflow: "hidden" }}><Key tone="ghost" size={16} pad="0" travel={1} onClick={() => onChange && onChange("")}><Icon name="x" weight="bold" size={10} /></Key></span> : <span style={{ width: "16px", height: "18px" }} />}
      {open ? (
        <div ref={sheet} onMouseDown={e => e.stopPropagation()} style={{ left: "1px", minWidth: "140px", zIndex: "var(--z-sheet)", padding: "var(--pad-sheet)", borderRadius: "var(--radius)",
          background: "var(--surface-dropdown)", backdropFilter: "var(--blur-sheet)", border: "1px solid var(--edge-sheet)", boxShadow: "var(--shadow-dropdown)", ...place }}>
          <div style={{ padding: "4px 8px 3px", fontFamily: "var(--font-mono)", fontSize: "var(--text-caption)", letterSpacing: "var(--track-caption)", textTransform: "uppercase", color: "var(--ink-label)" }}>search in</div>
          {scopes.map(s => {
            const on = s.id === cur.id, h = hov === s.id && !s.disabled;
            return (
              <div key={s.id} onMouseEnter={() => setHov(s.id)} onMouseLeave={() => setHov(null)} onClick={() => { if (s.disabled) return; onScope && onScope(s.id); setOpen(false); }}
                style={{ display: "flex", alignItems: "center", gap: "7px", height: "var(--h-menu-row)", padding: "0 8px", borderRadius: "var(--radius)", cursor: "default",
                  background: h ? "var(--accent)" : "transparent", boxShadow: h ? "var(--row-hover-inset)" : "none", color: s.disabled ? "var(--ink-disabled)" : h ? "var(--ink-on-accent)" : "var(--ink-menu)", fontSize: "var(--text-menu)" }}>
                <span style={{ width: "10px", fontSize: "10px", color: h ? "var(--ink-on-accent)" : "var(--accent-tick)" }}>{on ? "✓" : ""}</span>
                <span style={{ flex: 1 }}>{s.label}</span>
                {s.hint ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "var(--text-meta)", color: s.disabled ? "var(--ink-disabled-key)" : h ? "var(--ink-on-accent-2)" : "var(--ink-shortcut)" }}>{s.hint}</span> : null}
              </div>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
