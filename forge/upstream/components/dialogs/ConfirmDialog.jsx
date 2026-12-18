import React from "react";
import { Modal } from "../layout/Modal.jsx";
import { Button } from "../keys/Button.jsx";
import { Checkbox } from "../forms/Checkbox.jsx";

// Ask before doing something. Keys: [alt]  ···  [Cancel] [Confirm]. Destructive confirms are
// danger keys and focus starts on Cancel, so a reflexive Enter never destroys work.
export function ConfirmDialog({ open = true, title, children, tone, confirmLabel = "OK", cancelLabel = "Cancel", altLabel, destructive = false,
  onConfirm, onCancel, onAlt, dontAskLabel, width = 340, inline, autoFocus }) {
  const [skip, setSkip] = React.useState(false);
  if (!open) return null;
  const done = f => () => f && f(skip);
  return (
    <Modal role="alertdialog" tone={tone || (destructive ? "warn" : undefined)} title={title} onClose={done(onCancel)} width={width} inline={inline} autoFocus={autoFocus}
      actions={<React.Fragment>
        {dontAskLabel ? <span style={{ marginRight: "auto" }}><Checkbox checked={skip} onChange={setSkip} label={dontAskLabel} /></span> : null}
        {altLabel ? <span style={{ marginRight: dontAskLabel ? "8px" : "auto" }}><Button variant={destructive ? "default" : "ghost"} onClick={done(onAlt)}>{altLabel}</Button></span> : null}
        <span data-autofocus={destructive ? "" : undefined}><Button onClick={done(onCancel)}>{cancelLabel}</Button></span>
        <span data-autofocus={destructive ? undefined : ""}><Button variant={destructive ? "danger" : "primary"} onClick={done(onConfirm)}>{confirmLabel}</Button></span>
      </React.Fragment>}>
      {children}
    </Modal>
  );
}
