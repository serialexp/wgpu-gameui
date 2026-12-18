import * as React from "react";

/** Multi-line well. */
export interface TextAreaProps {
  label?: string;
  value?: string;
  defaultValue?: string;
  onChange?: (v: string) => void;
  rows?: number;
  placeholder?: string;
}

export declare function TextArea(props: TextAreaProps): React.JSX.Element;
