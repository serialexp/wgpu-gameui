import * as React from "react";

/** Dashed outline drop target. */
export interface DropZoneProps {
  active?: boolean;
  children?: React.ReactNode;
  width?: number;
  height?: number;
}

export declare function DropZone(props: DropZoneProps): React.JSX.Element;
