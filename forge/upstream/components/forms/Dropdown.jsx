import React from "react";
import { wellStyle } from "./wellStyle.js";
import { FieldLabel } from "./FieldLabel.jsx";
import { useSheetPlacement } from "../layout/placement.js";

const norm = o => typeof o === "string" ? { value: o, label: o } : { label: o.value, ...o };

// Closed trigger is a well; the open list is a raised sheet that opens where the space is.
export function Dropdown({ label, options = [], value, onChange, mixed = false, placeholder = "Select…" }) {
  const [open, setOpen] = React.useState(false);
  const [hot, setHot] = React.useState(null);
  const ref = React.useRef(null);
  const [sheet, place] = useSheetPlacement(open);
  React.useEffect(() => {
    if (!open) return;
    const close = e => { if (ref.current && !ref.current.contains(e.target)) setOpen(false); };
    const k = e => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", close); window.addEventListener("keydown", k);
    return () => { window.removeEventListener("mousedown", close); window.removeEventListener("keydown", k); };
  }, [open]);
  const opts = options.map(norm);
  const cur = opts.find(o => o.value === value);
  const shown = mixed ? "Mixed" : cur ? cur.label : value != null ? value : placeholder;
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
      {label ? <FieldLabel>{label}</FieldLabel> : null}
      <div ref={ref} style={{ position: "relative" }}>
        <div onClick={() => setOpen(!open)} style={{ ...wellStyle({ focused: open }), display: "flex", alignItems: "center", justifyContent: "space-between", cursor: "pointer", userSelect: "none" }}>
          <span style={{ fontSize: "var(--text-body)", color: mixed ? "var(--ink-disabled)" : "var(--ink-emph)" }}>{shown}</span>
          <span style={{ fontSize: "8px", color: "var(--ink-body-2)" }}>▾</span>
        </div>
        {open ? (
          <div ref={sheet} style={{ left: 0, right: 0, zIndex: "var(--z-sheet)", padding: "2px", borderRadius: "var(--radius)", boxSizing: "border-box",
            background: "var(--surface-dropdown)", backdropFilter: "blur(20px)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--shadow-dropdown)", ...place }}>
            {opts.map(o => {
              const on = value === o.value, h = hot === o.value && !o.disabled;
              return (
                <div key={o.value} title={o.disabled && o.reason ? o.reason : undefined} onClick={() => { if (o.disabled) return; onChange && onChange(o.value); setOpen(false); }} onMouseEnter={() => setHot(o.value)} onMouseLeave={() => setHot(null)}
                  style={{ display: "flex", alignItems: "center", gap: "6px", padding: "4px 7px", borderRadius: "var(--radius)", fontSize: "var(--text-menu)", cursor: o.disabled ? "default" : "pointer",
                    background: h ? "var(--accent-wash)" : "transparent", color: o.disabled ? "var(--ink-disabled)" : on ? "var(--ink-white)" : "var(--ink-cell)" }}>
                  <span style={{ width: "9px", fontSize: "9px", color: on ? "var(--accent-tick)" : "transparent" }}>✓</span>
                  <span>{o.label}</span>
                </div>
              );
            })}
          </div>
        ) : null}
      </div>
    </div>
  );
}
