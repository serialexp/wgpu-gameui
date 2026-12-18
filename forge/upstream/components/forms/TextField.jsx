import React from "react";
import { wellStyle } from "./wellStyle.js";
import { FieldLabel } from "./FieldLabel.jsx";

export function TextField({ label, value, defaultValue, onChange, placeholder, invalid = false, error, mono = false, disabled }) {
  const [focus, setFocus] = React.useState(false);
  const bad = invalid || !!error;
  return (
    <label style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
      {label ? <FieldLabel>{label}</FieldLabel> : null}
      <input type="text" value={value} defaultValue={defaultValue} placeholder={placeholder} disabled={disabled}
        onChange={e => onChange && onChange(e.target.value)} onFocus={() => setFocus(true)} onBlur={() => setFocus(false)}
        style={{ ...wellStyle({ focused: focus, invalid: bad }), fontFamily: mono ? "var(--font-mono)" : "var(--font-sans)", opacity: disabled ? 0.5 : 1 }} />
      {error ? <span style={{ fontSize: "var(--text-dense)", color: "var(--danger-hint)" }}>{error}</span> : null}
    </label>
  );
}
