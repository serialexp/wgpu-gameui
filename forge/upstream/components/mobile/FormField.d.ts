import * as React from "react";

/** Touch form field (a.k.a. form row, labelled input). Stacked label → control → help; or inline for Switch / compact controls. Group them in ListSection variant="caption". */
export interface FormFieldProps {
  label: React.ReactNode;
  /** Under the control (stacked) or under the label (inline). */
  help?: React.ReactNode;
  /** Replaces help, danger ink. Also set the control's invalid. */
  error?: React.ReactNode;
  /** Label left, control right. For Switch, Checkbox, short Dropdown. Default false. */
  inline?: boolean;
  /** Mono value right of the label, e.g. "hue 22°". */
  readout?: React.ReactNode;
  /** The control: TextField, Dropdown, Switch, swatches… */
  children?: React.ReactNode;
}

export declare function FormField(props: FormFieldProps): React.JSX.Element;
