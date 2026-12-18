import React from "react";
import { wellStyle } from "./wellStyle.js";
import { FieldLabel } from "./FieldLabel.jsx";

export function TextArea({ label, value, defaultValue, onChange, rows = 3, placeholder }) {
  const [focus, setFocus] = React.useState(false);
  return (
    <label style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
      {label ? <FieldLabel>{label}</FieldLabel> : null}
      <textarea rows={rows} value={value} defaultValue={defaultValue} placeholder={placeholder}
        onChange={e => onChange && onChange(e.target.value)} onFocus={() => setFocus(true)} onBlur={() => setFocus(false)}
        style={{ ...wellStyle({ focused: focus, pad: "6px 7px", multiline: true }), resize: "vertical", lineHeight: 1.5 }} />
    </label>
  );
}
