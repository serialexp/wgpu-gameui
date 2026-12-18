import * as React from "react";

/** MenuSheet at the cursor; flips up/left at container edges so its corner stays on the cursor. Closes on Escape/outside. */
export interface ContextMenuProps {
  x: number;
  y: number;
  items: any[];
  onSelect?: (label: string) => void;
  onClose?: () => void;
  /** Default: the positioned parent's size. */
  bounds?: { width: number;
  height: number };
}

export declare function ContextMenu(props: ContextMenuProps): React.JSX.Element;
