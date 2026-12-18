import React from "react";
import { wellStyle } from "./wellStyle.js";
import { useSheetPlacement } from "../layout/placement.js";

const norm = o => typeof o === "string" ? { value: o, label: o } : { label: o.value, ...o };

// Type-to-filter well; matches are highlighted in accent, hovered row fills accent.
export function ComboBox({ options = [], value = "", onChange, placeholder = "Search…" }) {
  const [text, setText] = React.useState(value);
  const [open, setOpen] = React.useState(false);
  const [focus, setFocus] = React.useState(false);
  const [hot, setHot] = React.useState(null);
  const q = text.toLowerCase();
  const matched = options.map(norm).filter(o => o.label.toLowerCase().includes(q));
  const show = open && matched.length > 0;
  const [sheet, place] = useSheetPlacement(show);
  return (
    <div style={{ position: "relative" }}>
      <input type="text" value={text} placeholder={placeholder}
        onChange={e => { setText(e.target.value); setOpen(true); }}
        onFocus={() => { setFocus(true); setOpen(true); }} onBlur={() => { setFocus(false); setOpen(false); }}
        style={wellStyle({ focused: focus })} />
      {show ? (
        <div ref={sheet} style={{ left: 0, right: 0, zIndex: "var(--z-sheet)", padding: "2px", borderRadius: "var(--radius)", boxSizing: "border-box",
          background: "var(--surface-dropdown)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--shadow-dropdown)", ...place }}>
          {matched.map(o => {
            const m = o.label, i = q ? m.toLowerCase().indexOf(q) : -1;
            const h = hot === o.value && !o.disabled;
            return (
              <div key={o.value} title={o.disabled && o.reason ? o.reason : undefined} onMouseEnter={() => setHot(o.value)} onMouseDown={e => { e.preventDefault(); if (o.disabled) return; setText(m); setOpen(false); onChange && onChange(o.value); }}
                style={{ padding: "5px 8px", borderRadius: "var(--radius)", fontSize: "var(--text-menu)", cursor: o.disabled ? "default" : "pointer",
                  background: h ? "var(--accent)" : "transparent", color: o.disabled ? "var(--ink-disabled)" : h ? "var(--ink-on-accent)" : "var(--ink-row)" }}>
                {i < 0 ? m : <>{m.slice(0, i)}<span style={{ fontWeight: 600, color: o.disabled ? "inherit" : h ? "var(--ink-on-accent)" : "var(--accent-match)" }}>{m.slice(i, i + q.length)}</span>{m.slice(i + q.length)}</>}
              </div>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
