import * as React from "react";

export type GizmoMode = "move" | "rotate" | "scale";
/** Axis "x" | "y" | "z"; plane "xy" | "xz" | "yz" (move); "free" centre (move, screen plane); "uniform" centre (scale); "view" outer ring (rotate, about the view axis). */
export type GizmoHandle = string;

export interface TransformEvent {
  phase: "start" | "drag" | "end";
  mode: GizmoMode;
  handle: GizmoHandle;
  /** Total since drag start, already snapped.
   * move: [dx, dy, dz] — along `basis` for axis/plane handles, world for "free".
   * rotate: degrees, right-hand about the axis (view: about the axis toward the viewer).
   * scale: [sx, sy, sz] factors along `basis`. */
  value: number[] | number;
}

/** Move / rotate / scale manipulator drawn at the pivot. Absolutely positioned: x/y is the pivot in viewport px. */
export interface TransformGizmoProps {
  mode?: GizmoMode;
  x?: number;
  y?: number;
  /** Camera, same convention as ViewGizmo. */
  yaw?: number;
  pitch?: number;
  /** Local axes as three world unit vectors. Default world axes. */
  basis?: number[][];
  /** Axis length in px. Default 92. */
  size?: number;
  /** World units per screen px at the pivot. Default 0.02. */
  unitsPerPx?: number;
  snap?: { move?: number; rotate?: number; scale?: number };
  /** Force a handle hot (e.g. while an X/Y/Z key constraint is held). */
  active?: GizmoHandle | null;
  onTransform?: (e: TransformEvent) => void;
  onHover?: (handle: GizmoHandle | null) => void;
}
export declare function TransformGizmo(props: TransformGizmoProps): React.JSX.Element;
