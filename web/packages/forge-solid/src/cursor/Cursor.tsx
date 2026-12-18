// Port of components/cursor/Cursor.jsx (Forge DS snapshot 1797569150-6948).
//
// Draws a Forge cursor at (x, y) inside a positioned parent, hotspot on the point. For remote/multiplayer cursors,
// tutorial overlays, and placement feedback that follows the pointer (label chip). For the real OS pointer use the
// --cursor-* tokens or ForgeCursors.css(name, fill).
//
// The image is a memo of name and colour, so a cursor that follows the pointer only rewrites its
// left/top: one style patch per move, no new data URL.

import { createMemo, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import {
  CURSOR_GROUPS,
  CURSORS,
  type CursorName,
  cursorCss,
  cursorHotspot,
  cursorUrl,
} from "./cursors.ts";

export type { CursorName } from "./cursors.ts";

/** Draws a Forge cursor with its hotspot at (x, y) in a positioned parent. For remote player cursors, tutorial overlays and pointer-following placement feedback. The real OS pointer uses the --cursor-* tokens instead. */
export interface CursorProps {
  name?: CursorName;
  x?: number;
  y?: number;
  /** Tints arrow/hand bodies (remote players) and fills the label chip. Game cursors keep their own colour. */
  colour?: string;
  /** Chip beside the cursor: player name, build cost, why placement is blocked. */
  label?: JSX.Element;
  /** Default 1 (32px). */
  scale?: number;
  style?: SxStyle;
}

export function Cursor(rawProps: CursorProps): JSX.Element {
  const props = mergeProps({ name: "default" as CursorName, x: 0, y: 0, scale: 1 }, rawProps);
  const hot = () => cursorHotspot(props.name);
  const s = () => 32 * props.scale;
  const src = createMemo(() => cursorUrl(props.name, props.colour));
  return (
    <div
      style={sx(
        {
          position: "absolute",
          left: `${props.x - hot()[0] * props.scale}px`,
          top: `${props.y - hot()[1] * props.scale}px`,
          width: `${s()}px`,
          height: `${s()}px`,
          pointerEvents: "none",
          zIndex: "var(--z-tooltip)",
        },
        props.style,
      )}
    >
      <img src={src()} width={s()} height={s()} alt="" draggable={false} style={{ display: "block" }} />
      <Show when={props.label}>
        <span
          style={sx({
            position: "absolute",
            left: `${(hot()[0] + 14) * props.scale}px`,
            top: `${(hot()[1] + 18) * props.scale}px`,
            whiteSpace: "nowrap",
            padding: "2px 6px",
            borderRadius: "var(--radius)",
            fontFamily: "var(--font-sans)",
            fontSize: "11px",
            fontWeight: 500,
            lineHeight: "15px",
            background: props.colour || "var(--surface-tooltip)",
            color: props.colour ? "#05070a" : "var(--ink-max)",
            border: "1px solid rgba(0,0,0,0.7)",
            boxShadow: "0 2px 6px rgba(0,0,0,0.45)",
          })}
        >
          {props.label}
        </span>
      </Show>
    </div>
  );
}

/** Same set as CSS values. `css(name, fill?)` → `url(...) hx hy, fallback` for `style.cursor`; use for tinted cursors the tokens can't express. */
export const ForgeCursors: {
  names: CursorName[];
  groups: [string, CursorName[]][];
  hotspot(name: CursorName): [number, number];
  css(name: CursorName, fill?: string): string;
  url(name: CursorName, fill?: string): string;
} = {
  names: Object.keys(CURSORS) as CursorName[],
  groups: CURSOR_GROUPS,
  hotspot: cursorHotspot,
  css: cursorCss,
  url: cursorUrl,
};
