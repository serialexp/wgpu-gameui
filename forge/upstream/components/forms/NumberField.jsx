import React from "react";
import { Key } from "../keys/Key.jsx";
import { FieldLabel } from "./FieldLabel.jsx";
import { FIELD_H } from "./wellStyle.js";

// Numeric well with a 17px stepper column. Two hollow keys at travel 1.
// Touch: --stepper: none hides the column; the value is typed or scrubbed instead.
// The value is an input: type + Enter/blur commits (clamped), ↑/↓ steps (⇧ ×10), Esc reverts.
export function NumberField({ label, value = 0, step = 1, min, max, precision = 2, unit, onChange }) {
  const set = v => onChange && onChange(Math.min(max != null ? max : Infinity, Math.max(min != null ? min : -Infinity, v)));
  const shown = Number(value).toFixed(precision);
  const [draft, setDraft] = React.useState(null);
  const commit = () => { if (draft != null) { const n = parseFloat(draft); if (!isNaN(n)) set(n); setDraft(null); } };
  const key = e => {
    if (e.key === "Enter") { e.preventDefault(); commit(); e.currentTarget.blur(); }
    else if (e.key === "Escape") { setDraft(null); e.currentTarget.blur(); }
    else if (e.key === "ArrowUp" || e.key === "ArrowDown") { e.preventDefault(); setDraft(null); set(value + (e.key === "ArrowUp" ? 1 : -1) * step * (e.shiftKey ? 10 : 1)); }
  };
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
      {label ? <FieldLabel>{label}</FieldLabel> : null}
      <div style={{ display: "flex", alignItems: "stretch", height: FIELD_H, boxSizing: "border-box", borderRadius: "var(--radius)", overflow: "hidden", border: "1px solid var(--well-border)", boxShadow: "var(--well-inset)", background: "var(--well)" }}>
        <input value={draft != null ? draft : shown} inputMode="decimal" aria-label={typeof label === "string" ? label : undefined}
          onChange={e => setDraft(e.target.value)} onBlur={commit} onKeyDown={key} onFocus={e => e.target.select()}
          style={{ flex: 1, minWidth: 0, padding: "0 7px", border: "none", outline: "none", background: "transparent", fontFamily: "var(--font-mono)", fontSize: "var(--text-body)", color: "var(--ink-value)" }} />
        {unit ? <span style={{ display: "flex", alignItems: "center", paddingRight: "6px", fontFamily: "var(--font-mono)", fontSize: "9px", color: "var(--ink-dim)" }}>{unit}</span> : null}
        <span style={{ display: "var(--stepper)", flexDirection: "column", width: "17px", borderLeft: "1px solid var(--well-border)" }}>
          <Key hollow travel={1} pad="0" fontSize={8} block onClick={() => set(value + step)}>▴</Key>
          <Key hollow travel={1} pad="0" fontSize={8} block onClick={() => set(value - step)}>▾</Key>
        </span>
      </div>
    </div>
  );
}
