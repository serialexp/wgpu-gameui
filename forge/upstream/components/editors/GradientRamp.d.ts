import * as React from "react";

/** Gradient bar with draggable stops hanging on stems. */
export interface GradientRampProps {
  stops: { at: number;
  color: string }[];
  onChange?: (s: { at: number;
  color: string }[]) => void;
  selected?: number;
  onSelect?: (i: number) => void;
}

export declare function GradientRamp(props: GradientRampProps): React.JSX.Element;
