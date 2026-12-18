// Port of components/feedback/Tooltip.jsx (Forge DS snapshot 1797569150-6948).
//
// No delay. 7px offset on the outward side. Shortcut hint in #8d959d (one step over the menu value).

import { createSignal, type JSX, mergeProps, Show } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

export type TooltipSide = "top" | "bottom" | "left" | "right";

/** Zero-delay hover label with optional mono shortcut. */
export interface TooltipProps {
  label: JSX.Element;
  shortcut?: string;
  side?: TooltipSide;
  pinned?: boolean;
  children: JSX.Element;
}

function position(side: TooltipSide): SxStyle {
  if (side === "bottom") return { top: "calc(100% + 7px)", left: "50%", transform: "translateX(-50%)" };
  if (side === "right") return { left: "calc(100% + 7px)", top: "50%", transform: "translateY(-50%)" };
  if (side === "left") return { right: "calc(100% + 7px)", top: "50%", transform: "translateY(-50%)" };
  return { bottom: "calc(100% + 7px)", left: "50%", transform: "translateX(-50%)" };
}

export function Tooltip(rawProps: TooltipProps): JSX.Element {
  const props = mergeProps({ side: "top" as TooltipSide, pinned: false }, rawProps);
  const [show, setShow] = createSignal(false);
  return (
    <span
      style={{ position: "relative", display: "inline-block" }}
      onMouseEnter={() => setShow(true)}
      onMouseLeave={() => setShow(false)}
    >
      {props.children}
      <Show when={show() || props.pinned}>
        <span
          style={sx({
            position: "absolute",
            ...position(props.side),
            zIndex: "var(--z-tooltip)",
            whiteSpace: "nowrap",
            padding: "4px 7px",
            borderRadius: "var(--radius)",
            background: "var(--surface-tooltip)",
            backdropFilter: "var(--blur-tooltip)",
            border: "1px solid rgba(0,0,0,0.7)",
            boxShadow: "var(--shadow-tooltip)",
            fontSize: "11px",
            color: "var(--ink-emph)",
            pointerEvents: "none",
          })}
        >
          {props.label}
          {props.shortcut ? (
            <span
              style={sx({
                fontFamily: "var(--font-mono)",
                fontSize: "10px",
                color: "var(--ink-tip-hint)",
                marginLeft: "5px",
              })}
            >
              {props.shortcut}
            </span>
          ) : null}
        </span>
      </Show>
    </span>
  );
}
