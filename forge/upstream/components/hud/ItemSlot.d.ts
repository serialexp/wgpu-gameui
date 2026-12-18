import * as React from "react";

/** Square inventory / equipment slot. Empty: sunken well with the slot name or glyph in disabled ink. Filled: lifted, item icon or 4-letter abbreviation, count bottom-right. */
export interface ItemSlotProps {
  /** `icon` is a Phosphor name; otherwise `short` (or the first 4 letters of `name`) is shown. */
  item?: { name: string; short?: string; icon?: string; count?: number } | null;
  /** Slot name for the empty state + tooltip, e.g. "Head". */
  slot?: string;
  /** Phosphor glyph for the empty state instead of the name. */
  slotIcon?: string;
  /** px. Default 40. */
  size?: number;
  selected?: boolean;
  disabled?: boolean;
  onClick?: () => void;
  title?: string;
}

export declare function ItemSlot(props: ItemSlotProps): React.JSX.Element;
