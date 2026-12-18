import * as React from "react";

/** 6px resize track with a 2×26 grip that glows while dragging. */
export interface SplitterProps {
  orientation?: "vertical" | "horizontal";
  onDrag?: (e: MouseEvent) => void;
}

export declare function Splitter(props: SplitterProps): React.JSX.Element;
