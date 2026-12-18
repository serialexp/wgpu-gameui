import React from "react";
import { Modal } from "../layout/Modal.jsx";
import { Button } from "../keys/Button.jsx";

// One message, one key. Enter/Space/Esc all dismiss. `detail` = selectable mono block (error text, paths).
export function AlertDialog({ open = true, title, children, detail, tone = "info", okLabel = "OK", onClose, width = 320, inline, autoFocus }) {
  if (!open) return null;
  return (
    <Modal role="alertdialog" tone={tone} title={title} onClose={onClose} width={width} inline={inline} autoFocus={autoFocus}
      actions={<span data-autofocus=""><Button variant="primary" onClick={onClose}>{okLabel}</Button></span>}>
      {children}
      {detail ? <pre style={{ margin: children ? "8px 0 0" : 0, padding: "6px 8px", maxHeight: "96px", overflow: "auto", borderRadius: "var(--radius)", background: "var(--well-deep)", border: "1px solid var(--edge-hard)", boxShadow: "var(--well-inset-tall)",
        fontFamily: "var(--font-mono)", fontSize: "10px", lineHeight: 1.5, color: "var(--ink-muted)", whiteSpace: "pre-wrap", wordBreak: "break-word", userSelect: "text" }}>{detail}</pre> : null}
    </Modal>
  );
}
