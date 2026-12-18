import * as React from "react";

/** The two-line carved rule. */
export interface SeparatorProps {
  variant?: "rule" | "labelled" | "vertical" | "groove";
  label?: string;
}

export declare function Separator(props: SeparatorProps): React.JSX.Element;
