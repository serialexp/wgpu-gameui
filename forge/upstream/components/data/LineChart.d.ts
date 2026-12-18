import * as React from "react";

/** Multi-series line chart sharing BarChart's frame: thirds gridlines on a nice max, adaptive x labels, legend fade, side tooltip, snap-to-nearest-x hover with a vertical guide. */
export interface LineChartProps {
  /** Shared x values, sorted ascending (index or epoch ms as f64). Omit to use the index. */
  x?: number[];
  /** `values` align with `x`; null breaks the line. `area` fades the colour down to 0. `estimated` dashes the line. `dots` marks each point (auto-hidden past 1 point / 4px). */
  series: { name: string;
  colour: string;
  values: (number | null)[];
  dots?: boolean;
  area?: boolean;
  estimated?: boolean }[];
  /** x is epoch ms: axis labels snap to whole hours / days / Mondays / months (finest that fits ~64px each); tooltip shows the date. Ignored if `labels` is set. */
  time?: boolean;
  /** Running point (true = last index): hollow dot on every series, accent "now" label + baseline tick, "running" in the tooltip. */
  current?: boolean | number;
  /** Per-point x labels (thinned to fit, anchored on the newest). Otherwise xFormat(x). */
  labels?: string[];
  /** Tooltip header per point. */
  longLabels?: string[];
  xFormat?: (x: number) => string;
  /** Y axis + tooltip formatter. */
  format?: (v: number) => string;
  /** Plot height in px. Default 190. */
  height?: number;
  /** Controlled hovered index — share with a Table. */
  hovered?: number | null;
  onHover?: (index: number | null) => void;
  legend?: boolean;
  /** Dashed horizontal line, labelled on the right. */
  referenceY?: number;
  referenceLabel?: string;
  emptyLabel?: string;
  zeroLabel?: string;
}

export declare function LineChart(props: LineChartProps): React.JSX.Element;
