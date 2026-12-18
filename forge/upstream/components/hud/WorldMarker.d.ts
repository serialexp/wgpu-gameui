import * as React from "react";

/** Badge pinned to a projected world point. On screen: badge on a stem above the point. Off screen: clamps to the bounds edge with an arrow toward the point. Hover shows label + detail. Place inside a positioned viewport. */
export interface WorldMarkerProps {
  /** Screen position of the world point, px within the parent. */
  x: number;
  y: number;
  /** Viewport size for edge clamping. Omit to never clamp. */
  bounds?: { width: number; height: number };
  /** Edge inset when clamped. Default 16. */
  margin?: number;
  /** Phosphor name, drawn fill. Default "warning". */
  icon?: string;
  tone?: "warn" | "danger" | "ok" | "info";
  label?: string;
  detail?: string;
  /** E.g. pan the camera to the point. */
  onClick?: () => void;
  /** Badge px. Default 20. */
  size?: number;
}

export declare function WorldMarker(props: WorldMarkerProps): React.JSX.Element;
