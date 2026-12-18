// Port of components/dialogs/ConfirmDialog.jsx (Forge DS snapshot 1797569150-6948).
//
// Ask before doing something. Keys: [alt]  ···  [Cancel] [Confirm]. Destructive confirms are
// danger keys and focus starts on Cancel, so a reflexive Enter never destroys work.

import { createSignal, type JSX, mergeProps, Show } from "solid-js";
import type { StatusTone } from "../feedback/StatusIcon.tsx";
import { Checkbox } from "../forms/Checkbox.tsx";
import { Button } from "../keys/Button.tsx";
import { Modal } from "../layout/Modal.tsx";

/** Two- or three-way decision dialog. Destructive = danger key, focus starts on Cancel. */
export interface ConfirmDialogProps {
  open?: boolean;
  title: JSX.Element;
  children?: JSX.Element;
  /** Defaults to "warn" when destructive, none otherwise. */
  tone?: StatusTone;
  /** Verb for what happens: "Delete", "Revert", "Save". Avoid "OK"/"Yes". */
  confirmLabel?: string;
  cancelLabel?: string;
  /** Third way, pinned left — e.g. "Don't Save". */
  altLabel?: string;
  destructive?: boolean;
  /** Each receives the "don't ask again" state. */
  onConfirm?: (dontAsk: boolean) => void;
  /** Cancel and Esc. */
  onCancel?: (dontAsk: boolean) => void;
  onAlt?: (dontAsk: boolean) => void;
  /** Shows a checkbox in the footer, e.g. "Don't ask again". */
  dontAskLabel?: string;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

export function ConfirmDialog(rawProps: ConfirmDialogProps): JSX.Element {
  const props = mergeProps(
    { open: true, confirmLabel: "OK", cancelLabel: "Cancel", destructive: false, width: 340 },
    rawProps,
  );
  // Outside the Show, as upstream's state outlives a close: a reopened dialog keeps the box.
  const [skip, setSkip] = createSignal(false);
  const done = (f: "onConfirm" | "onCancel" | "onAlt") => () => props[f]?.(skip());
  return (
    <Show when={props.open}>
      <Modal
        role="alertdialog"
        tone={props.tone || (props.destructive ? "warn" : undefined)}
        title={props.title}
        onClose={done("onCancel")}
        width={props.width}
        inline={props.inline}
        autoFocus={props.autoFocus}
        actions={
          <>
            <Show when={props.dontAskLabel}>
              <span style={{ "margin-right": "auto" }}>
                <Checkbox checked={skip()} onChange={setSkip} label={props.dontAskLabel} />
              </span>
            </Show>
            <Show when={props.altLabel}>
              <span style={{ "margin-right": props.dontAskLabel ? "8px" : "auto" }}>
                <Button variant={props.destructive ? "default" : "ghost"} onClick={done("onAlt")}>
                  {props.altLabel}
                </Button>
              </span>
            </Show>
            <span data-autofocus={props.destructive ? "" : undefined}>
              <Button onClick={done("onCancel")}>{props.cancelLabel}</Button>
            </span>
            <span data-autofocus={props.destructive ? undefined : ""}>
              <Button variant={props.destructive ? "danger" : "primary"} onClick={done("onConfirm")}>
                {props.confirmLabel}
              </Button>
            </span>
          </>
        }
      >
        {props.children}
      </Modal>
    </Show>
  );
}
