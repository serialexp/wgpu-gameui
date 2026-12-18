import * as React from "react";

/** Shortcut display: raised caps for instructions, flat mono for footnotes. */
export interface KeycapProps {
  keys: string[];
  variant?: "cap" | "flat";
  context?: "idle" | "disabled" | "tooltip" | "accent";
}

export declare function Keycap(props: KeycapProps): React.JSX.Element;
