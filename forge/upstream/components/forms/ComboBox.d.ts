import * as React from "react";

/** Type-to-filter well with accent match highlighting. List opens below, or above when there's more room there. */
export interface ComboBoxProps {
  /** Strings, or objects for labels / disabled rows. */
  options: (string | { value: string; label?: string; disabled?: boolean; reason?: string })[];
  value?: string;
  onChange?: (v: string) => void;
  placeholder?: string;
}

export declare function ComboBox(props: ComboBoxProps): React.JSX.Element;
