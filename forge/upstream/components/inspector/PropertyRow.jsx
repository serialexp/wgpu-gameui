import React from "react";
import { Key } from "../keys/Key.jsx";

// Label left / value right on a 52px column. The label IS the scrub handle (ew-resize).
// mixed → em dash, inert. Pass children instead of value for a custom control on the row.
export function PropertyRow({ label, value, step = 0.1, precision = 2, unit, mixed = false, onChange, labelWidth = 52, children }) {
  const [scrub, setScrub] = React.useState(null);
  const cb = React.useRef(onChange); cb.current = onChange;
  React.useEffect(() => {
    if (!scrub) return;
    const mv = e => cb.current && cb.current(+(scrub.base + (e.clientX - scrub.x) * step).toFixed(4));
    const up = () => setScrub(null);
    window.addEventListener("mousemove", mv); window.addEventListener("mouseup", up);
    return () => { window.removeEventListener("mousemove", mv); window.removeEventListener("mouseup", up); };
  }, [scrub]);
  const numeric = children == null;
  return (
    <div style={{ display: "grid", gridTemplateColumns: labelWidth + "px minmax(0, 1fr)", alignItems: "center", gap: "7px", minHeight: "var(--h-panel-row)" }}>
      <span onMouseDown={numeric && !mixed && onChange ? e => { e.preventDefault(); setScrub({ x: e.clientX, base: value }); } : undefined}
        style={{ fontFamily: "var(--font-mono)", fontSize: "9px", letterSpacing: "var(--track-prop)", textTransform: "uppercase", userSelect: "none", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis",
          color: scrub ? "var(--accent-grip)" : "var(--ink-label)", cursor: numeric && !mixed && onChange ? "ew-resize" : "default" }}>{label}</span>
      {numeric ? (
        <span style={{ display: "flex", alignItems: "stretch", height: "var(--h-panel-row)", boxSizing: "border-box", borderRadius: "var(--radius)", overflow: "hidden", background: "var(--well)",
          border: "1px solid " + (scrub ? "var(--accent)" : "var(--well-border)"), boxShadow: scrub ? "var(--well-inset-row), 0 0 0 2px var(--accent-ring)" : "var(--well-inset-row)" }}>
          <span style={{ flex: 1, display: "flex", alignItems: "center", justifyContent: "flex-end", padding: "0 6px", fontFamily: "var(--font-mono)", fontSize: "var(--text-dense)", color: mixed ? "var(--ink-disabled)" : "var(--ink-value)" }}>
            {mixed ? "—" : Number(value).toFixed(precision)}
          </span>
          {unit ? <span style={{ display: "flex", alignItems: "center", paddingRight: "5px", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-dim)" }}>{unit}</span> : null}
          {onChange ? (
            <span style={{ display: "flex", flexDirection: "column", width: "14px", borderLeft: "1px solid var(--well-border)" }}>
              <Key hollow travel={1} pad="0" fontSize={6} block faceStyle={{ height: "9px" }} disabled={mixed} onClick={() => onChange(+(value + step).toFixed(4))}>▴</Key>
              <Key hollow travel={1} pad="0" fontSize={6} block faceStyle={{ height: "9px" }} disabled={mixed} onClick={() => onChange(+(value - step).toFixed(4))}>▾</Key>
            </span>
          ) : null}
        </span>
      ) : <span style={{ minWidth: 0 }}>{children}</span>}
    </div>
  );
}
