import * as React from "react";

/** Small scatter in a sunken well: fit points, amber flagged points, dashed median, hover tooltip, empty state. */
export interface ScatterPlotProps {
  /** x is 0..1 or a timestamp; `tip` is shown under the value on hover (e.g. when observed). */
  points: { x: number;
  y: number;
  flagged?: boolean;
  tip?: React.ReactNode }[];
  reference_y?: number | null;
  referenceLabel?: string;
  /** Fit point colour. */
  colour?: string;
  /** Well height. Default 110. */
  height?: number;
  format?: (v: number) => string;
  /** Span labels under the well, e.g. ["14 d ago", "now"]. */
  xLabels?: React.ReactNode[];
  /** Below this count the empty state shows. Default 3. */
  minPoints?: number;
  emptyLabel?: string;
  emptyHint?: string;
  flaggedLabel?: string;
}

export declare function ScatterPlot(props: ScatterPlotProps): React.JSX.Element;
