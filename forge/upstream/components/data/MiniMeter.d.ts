import * as React from "react";

/** 30×5 row meter with percentage; amber at or above `warnAt`. For list rows (scopes, quotas). */
export interface MiniMeterProps {
  /** 0–1. */
  value: number;
  /** Default 0.8. */
  warnAt?: number;
  /** Well width px. Default 30. */
  width?: number;
  label?: boolean;
}

export declare function MiniMeter(props: MiniMeterProps): React.JSX.Element;
