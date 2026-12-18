import * as React from "react";

/** Numeric well with a 17px two-key stepper column. */
export interface NumberFieldProps {
  label?: string;
  value?: number;
  step?: number;
  min?: number;
  max?: number;
  precision?: number;
  unit?: string;
  onChange?: (v: number) => void;
}

export declare function NumberField(props: NumberFieldProps): React.JSX.Element;
