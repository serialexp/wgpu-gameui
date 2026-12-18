import * as React from "react";

/** Round 13px keys; one latched accent. */
export interface RadioProps {
  options: { value: string;
  label: React.ReactNode }[];
  value?: string;
  onChange?: (v: string) => void;
  direction?: "column" | "row";
}

export declare function Radio(props: RadioProps): React.JSX.Element;
