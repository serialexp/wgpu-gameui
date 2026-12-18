// Port of components/data/DropZone.jsx (Forge DS snapshot 1797569150-6948).
//
// Drop targets outline rather than fill, so the content underneath stays readable.

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Dashed outline drop target. */
export interface DropZoneProps {
  active?: boolean;
  children?: JSX.Element;
  width?: number;
  height?: number;
}

export function DropZone(rawProps: DropZoneProps): JSX.Element {
  const props = mergeProps({ active: false, width: 124, height: 78 }, rawProps);
  return (
    <div
      style={sx({
        width: `${props.width}px`,
        height: `${props.height}px`,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        textAlign: "center",
        padding: "8px",
        boxSizing: "border-box",
        borderRadius: "var(--radius)",
        background: props.active ? "oklch(0.74 0.11 var(--hue-accent) / 0.1)" : "rgba(0,0,0,0.3)",
        border: `1px dashed ${props.active ? "var(--accent-tick)" : "rgba(255,255,255,0.18)"}`,
        boxShadow: props.active ? "inset 0 0 0 1px oklch(0.74 0.11 var(--hue-accent) / 0.35)" : "none",
        fontSize: "11px",
        color: "var(--ink-glyph)",
      })}
    >
      {props.children}
    </div>
  );
}
