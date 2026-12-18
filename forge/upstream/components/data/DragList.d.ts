import * as React from "react";

/** Reorderable rows with accent insertion line and ghost. */
export interface DragListProps {
  items: { id: string;
  label: string;
  glyph?: string }[];
  onChange?: (items: any[]) => void;
}

export declare function DragList(props: DragListProps): React.JSX.Element;
