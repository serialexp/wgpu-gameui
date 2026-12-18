import * as React from "react";

/** Tracy-style frame graph: one 4px bar per frame, newest right, toned by budget (ok ≤ 1×, warn ≤ 2×, bad). Dashed 1×/2× budget refs, clipped bars get a bright cap. Wheel scrolls history, "Live" snaps back. Drag selects a frame range. Summary row: avg, p99, worst, over-budget count for the selection (or the visible window). */
export interface FrameGraphProps {
  /** Frame durations in ms, oldest first. */
  frames: number[];
  /** Frame budget in ms. Default 1000/60. */
  budget?: number;
  /** Bar scale ceiling in ms; taller bars clip. Default 3 × budget. */
  max?: number;
  /** [a, b) in fractional frame indices — the span the linked ZoneTimeline is showing. Drawn as an accent wash; the graph scrolls to keep it visible. */
  range?: [number, number];
  /** Drag or click on bars: [first, last + 1). */
  onRangeChange?: (range: [number, number]) => void;
  /** Controlled hovered frame index. */
  hovered?: number | null;
  onHover?: (index: number | null) => void;
  /** Frame number of index 0, for labels. */
  firstId?: number;
  /** Plot height in px. Default 56. */
  height?: number;
  /** Stats row above the bars. Default true. */
  summary?: boolean;
}

export declare function FrameGraph(props: FrameGraphProps): React.JSX.Element;
