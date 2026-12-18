import React from "react";
import { Icon, renderGlyph } from "../keys/Icon.jsx";

// Reorderable list. Source dims in place, a 2px accent insertion line marks the landing slot,
// a ghost follows the pointer. items = [{ id, label, glyph? }]
export function DragList({ items = [], onChange }) {
  const box = React.useRef(null);
  const [drag, setDrag] = React.useState(null);
  const [at, setAt] = React.useState(null);
  const [ptr, setPtr] = React.useState({ x: 0, y: 0 });
  React.useEffect(() => {
    if (!drag) return;
    const mv = e => { setPtr({ x: e.clientX, y: e.clientY }); const r = box.current.getBoundingClientRect(); setAt(Math.max(0, Math.min(items.length, Math.round((e.clientY - r.top - 3) / 23)))); };
    const up = () => {
      setDrag(null);
      setAt(a => {
        if (a != null) { const from = items.findIndex(i => i.id === drag.id); const next = items.slice(); const [m] = next.splice(from, 1); next.splice(a > from ? a - 1 : a, 0, m); onChange && onChange(next); }
        return null;
      });
    };
    window.addEventListener("mousemove", mv); window.addEventListener("mouseup", up);
    return () => { window.removeEventListener("mousemove", mv); window.removeEventListener("mouseup", up); };
  }, [drag, items]);
  return (
    <div ref={box} style={{ position: "relative", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)", padding: "3px 0" }}>
      {items.map(it => {
        const src = drag && drag.id === it.id;
        return (
          <div key={it.id} onMouseDown={e => { e.preventDefault(); setPtr({ x: e.clientX, y: e.clientY }); setDrag(it); }}
            style={{ display: "flex", alignItems: "center", gap: "7px", height: "var(--h-drag-row)", padding: "0 9px", cursor: "grab", userSelect: "none", opacity: src ? 0.35 : 1 }}>
            <span style={{ fontSize: "10px", color: "var(--ink-disabled-glyph)" }}><Icon name="dots-six-vertical" weight="bold" size={11} /></span>
            <span style={{ fontSize: "10px", color: "var(--ink-muted)" }}>{renderGlyph(it.glyph || "file")}</span>
            <span style={{ fontSize: "11.5px", color: "var(--ink-title)" }}>{it.label}</span>
          </div>
        );
      })}
      {drag && at != null ? <span style={{ position: "absolute", left: "4px", right: "4px", height: "2px", top: (3 + at * 23 - 1) + "px", background: "var(--accent-tick)", boxShadow: "0 0 7px oklch(0.74 0.11 var(--hue-accent) / 0.7)" }} /> : null}
      {drag ? <span style={{ position: "fixed", left: ptr.x + 12 + "px", top: ptr.y + 10 + "px", zIndex: "var(--z-drag)", pointerEvents: "none", padding: "3px 8px", borderRadius: "var(--radius)", fontSize: "11px", color: "var(--ink-value)",
        background: "rgba(31,36,41,0.92)", backdropFilter: "blur(12px)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--shadow-ghost)" }}>{drag.label}</span> : null}
    </div>
  );
}
