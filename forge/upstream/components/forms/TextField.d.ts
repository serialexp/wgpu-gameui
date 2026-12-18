import * as React from "react";

/** Single-line sunken well input with accent focus ring and danger invalid state. */
export interface TextFieldProps {
  label?: string;
  value?: string;
  defaultValue?: string;
  onChange?: (v: string) => void;
  placeholder?: string;
  invalid?: boolean;
  error?: string;
  mono?: boolean;
  disabled?: boolean;
}

export declare function TextField(props: TextFieldProps): React.JSX.Element;
