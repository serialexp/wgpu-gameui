import * as React from "react";

/** Labelled game meter: label · sunken track · value. Neutral fill; warn below `low`, danger below `critical` (label + value tint). Threshold ticks in the track. */
export interface StatBarProps {
  label?: React.ReactNode;
  value: number;
  /** Default 1 (value is a fraction, shown as %). */
  max?: number;
  /** Below this: warn fill, amber value. */
  low?: number;
  /** Below this: danger fill, label + value in danger ink. */
  critical?: number;
  format?: (v: number) => string;
  /** px. Default 72. */
  labelWidth?: number;
  showValue?: boolean;
  /** Override the threshold logic. "good" = ok green, for meters where full is the point (health). */
  tone?: "neutral" | "good" | "warn" | "bad" | "accent";
  /** Track height px. Default 6. */
  height?: number;
  title?: string;
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
}

export declare function StatBar(props: StatBarProps): React.JSX.Element;
