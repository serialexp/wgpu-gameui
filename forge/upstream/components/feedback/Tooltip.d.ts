import * as React from "react";

/** Zero-delay hover label with optional mono shortcut. */
export interface TooltipProps {
  label: React.ReactNode;
  shortcut?: string;
  side?: "top" | "bottom" | "left" | "right";
  pinned?: boolean;
  children: React.ReactNode;
}

export declare function Tooltip(props: TooltipProps): React.JSX.Element;
