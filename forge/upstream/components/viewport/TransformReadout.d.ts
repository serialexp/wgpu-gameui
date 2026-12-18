import * as React from "react";

/** Live readout beside the cursor during a transform drag: mode, axis constraint, deltas (or typed value), snap, key hints. Absolutely positioned at x/y in the viewport. */
export interface TransformReadoutProps {
  mode?: "move" | "rotate" | "scale";
  /** "x" | "y" | "z" | "xy" | "xz" | "yz"; omit for free. */
  axis?: string;
  /** [dx, dy, dz], or a single value (rotate, uniform scale). */
  values?: number[];
  /** Default m / ° / ×. */
  unit?: string;
  precision?: number;
  /** Active snap step, e.g. "0.5 m". */
  snap?: string;
  /** Numeric entry in progress — replaces the values with a caret field. */
  typed?: string;
  x?: number;
  y?: number;
  hints?: boolean;
}
export declare function TransformReadout(props: TransformReadoutProps): React.JSX.Element;

/** Rubber-band selection box. add = ⇧, subtract = Ctrl (dashed). */
export interface SelectionMarqueeProps { x0: number; y0: number; x1: number; y1: number; mode?: "replace" | "add" | "subtract"; count?: number }
export declare function SelectionMarquee(props: SelectionMarqueeProps): React.JSX.Element;

/** Dashed point-to-point measure with a distance pill at the midpoint. Snapped ends draw as amber diamonds. */
export interface MeasureLineProps { a: { x: number; y: number }; b: { x: number; y: number }; label?: string; snapped?: [boolean, boolean] }
export declare function MeasureLine(props: MeasureLineProps): React.JSX.Element;

/** Corner stats panel. Rows over budget (or flagged warn) turn amber. */
export interface ViewportStatsProps { title?: string; rows: { label: string; value: number | string; budget?: number; warn?: boolean }[] }
export declare function ViewportStats(props: ViewportStatsProps): React.JSX.Element;
