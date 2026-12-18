import * as React from "react";

/** Orientation gizmo for a viewport corner (Y-up). Positive axes are filled lettered knobs joined to the centre; negative are hollow rings. Click a knob to look along it; drag the disc to orbit. */
export interface ViewGizmoProps {
  /** Degrees about world Y. */
  yaw?: number;
  /** Degrees, camera tilt. */
  pitch?: number;
  ortho?: boolean;
  /** Named view shown in the caption, e.g. "Top". */
  view?: string;
  /** "+x" | "-x" | "+y" | "-y" | "+z" | "-z" */
  onSnap?: (axis: string) => void;
  /** Mouse deltas scaled to degrees. */
  onOrbit?: (dYaw: number, dPitch: number) => void;
  /** Makes the Persp/Ortho caption clickable. */
  onToggleOrtho?: () => void;
  size?: number;
}
export declare function ViewGizmo(props: ViewGizmoProps): React.JSX.Element;
