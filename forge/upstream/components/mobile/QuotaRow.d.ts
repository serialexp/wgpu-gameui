import * as React from "react";

/** Quota / rate-limit row (a.k.a. usage limit, allowance meter). Label + %, sunken track with fill and a pace tick, mono caption. Warn ≥ 80% or > 25pt ahead of pace; danger ≥ 95%. */
export interface QuotaRowProps {
  label: React.ReactNode;
  /** 0–1. */
  used: number;
  /** 0–1: how far through the window. Fill past the tick = ahead of pace. */
  pace?: number;
  /** "resets in 1d 13h · plus plan". */
  caption?: React.ReactNode;
  format?: (v: number) => string;
}

export declare function QuotaRow(props: QuotaRowProps): React.JSX.Element;
