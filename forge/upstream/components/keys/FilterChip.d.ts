import * as React from "react";

/** Multi-select latching pill — a key, not a tag. */
export interface FilterChipProps {
  on?: boolean;
  onChange?: (on: boolean) => void;
  children?: React.ReactNode;
}

export declare function FilterChip(props: FilterChipProps): React.JSX.Element;
