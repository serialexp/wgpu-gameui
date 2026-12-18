import * as React from "react";

/** 13px key checkbox; accent+✓ on, sunken off, default+– mixed. */
export interface CheckboxProps {
  checked?: boolean;
  mixed?: boolean;
  label?: React.ReactNode;
  onChange?: (checked: boolean) => void;
  disabled?: boolean;
}

export declare function Checkbox(props: CheckboxProps): React.JSX.Element;
