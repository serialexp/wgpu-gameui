// Port of components/layout/Popover.jsx (Forge DS snapshot 1797569150-6948).
//
// Anchored sheet with a stem — heavier than a tooltip, lighter than a modal; holds live controls.

import { type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";
import { Key } from "../keys/Key.tsx";

/** Anchored sheet with stem, holding live controls. */
export interface PopoverProps {
  title?: string;
  onClose?: () => void;
  width?: number;
  children?: JSX.Element;
  /** React-form style (camelCase or kebab-case), applied last. */
  style?: SxStyle;
}

export function Popover(rawProps: PopoverProps): JSX.Element {
  const props = mergeProps({ width: 212 }, rawProps);
  return (
    <div
      style={sx(
        {
          position: "relative",
          width: `${props.width}px`,
          display: "flex",
          flexDirection: "column",
          borderRadius: "var(--radius)",
          zIndex: "var(--z-sheet)",
          background: "var(--surface-sheet)",
          backdropFilter: "var(--blur-sheet)",
          border: "1px solid var(--edge-sheet)",
          boxShadow: "0 16px 40px rgba(0,0,0,0.7), inset 0 1px 0 rgba(255,255,255,0.12)",
        },
        props.style,
      )}
    >
      <span
        style={sx({
          position: "absolute",
          top: "-4px",
          left: "50%",
          marginLeft: "-4px",
          width: "7px",
          height: "7px",
          transform: "rotate(45deg)",
          background: "rgba(32,37,42,0.97)",
          borderLeft: "1px solid var(--edge-sheet)",
          borderTop: "1px solid var(--edge-sheet)",
        })}
      />
      <Show when={props.title}>
        <span
          style={sx({
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            padding: "7px 9px",
            borderBottom: "1px solid rgba(0,0,0,0.55)",
            boxShadow: "inset 0 -1px 0 rgba(255,255,255,0.05)",
          })}
        >
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: "9px",
              letterSpacing: "var(--track-caption)",
              textTransform: "uppercase",
              color: "var(--ink-glyph)",
            })}
          >
            {props.title}
          </span>
          <Show when={props.onClose}>
            <Key tone="ghost" size={15} pad="0" travel={1} onClick={() => props.onClose?.()}>
              ×
            </Key>
          </Show>
        </span>
      </Show>
      <span style={sx({ display: "flex", flexDirection: "column", gap: "9px", padding: "9px" })}>{props.children}</span>
    </div>
  );
}
