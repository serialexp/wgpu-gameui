import React from "react";
import { useDrag } from "../forms/useDrag.js";

// Keys are raised square plates. Drag a key; double-click to delete; click empty space to add.
// points = [[x 0–1, y 0–1], …] sorted by x.
export function CurveEditor({ points = [], onChange, height = 150 }) {
  const box = React.useRef(null);
  const [sel, setSel] = React.useState(null);
  const dragI = React.useRef(null);
  const at = e => { const r = box.current.getBoundingClientRect(); return [Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)), Math.min(1, Math.max(0, 1 - (e.clientY - r.top) / r.height))]; };
  const [, start] = useDrag(e => { if (dragI.current == null) return; const p = at(e); onChange && onChange(points.map((q, i) => i === dragI.current ? p : q)); });
  const poly = points.map(p => (p[0] * 100).toFixed(2) + "% " + ((1 - p[1]) * 100).toFixed(2) + "%").join(", ");
  return (
    <div ref={box} onMouseDown={e => { if (e.target !== e.currentTarget && e.target.dataset.bg !== "1") return; const p = at(e); const next = points.concat([p]).sort((a, b) => a[0] - b[0]); setSel(next.indexOf(p)); onChange && onChange(next); }}
      style={{ position: "relative", height: height + "px", borderRadius: "var(--radius)", cursor: "crosshair", background: "rgba(0,0,0,0.45)", border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--well-inset-tall)" }}>
      <span data-bg="1" style={{ position: "absolute", inset: 0, backgroundImage: "linear-gradient(rgba(255,255,255,0.055) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,0.055) 1px, transparent 1px)", backgroundSize: "25% 25%" }} />
      {points.length ? <span data-bg="1" style={{ position: "absolute", inset: 0, clipPath: "polygon(" + poly + ", 100% 100%, 0% 100%)", background: "linear-gradient(180deg, oklch(0.74 0.11 var(--hue-accent) / 0.3), oklch(0.74 0.11 var(--hue-accent) / 0.05))" }} /> : null}
      {points.map((p, i) => (
        <span key={i} onMouseDown={e => { e.stopPropagation(); e.preventDefault(); dragI.current = i; setSel(i); start(e); }}
          onDoubleClick={e => { e.stopPropagation(); onChange && onChange(points.filter((_, k) => k !== i)); setSel(null); }}
          style={{ position: "absolute", left: p[0] * 100 + "%", top: (1 - p[1]) * 100 + "%", width: "9px", height: "9px", marginLeft: "-5px", marginTop: "-5px", borderRadius: "var(--radius)", cursor: "move",
            background: sel === i ? "linear-gradient(180deg, #ffffff, #cfd6dd)" : "linear-gradient(180deg, #c6ced5, #8b939b)", border: "1px solid rgba(0,0,0,0.7)",
            boxShadow: sel === i ? "0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.5), 0 1px 3px rgba(0,0,0,0.6)" : "inset 0 1px 0 rgba(255,255,255,0.7), 0 1px 3px rgba(0,0,0,0.6)" }} />
      ))}
    </div>
  );
}
