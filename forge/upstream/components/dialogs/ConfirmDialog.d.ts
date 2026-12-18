import * as React from "react";

/** Two- or three-way decision dialog. Destructive = danger key, focus starts on Cancel. */
export interface ConfirmDialogProps {
  open?: boolean;
  title: React.ReactNode;
  children?: React.ReactNode;
  /** Defaults to "warn" when destructive, none otherwise. */
  tone?: "info" | "ok" | "warn" | "error";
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

export declare function ConfirmDialog(props: ConfirmDialogProps): React.JSX.Element;
