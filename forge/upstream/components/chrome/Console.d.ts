import * as React from "react";

export interface ConsoleLine {
  /** Timestamp as displayed: "12:04:09" */
  t: string;
  level: "debug" | "info" | "warn" | "error";
  msg: string;
  /** Subsystem tag, right-aligned: "shader", "physics" */
  source?: string;
  /** Stack trace / extra text — makes the row expandable. */
  detail?: string;
}

/** Log body for a bottom dock: level filter chips with counts, search, collapsed repeats, tail-follow. Put it inside DockPanel. */
export interface ConsoleProps {
  lines?: ConsoleLine[];
  onClear?: () => void;
  /** Merge consecutive identical lines into one with a ×n count. Default true. */
  collapse?: boolean;
  /** Which levels start visible. Debug is off by default. */
  defaultLevels?: Partial<Record<ConsoleLine["level"], boolean>>;
  /** Fixed height in px; otherwise fills the parent. */
  height?: number;
}

export declare function Console(props: ConsoleProps): React.JSX.Element;
