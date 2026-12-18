import * as React from "react";

/** Drop-up body for a StatusBar zone (memory breakdown, disk partitions, frame times, connection info). All sections optional. */
export interface StatusDetailProps {
  /** Mono caps caption. */
  title?: string;
  /** Right side of the caption line, e.g. "5.1 / 16 GB". */
  meta?: React.ReactNode;
  /** Segmented usage bar + legend. `hue` is an oklch hue angle. */
  stack?: { label: string; value: number; display?: string; hue?: number }[];
  /** Denominator for `stack` (defaults to sum — pass capacity to show free space). */
  total?: number;
  /** Label/value rows; `meter` 0–1 draws a thin sunken gauge under the row. */
  rows?: { label: React.ReactNode; value: React.ReactNode; meter?: number; tone?: "ok" | "warn" | "error"; dim?: boolean; selectable?: boolean }[];
  /** Bar history (e.g. frame times); bars over `budget` turn warn. */
  spark?: number[];
  budget?: number;
  sparkUnit?: string;
  /** Actions row, e.g. Keys. */
  footer?: React.ReactNode;
  /** px. Default 240. */
  width?: number;
}

export declare function StatusDetail(props: StatusDetailProps): React.JSX.Element;
