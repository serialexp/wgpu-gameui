import * as React from "react";

/** Sheet over a dimmed, blurred backdrop. Traps Tab, Esc closes, focus returns on close. */
export interface ModalProps {
  title: React.ReactNode;
  children?: React.ReactNode;
  /** Footer keys, right-aligned. Order: secondary … primary last. Mark the default key's wrapper with data-autofocus. */
  actions?: React.ReactNode;
  width?: number;
  /** Absolute within the nearest positioned parent (previews). */
  inline?: boolean;
  /** Esc (and backdrop, if dismissOnBackdrop). */
  onClose?: () => void;
  /** StatusIcon beside the title. */
  tone?: "info" | "ok" | "warn" | "error";
  /** Custom mark instead of the tone glyph (e.g. a Thumb). */
  icon?: React.ReactNode;
  /** "alertdialog" for interruptions that need a decision. Default "dialog". */
  role?: "dialog" | "alertdialog";
  /** Move focus in on mount and restore it on unmount. Default true. */
  autoFocus?: boolean;
  /** Clicking the backdrop calls onClose. Default false — dialogs that ask something shouldn't vanish on a stray click. */
  dismissOnBackdrop?: boolean;
}

export declare function Modal(props: ModalProps): React.JSX.Element;
