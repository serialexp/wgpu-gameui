import * as React from "react";

/** 21px label-left / value-right property row; label scrubs. */
export interface PropertyRowProps {
  label: string;
  value?: number;
  step?: number;
  precision?: number;
  unit?: string;
  mixed?: boolean;
  onChange?: (v: number) => void;
  labelWidth?: number;
  children?: React.ReactNode;
}

export declare function PropertyRow(props: PropertyRowProps): React.JSX.Element;
