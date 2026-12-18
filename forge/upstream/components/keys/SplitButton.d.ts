import * as React from "react";
import type { MenuSheetProps } from "../chrome/MenuSheet";

/** Split key: the main half runs the action, the ▾ half opens a MenuSheet of alternatives. */
export interface SplitButtonProps {
  variant?: "primary" | "default" | "danger";
  /** The main half's label: the action it runs now. */
  children?: React.ReactNode;
  /** The main half. */
  onClick?: () => void;
  /** The alternatives, as MenuSheet items; mark the current one with `radio: true`. */
  items: MenuSheetProps["items"];
  /** A menu row was picked: its label. The menu has already closed. */
  onSelect?: (label: string) => void;
  /** Both halves. */
  disabled?: boolean;
  /** Only the ▾ half (also off when there are no items). */
  menuDisabled?: boolean;
  menuTitle?: string;
  menuMinWidth?: number;
  /** Which edge the menu lines up with. Default "end" (right). */
  align?: "start" | "end";
  /** Tooltip on the main half. */
  title?: string;
  style?: React.CSSProperties;
}

export declare function SplitButton(props: SplitButtonProps): React.JSX.Element;
