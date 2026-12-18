import * as React from "react";

export interface DropdownOption { value: string; label?: string; disabled?: boolean; /** Why it's disabled — shown as the row's tooltip. */ reason?: string }

/** Well trigger opening a raised sheet list with a ✓ on the current value. Opens below, or above when there's more room there. */
export interface DropdownProps {
  label?: string;
  /** Strings, or objects for labels / disabled rows. */
  options: (string | DropdownOption)[];
  value?: string;
  onChange?: (v: string) => void;
  mixed?: boolean;
  placeholder?: string;
}

export declare function Dropdown(props: DropdownProps): React.JSX.Element;
