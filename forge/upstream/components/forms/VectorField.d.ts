import * as React from "react";

/** 2/3-axis numeric field with scrubbable tinted axis tags. */
export interface VectorFieldProps {
  label?: string;
  value: number[];
  axes?: string[];
  step?: number;
  precision?: number;
  onChange?: (v: number[]) => void;
  labelWidth?: number;
}

export declare function VectorField(props: VectorFieldProps): React.JSX.Element;
