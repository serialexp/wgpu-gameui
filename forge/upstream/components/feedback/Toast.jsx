import React from "react";
import { Key } from "../keys/Key.jsx";

// Transient floating notice. 3px tone pip, title + body, ghost close.
const PIP = { info: "var(--accent)", ok: "var(--ok)", warn: "var(--warn-rule)", error: "var(--danger-rule)" };
export function Toast({ title, body, tone = "info", onClose }) {
  return (
    <div style={{ display: "flex", alignItems: "flex-start", gap: "9px", padding: "9px 10px", borderRadius: "var(--radius)", background: "var(--surface-toast)", backdropFilter: "blur(18px)",
      border: "1px solid rgba(0,0,0,0.7)", boxShadow: "var(--shadow-popover)" }}>
      <span style={{ width: "3px", alignSelf: "stretch", borderRadius: "1px", marginTop: "1px", background: PIP[tone] || PIP.info }} />
      <span style={{ display: "flex", flexDirection: "column", gap: "2px", flex: 1 }}>
        <span style={{ fontSize: "var(--text-menu)", fontWeight: 500, color: "var(--ink-emph)" }}>{title}</span>
        {body ? <span style={{ fontSize: "11px", lineHeight: 1.45, color: "var(--ink-glyph)" }}>{body}</span> : null}
      </span>
      {onClose ? <Key tone="ghost" size={17} pad="0" onClick={onClose}>×</Key> : null}
    </div>
  );
}
