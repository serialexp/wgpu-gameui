import React from "react";
import { useDrag } from "./useDrag.js";

const TINT = ["var(--axis-x)", "var(--axis-y)", "var(--axis-z)"];

// 2- or 3-axis numeric field. Drag an axis tag to scrub. Tints encode direction, not letter.
export function VectorField({ label, value = [0, 0, 0], axes, step = 0.05, precision = 2, onChange, labelWidth = 62 }) {
  const tags = axes || (value.length === 2 ? ["X", "Y"] : ["X", "Y", "Z"]);
  const [active, setActive] = React.useState(null);
  const origin = React.useRef(null);
  const [, start] = useDrag(e => {
    const o = origin.current; if (!o) return;
    const next = value.slice(); next[o.i] = +(o.base + (e.clientX - o.x) * step).toFixed(4);
    onChange && onChange(next);
  });
  React.useEffect(() => { const up = () => setActive(null); window.addEventListener("mouseup", up); return () => window.removeEventListener("mouseup", up); }, []);
  return (
    <div style={{ display: "grid", gridTemplateColumns: (label ? labelWidth + "px " : "") + "minmax(0, 1fr)", alignItems: "center", gap: "9px" }}>
      {label ? <span style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "0.12em", textTransform: "uppercase", color: "var(--ink-label)" }}>{label}</span> : null}
      <div style={{ display: "grid", gridTemplateColumns: "repeat(" + value.length + ", minmax(0, 1fr))", gap: "5px" }}>
        {value.map((v, i) => {
          const on = active === i;
          return (
            <div key={i} style={{ display: "flex", alignItems: "stretch", borderRadius: "var(--radius)", overflow: "hidden", background: "var(--well)",
              border: "1px solid " + (on ? "var(--accent)" : "var(--well-border)"), boxShadow: on ? "var(--well-focus-ring)" : "var(--well-inset)" }}>
              <span onMouseDown={e => { e.preventDefault(); origin.current = { i, x: e.clientX, base: v }; setActive(i); start(e); }}
                style={{ display: "flex", alignItems: "center", justifyContent: "center", width: "15px", fontFamily: "var(--font-mono)", fontSize: "9px", fontWeight: 600,
                  cursor: "ew-resize", userSelect: "none", color: "var(--ink-max)", borderRight: "1px solid rgba(0,0,0,0.55)",
                  background: on ? TINT[i] : "linear-gradient(180deg, " + TINT[i] + ", color-mix(in oklch, " + TINT[i] + " 72%, black))",
                  boxShadow: on ? "inset 0 2px 3px rgba(0,0,0,0.4)" : "inset 0 1px 0 rgba(255,255,255,0.25)" }}>{tags[i]}</span>
              <span style={{ flex: 1, minWidth: 0, padding: "4px 6px", textAlign: "right", fontFamily: "var(--font-mono)", fontSize: "11px", color: "var(--ink-value)" }}>{Number(v).toFixed(precision)}</span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
