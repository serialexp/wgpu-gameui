import * as React from "react";

export interface ProfZone {
  name: string;
  /** ms, same clock as frames. */
  start: number;
  end: number;
  /** Nesting depth, 0 = outermost. Zones at one depth must not overlap. */
  depth: number;
  /** Source location, shown in the tooltip, e.g. "engine/loop.rs:88". */
  src?: string;
  /** Idle / vsync / lock wait: drawn in the near-ground wait fill with dim label. */
  wait?: boolean;
  /** Override the hashed palette slot. */
  colour?: string;
}

/** Tracy-style zone timeline on one canvas: time ruler + frame row, one lane per thread (header + one row per depth). Zones use a name-hashed dark palette (--prof-zone-0…7) and merge into grey blocks below 2px. Wheel zooms at the cursor, drag pans, shift-drag measures, click selects, double-click fits a zone, click a ruler frame to fit it, click a lane header to collapse. */
export interface ZoneTimelineProps {
  threads: { id?: string; name: string; note?: string; zones: ProfZone[] }[];
  /** Frame marks, oldest first. */
  frames?: { start: number; end: number }[];
  /** Controlled view in ms. Share with FrameGraph via fractional frame indices. */
  view?: { start: number; end: number };
  defaultView?: { start: number; end: number };
  onViewChange?: (view: { start: number; end: number }) => void;
  /** Controlled selected zone (object identity). */
  selected?: ProfZone | null;
  onSelect?: (zone: ProfZone | null, thread: { name: string } | null) => void;
  /** Row height per depth in px. Default 18. */
  laneHeight?: number;
  budget?: number;
  firstId?: number;
  /** Smallest view span in ms. Default 1e-4 (100 ns). */
  minSpan?: number;
}

export declare function ZoneTimeline(props: ZoneTimelineProps): React.JSX.Element;
