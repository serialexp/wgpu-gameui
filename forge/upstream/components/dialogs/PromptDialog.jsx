import React from "react";
import { Modal } from "../layout/Modal.jsx";
import { Button } from "../keys/Button.jsx";
import { FieldLabel } from "../forms/FieldLabel.jsx";
import { wellStyle } from "../forms/wellStyle.js";

// One text value. Field is focused with its text selected; Enter submits when valid, Esc cancels.
// validate(v) returns an error string (shown under the field, blocks submit) or nothing.
export function PromptDialog({ open = true, title, children, description, hint, label, defaultValue = "", placeholder, mono = false, validate, required = true,
  okLabel = "OK", cancelLabel = "Cancel", onSubmit, onCancel, width = 340, inline, autoFocus }) {
  const [v, setV] = React.useState(defaultValue);
  const [touched, setTouched] = React.useState(false);
  const [focus, setFocus] = React.useState(false);
  if (!open) return null;
  const err = validate ? validate(v) : null;
  const ok = !err && (!required || v.trim() !== "");
  const submit = () => { setTouched(true); if (ok && onSubmit) onSubmit(v.trim()); };
  const shown = touched && err;
  return (
    <Modal title={title} onClose={onCancel} width={width} inline={inline} autoFocus={autoFocus}
      actions={<React.Fragment><Button onClick={onCancel}>{cancelLabel}</Button><Button variant="primary" disabled={!ok} onClick={submit}>{okLabel}</Button></React.Fragment>}>
      <div style={{ display: "flex", flexDirection: "column", gap: "8px" }}>
        {description || children ? <div>{description}{children}</div> : null}
        <label style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
          {label ? <FieldLabel>{label}</FieldLabel> : null}
          <input type="text" data-autofocus="" data-select="" value={v} placeholder={placeholder} spellCheck={false} aria-invalid={!!shown || undefined}
            onChange={e => { setV(e.target.value); setTouched(true); }} onFocus={() => setFocus(true)} onBlur={() => setFocus(false)}
            onKeyDown={e => { if (e.key === "Enter") { e.preventDefault(); submit(); } }}
            style={{ ...wellStyle({ focused: focus, invalid: !!shown }), fontFamily: mono ? "var(--font-mono)" : "var(--font-sans)" }} />
          {shown ? <span style={{ fontSize: "var(--text-dense)", color: "var(--danger-hint)" }}>{err}</span>
            : hint ? <span style={{ fontSize: "var(--text-dense)", lineHeight: 1.45, color: "var(--ink-dim)", textWrap: "pretty" }}>{hint}</span> : null}
        </label>
      </div>
    </Modal>
  );
}
