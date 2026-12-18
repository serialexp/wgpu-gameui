import * as React from "react";

/** Labelled command key; semantic alias over Key tones. */
export interface ButtonProps {
  variant?: "primary" | "default" | "danger" | "ghost";
  icon?: React.ReactNode;
  disabled?: boolean;
  flex?: boolean;
  onClick?: () => void;
  children?: React.ReactNode;
  style?: React.CSSProperties;
}

export declare function Button(props: ButtonProps): React.JSX.Element;
