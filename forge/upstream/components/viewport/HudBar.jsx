import React from "react";
import { Key } from "../keys/Key.jsx";
import { MenuSheet } from "../chrome/MenuSheet.jsx";

// HUD glass: floats over the 3D scene, so it must read on any pixel behind it — dark, blurred, hard-edged.
export const hudGlass = {
  background: "rgba(16,20,24,0.74)", backdropFilter: "blur(14px) saturate(1.2)", WebkitBackdropFilter: "blur(14px) saturate(1.2)",
  border: "1px solid rgba(0,0,0,0.65)", boxShadow: "0 4px 14px rgba(0,0,0,0.45), inset 0 1px 0 rgba(255,255,255,0.09)", borderRadius: "var(--radius-panel)",
};

// Capitalised alias so the style reaches the DS namespace (lowercase exports stay bundle-internal).
export const HudGlassStyle = hudGlass;

// hudGlass's backdrop-filter makes each bar its own stacking context, so a sheet opened inside it can't
// out-rank a later glass sibling by z-index alone. The bar lifts itself to --z-sheet while one is open.
const HudLift = React.createContext(null);

// Floating strip of HUD keys pinned to a viewport edge or corner.
export function HudBar({ children, vertical = false, style }) {
  const [open, setOpen] = React.useState(0);
  const lift = React.useMemo(() => on => setOpen(n => Math.max(0, n + (on ? 1 : -1))), []);
  return <HudLift.Provider value={lift}><div style={{ position: "relative", zIndex: open ? "var(--z-sheet)" : "var(--z-overlay)", display: "inline-flex", flexDirection: vertical ? "column" : "row", alignItems: vertical ? "stretch" : "center", gap: "2px", padding: "2px", ...hudGlass, ...style }}>{children}</div></HudLift.Provider>;
}

export function HudSep({ vertical = false }) {
  return <span style={vertical ? { height: "1px", margin: "2px 3px", background: "rgba(0,0,0,0.6)", boxShadow: "0 1px 0 rgba(255,255,255,0.06)" }
    : { width: "1px", alignSelf: "stretch", margin: "3px 2px", background: "rgba(0,0,0,0.6)", boxShadow: "1px 0 0 rgba(255,255,255,0.06)" }}></span>;
}

// A HUD toggle or action. `on` latches it (accent), so state is visible from across the room.
export function HudKey({ on, onClick, title, children, width, mono, disabled }) {
  // size makes a square key — only for a single glyph; text keys size from padding.
  const glyph = typeof children === "string" && [...children].length === 1;
  return <Key tone={on ? "latch" : "ghost"} size={glyph ? 20 : undefined} pad={glyph ? "0" : "3px 7px"} width={width} fontSize={10.5} mono={mono} title={title} disabled={disabled} onClick={onClick}>{children}</Key>;
}

// A HUD key that shows its current value and opens a radio list below (or above, near the bottom edge).
export function HudSelect({ value, options = [], onChange, title, caption, up = false }) {
  const [open, setOpen] = React.useState(false);
  const wrap = React.useRef(null);
  const opts = options.map(o => typeof o === "string" ? { value: o, label: o } : { label: o.value, ...o });
  const cur = opts.find(o => o.value === value);
  const lift = React.useContext(HudLift);
  React.useEffect(() => { if (!open || !lift) return; lift(true); return () => lift(false); }, [open]);
  React.useEffect(() => {
    if (!open) return;
    const down = e => { if (wrap.current && !wrap.current.contains(e.target)) setOpen(false); };
    const key = e => { if (e.key === "Escape") { e.stopPropagation(); setOpen(false); } };
    document.addEventListener("mousedown", down); window.addEventListener("keydown", key, true);
    return () => { document.removeEventListener("mousedown", down); window.removeEventListener("keydown", key, true); };
  }, [open]);
  return (
    <span ref={wrap} style={{ position: "relative", display: "inline-flex" }}>
      <Key tone={open ? "latch" : "ghost"} pad="3px 5px 3px 7px" fontSize={10.5} title={title} onClick={() => setOpen(!open)}>
        <span style={{ display: "flex", alignItems: "center", gap: "5px" }}>
          {caption ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "8.5px", letterSpacing: "0.1em", textTransform: "uppercase", color: open ? "inherit" : "var(--ink-caption)" }}>{caption}</span> : null}
          <span>{cur ? cur.short || cur.label : value}</span>
          <span style={{ fontSize: "7px", opacity: 0.7 }}>▾</span>
        </span>
      </Key>
      {open ? (
        <span style={{ position: "absolute", left: 0, [up ? "bottom" : "top"]: "calc(100% + 5px)", zIndex: "var(--z-sheet)" }}>
          <MenuSheet minWidth={140} title={title} items={opts.map(o => ({ label: o.label, shortcut: o.shortcut, radio: true, checked: o.value === value, disabled: o.disabled, reason: o.reason }))}
            onSelect={label => { const o = opts.find(x => x.label === label); setOpen(false); o && onChange && onChange(o.value); }} />
        </span>
      ) : null}
    </span>
  );
}
