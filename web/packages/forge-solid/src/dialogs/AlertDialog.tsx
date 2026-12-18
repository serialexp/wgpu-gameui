// Port of components/dialogs/AlertDialog.jsx (Forge DS snapshot 1797569150-6948).
//
// One message, one key. Enter/Space/Esc all dismiss. `detail` = selectable mono block (error text, paths).

import { children, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import type { StatusTone } from "../feedback/StatusIcon.tsx";
import { Button } from "../keys/Button.tsx";
import { Modal } from "../layout/Modal.tsx";

/** Single-key message dialog (info / ok / warn / error) with optional mono detail block. */
export interface AlertDialogProps {
  /** Default true. Render nothing when false. */
  open?: boolean;
  title: JSX.Element;
  children?: JSX.Element;
  /** Selectable mono block — error output, file paths. */
  detail?: string;
  tone?: StatusTone;
  okLabel?: string;
  /** OK, Enter, Esc. */
  onClose?: () => void;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

export function AlertDialog(rawProps: AlertDialogProps): JSX.Element {
  const props = mergeProps({ open: true, tone: "info" as StatusTone, okLabel: "OK", width: 320 }, rawProps);
  const close = () => props.onClose?.();
  return (
    <Show when={props.open}>
      <Modal
        role="alertdialog"
        tone={props.tone}
        title={props.title}
        onClose={props.onClose && close}
        width={props.width}
        inline={props.inline}
        autoFocus={props.autoFocus}
        actions={
          <span data-autofocus="">
            <Button variant="primary" onClick={props.onClose && close}>
              {props.okLabel}
            </Button>
          </span>
        }
      >
        <AlertBody detail={props.detail}>{props.children}</AlertBody>
      </Modal>
    </Show>
  );
}

function AlertBody(props: { detail?: string; children?: JSX.Element }): JSX.Element {
  const body = children(() => props.children);
  return (
    <>
      {body()}
      <Show when={props.detail}>
        <pre
          style={sx({
            margin: body() ? "8px 0 0" : 0,
            padding: "6px 8px",
            maxHeight: "96px",
            overflow: "auto",
            borderRadius: "var(--radius)",
            background: "var(--well-deep)",
            border: "1px solid var(--edge-hard)",
            boxShadow: "var(--well-inset-tall)",
            fontFamily: "var(--font-mono)",
            fontSize: "10px",
            lineHeight: 1.5,
            color: "var(--ink-muted)",
            whiteSpace: "pre-wrap",
            wordBreak: "break-word",
            userSelect: "text",
          })}
        >
          {props.detail}
        </pre>
      </Show>
    </>
  );
}
