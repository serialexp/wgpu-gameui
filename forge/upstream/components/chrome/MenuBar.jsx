import React from "react";
import { MenuSheet } from "./MenuSheet.jsx";
import { useSheetPlacement } from "../layout/placement.js";

function BarMenu({ items, onSelect }) {
  const [ref, place] = useSheetPlacement(true, { gap: 0 });
  return <MenuSheet sheetRef={ref} items={items} onSelect={onSelect} style={{ left: 0, ...place }} />;
}

// 26px bar with menu tracking: mousedown opens; while any menu is open, hovering another title
// switches instantly. Escape / outside click / activation closes the stack.
// menus = [{ label, items }]
export function MenuBar({ brand = "FORGE", menus = [], document, dirty = false, onSelect }) {
  const [open, setOpen] = React.useState(null);
  const [hov, setHov] = React.useState(null);
  const ref = React.useRef(null);
  React.useEffect(() => {
    if (open == null) return;
    const d = e => { if (ref.current && !ref.current.contains(e.target)) setOpen(null); };
    const k = e => e.key === "Escape" && setOpen(null);
    window.addEventListener("mousedown", d); window.addEventListener("keydown", k);
    return () => { window.removeEventListener("mousedown", d); window.removeEventListener("keydown", k); };
  }, [open]);
  return (
    <div ref={ref} style={{ position: "relative", zIndex: "var(--z-sticky)", display: "flex", alignItems: "stretch", gap: "var(--gap-bar)", height: "var(--h-menubar)", padding: "0 4px", boxSizing: "border-box",
      background: "var(--surface-menubar)", borderBottom: "1px solid #030405", boxShadow: "var(--hi-bar)", fontFamily: "var(--font-sans)" }}>
      <span style={{ display: "flex", alignItems: "center", padding: "0 9px 0 6px", fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-brand)", textTransform: "uppercase", color: "var(--ink-brand)" }}>{brand}</span>
      {menus.map((m, i) => {
        const o = open === i, h = hov === i;
        return (
          <span key={m.label} style={{ position: "relative", display: "flex" }}
            onMouseDown={() => setOpen(o ? null : i)} onMouseEnter={() => { setHov(i); if (open != null) setOpen(i); }} onMouseLeave={() => setHov(null)}>
            <span style={{ display: "flex", alignItems: "center", padding: "0 9px", fontSize: "var(--text-menu)", cursor: "default", userSelect: "none",
              background: o ? "var(--accent)" : h ? "rgba(255,255,255,0.09)" : "transparent", color: o ? "var(--ink-on-accent)" : "var(--ink-title)", textShadow: o ? "none" : "var(--carve)" }}>{m.label}</span>
            {o ? <BarMenu items={m.items} onSelect={l => { setOpen(null); onSelect && onSelect(l, m.label); }} /> : null}
          </span>
        );
      })}
      {document ? (
        <span style={{ marginLeft: "auto", display: "flex", alignItems: "center", gap: "7px", padding: "0 9px", fontFamily: "var(--font-mono)", fontSize: "10px", color: "var(--ink-shortcut)" }}>
          {document}
          {dirty ? <span style={{ width: "5px", height: "5px", borderRadius: "3px", background: "var(--accent-dirty)", boxShadow: "0 0 6px var(--accent-glow)" }} /> : null}
        </span>
      ) : null}
    </div>
  );
}
