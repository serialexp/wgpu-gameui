import * as React from "react";

/** Thumbnail grid in a tall well. */
export interface AssetGridProps {
  items: { id: string;
  label: string;
  icon?: string;
  fill?: string }[];
  selected?: string;
  onSelect?: (id: string) => void;
  min?: number;
}

export declare function AssetGrid(props: AssetGridProps): React.JSX.Element;
