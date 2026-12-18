import * as React from "react";

/** Small lit status dot (a.k.a. status light, presence dot, LED). Session rows, tab headers, job lists. For a labelled tone glyph use StatusIcon. */
export interface StatusDotProps {
  /** running/waiting breathe by default. off = empty socket. */
  tone?: "idle" | "running" | "waiting" | "ok" | "error" | "off";
  /** px. Default 7. */
  size?: number;
  /** Override breathing. */
  pulse?: boolean;
  /** Accessible label + tooltip, e.g. "Waiting for input". */
  title?: string;
}

export declare function StatusDot(props: StatusDotProps): React.JSX.Element;
