import * as React from "react";

export interface TimelineKey {
  /** Frame. */
  t: number;
  /** Diamond = ease (default) · circle = linear · square = hold (draws a bar to the next key). */
  interp?: "ease" | "linear" | "hold";
}

export interface TimelineTrack {
  id: string;
  label: string;
  /** Indent level. Rows deeper than a group belong to it. */
  depth?: number;
  /** Collapsible header row. Without its own `keys` it shows a summary of its children's keys. */
  group?: boolean;
  /** 3px swatch beside the label, e.g. an axis tint. */
  color?: string;
  muted?: boolean;
  /** Keys can be selected but not moved, added or deleted. */
  locked?: boolean;
  keys?: TimelineKey[];
}

/** Keyframe dope sheet: transport bar · ruler with playhead, play range and markers · one lane per track. Scrub the ruler, drag keys (snaps to frames), marquee-select, double-click a lane to add a key, Ctrl/⌘+wheel to zoom. */
export interface TimelineProps {
  tracks: TimelineTrack[];
  /** Fires with the whole updated track list after a move, add, delete, mute or lock. */
  onChange?: (tracks: TimelineTrack[]) => void;
  /** Last frame. Default 240. */
  length?: number;
  fps?: number;
  /** Controlled playhead. Omit to let the timeline own it. */
  frame?: number;
  onFrame?: (frame: number) => void;
  playing?: boolean;
  onPlay?: (playing: boolean) => void;
  /** Play range [in, out]. Outside is shaded; playback loops inside it. */
  range?: [number, number];
  /** Makes the range ends draggable on the ruler. */
  onRange?: (range: [number, number]) => void;
  /** Initial loop toggle. Default true. */
  loop?: boolean;
  /** Named frames, drawn as amber flags with a dashed line through the lanes. */
  markers?: { t: number; label: string }[];
  /** Makes markers editable: M / "+ Marker" adds one at the playhead (name field opens), drag a flag to move, double-click to rename, Delete removes the selected one. Without it markers are read-only and a click just jumps there. */
  onMarkers?: (markers: { t: number; label: string }[]) => void;
  /** Px. Omit to fill the parent. */
  height?: number;
  headerWidth?: number;
  /** Initial pixels per frame (0.5–40). Default 6. */
  zoom?: number;
}

export declare function Timeline(props: TimelineProps): React.JSX.Element;
export declare function timecode(frame: number, fps: number): string;
