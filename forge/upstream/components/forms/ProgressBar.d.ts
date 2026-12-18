import * as React from "react";

/** 7px sunken bar; determinate fill or stepped indeterminate sweep. */
export interface ProgressBarProps {
  label?: string;
  value?: number;
  indeterminate?: boolean;
}

export declare function ProgressBar(props: ProgressBarProps): React.JSX.Element;
