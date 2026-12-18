import * as React from "react";

/** Keyframe curve in a gridded well: drag, double-click delete, click to add. */
export interface CurveEditorProps {
  points: [number, number][];
  onChange?: (p: [number, number][]) => void;
  height?: number;
}

export declare function CurveEditor(props: CurveEditorProps): React.JSX.Element;
