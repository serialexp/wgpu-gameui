import * as React from "react";

export type CursorName = "default" | "pointer" | "grab" | "grabbing" | "move" | "copy" | "busy" | "not-allowed"
  | "text" | "crosshair" | "eyedropper" | "zoom-in" | "zoom-out"
  | "ew-resize" | "ns-resize" | "nwse-resize" | "nesw-resize" | "col-resize" | "row-resize"
  | "place" | "build" | "repair" | "demolish" | "harvest" | "chop" | "mine" | "zone"
  | "move-to" | "rally" | "attack" | "target" | "guard" | "assign" | "pickup" | "talk";

/** Draws a Forge cursor with its hotspot at (x, y) in a positioned parent. For remote player cursors, tutorial overlays and pointer-following placement feedback. The real OS pointer uses the --cursor-* tokens instead. */
export interface CursorProps {
  name?: CursorName;
  x?: number;
  y?: number;
  /** Tints arrow/hand bodies (remote players) and fills the label chip. Game cursors keep their own colour. */
  colour?: string;
  /** Chip beside the cursor: player name, build cost, why placement is blocked. */
  label?: React.ReactNode;
  /** Default 1 (32px). */
  scale?: number;
  style?: React.CSSProperties;
}

export declare function Cursor(props: CursorProps): React.JSX.Element;

/** Same set as CSS values. `css(name, fill?)` → `url(...) hx hy, fallback` for `style.cursor`; use for tinted cursors the tokens can't express. */
export declare const ForgeCursors: {
  names: CursorName[];
  groups: [string, CursorName[]][];
  hotspot(name: CursorName): [number, number];
  css(name: CursorName, fill?: string): string;
  url(name: CursorName, fill?: string): string;
};
