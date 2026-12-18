import * as React from "react";

/** Anchored sheet with stem, holding live controls. */
export interface PopoverProps {
  title?: string;
  onClose?: () => void;
  width?: number;
  children?: React.ReactNode;
  style?: React.CSSProperties;
}

export declare function Popover(props: PopoverProps): React.JSX.Element;
