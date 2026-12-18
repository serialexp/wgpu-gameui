// Port of components/feedback/Toast.jsx (Forge DS snapshot 1797569150-6948).
//
// Transient floating notice. 3px tone pip, title + body, ghost close.

import { children, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

export type ToastTone = "info" | "ok" | "warn" | "error";

const PIP: Record<ToastTone, string> = {
  info: "var(--accent)",
  ok: "var(--ok)",
  warn: "var(--warn-rule)",
  error: "var(--danger-rule)",
};

/** Transient floating notice with tone pip. */
export interface ToastProps {
  title: JSX.Element;
  body?: JSX.Element;
  tone?: ToastTone;
  onClose?: () => void;
}

export function Toast(rawProps: ToastProps): JSX.Element {
  const props = mergeProps({ tone: "info" as ToastTone }, rawProps);
  const body = children(() => props.body);
  return (
    <div
      style={sx({
        display: "flex",
        alignItems: "flex-start",
        gap: "9px",
        padding: "9px 10px",
        borderRadius: "var(--radius)",
        background: "var(--surface-toast)",
        backdropFilter: "blur(18px)",
        border: "1px solid rgba(0,0,0,0.7)",
        boxShadow: "var(--shadow-popover)",
      })}
    >
      <span
        style={sx({
          width: "3px",
          alignSelf: "stretch",
          borderRadius: "1px",
          marginTop: "1px",
          background: PIP[props.tone] || PIP.info,
        })}
      />
      <span style={sx({ display: "flex", flexDirection: "column", gap: "2px", flex: 1 })}>
        <span style={sx({ fontSize: "var(--text-menu)", fontWeight: 500, color: "var(--ink-emph)" })}>{props.title}</span>
        {body() ? (
          <span style={sx({ fontSize: "11px", lineHeight: 1.45, color: "var(--ink-glyph)" })}>{body()}</span>
        ) : null}
      </span>
      {props.onClose ? (
        <Key tone="ghost" size={17} pad="0" onClick={() => props.onClose?.()}>
          ×
        </Key>
      ) : null}
    </div>
  );
}
