import * as React from "react";

/** Single-value text prompt: field focused + selected, inline validation, Enter submits. */
export interface PromptDialogProps {
  open?: boolean;
  title: React.ReactNode;
  /** Explains what the value is for — shown between the title and the field. Same slot as children. */
  description?: React.ReactNode;
  children?: React.ReactNode;
  /** Small dim note under the field (format, limits). Replaced by the error while invalid. */
  hint?: React.ReactNode;
  label?: string;
  defaultValue?: string;
  placeholder?: string;
  mono?: boolean;
  /** Return an error string to block submit and show it under the field. */
  validate?: (v: string) => string | null | undefined;
  /** Empty (after trim) blocks submit. Default true. */
  required?: boolean;
  okLabel?: string;
  cancelLabel?: string;
  /** Receives the trimmed value. */
  onSubmit?: (v: string) => void;
  /** Cancel and Esc. */
  onCancel?: () => void;
  width?: number;
  inline?: boolean;
  autoFocus?: boolean;
}

export declare function PromptDialog(props: PromptDialogProps): React.JSX.Element;
