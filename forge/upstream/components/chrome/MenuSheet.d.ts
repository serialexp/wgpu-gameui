import * as React from "react";

/** Floating menu sheet: 22px rows, tick · label · shortcut · arrow. */
export interface MenuSheetProps {
  items: { label?: string;
  shortcut?: string;
  checked?: boolean;
  radio?: boolean;
  /** Dimmed, no hover, never fires or opens its submenu. */
  disabled?: boolean;
  /** Why it's disabled — row tooltip. */
  reason?: string;
  danger?: boolean;
  submenu?: any[];
  separator?: boolean }[];
  onSelect?: (label: string) => void;
  minWidth?: number;
  title?: string;
  style?: React.CSSProperties;
  /** Ref to the sheet root (used for placement measurement). */
  sheetRef?: React.Ref<HTMLDivElement>;
}

export declare function MenuSheet(props: MenuSheetProps): React.JSX.Element;
