import * as React from "react";

/** 0–1 slider: sunken 5px track, accent fill, raised knob. */
export interface SliderProps {
  label?: string;
  value?: number;
  onChange?: (v: number) => void;
  mixed?: boolean;
  format?: (v: number) => string;
}

export declare function Slider(props: SliderProps): React.JSX.Element;
