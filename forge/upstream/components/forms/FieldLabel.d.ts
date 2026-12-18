import * as React from "react";

/** 9px mono caps field label, optional right-aligned readout. */
export interface FieldLabelProps {
  children?: React.ReactNode;
  value?: React.ReactNode;
  style?: React.CSSProperties;
}

export declare function FieldLabel(props: FieldLabelProps): React.JSX.Element;
