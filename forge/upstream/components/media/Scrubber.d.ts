import * as React from "react";

/** Media timeline track: buffered + played fill, hover time tip, knob on hover/drag. Also works as a compact volume bar. */
export interface ScrubberProps {
  value?: number;
  max?: number;
  buffered?: number;
  onSeek?: (v: number) => void;
  /** true when a drag starts, false when it ends. */
  onScrub?: (dragging: boolean) => void;
  /** Arrow-key step. Default 5 s (max > 30) or max/50. */
  step?: number;
  format?: (v: number) => string;
  /** Show the knob. Default true; false gives a bare progress meter. */
  knob?: boolean;
  label?: string;
  disabled?: boolean;
  /** Hover tooltip with the time under the pointer. Default true. */
  tip?: boolean;
}

export declare function Scrubber(props: ScrubberProps): React.JSX.Element;
