import * as React from "react";

/** Single-key message dialog (info / ok / warn / error) with optional mono detail block. */
export interface AlertDialogProps {
  /** Default true. Render nothing when false. */
  open?: boolean;
  title: React.ReactNode;
  children?: React.ReactNode;
  /** Selectable mono block — error output, file paths. */
  detail?: string;
  tone?: "info" | "ok" | "warn" | "error";
  okLabel?: string;
  /** OK, Enter, Esc. */
  onClose?: () => void;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

export declare function AlertDialog(props: AlertDialogProps): React.JSX.Element;
