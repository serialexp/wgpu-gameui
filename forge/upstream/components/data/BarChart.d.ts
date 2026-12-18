import * as React from "react";

/** Stacked vertical bar chart (usage per day / rate-limit window) with per-bar reference cap, current-window hatch, shared hover and tooltip. */
export interface BarChartProps {
  bars: { label: string;
  long_label?: string;
  /** One value per series, bottom-up. */
  segments: number[];
  /** Dashed cap line across this bar. */
  reference?: number | null;
  /** Window still running: hatched + accent "now" tick. */
  current?: boolean }[];
  /** `colour` is categorical, e.g. oklch(0.68 0.1 <hue>) or var(--ink-glyph). `estimated` draws a 40% fill with full-colour outline. */
  series: { name: string;
  colour: string;
  estimated?: boolean }[];
  /** Axis + tooltip formatter, e.g. v => "1.2M". */
  format?: (v: number) => string;
  /** Plot height in px. Default 190. */
  height?: number;
  /** Controlled hovered bar index — share with a Table's `hovered`. */
  hovered?: number | null;
  onHover?: (index: number | null) => void;
  legend?: boolean;
  referenceLabel?: string;
  emptyLabel?: string;
  zeroLabel?: string;
  /** Default 56. */
  maxBarWidth?: number;
  /** Line + dots through bar centres on a right-hand axis (same thirds). null = no value, line breaks. Shown in tooltip + legend. */
  overlay?: { values: (number | null)[];
  /** Right axis max. Default niceMax of the values. Pass 1 for a 0–100% axis. */
  max?: number;
  format?: (v: number) => string;
  colour: string;
  label: string } | null;
}

export declare function BarChart(props: BarChartProps): React.JSX.Element;
