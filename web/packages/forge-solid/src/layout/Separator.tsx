// Port of components/layout/Separator.jsx (Forge DS snapshot 1797569150-6948).
//
// Two lines: dark rule + light line beneath. Variants: rule, labelled, vertical, groove.

import { type JSX, Match, mergeProps, Switch } from "solid-js";
import { type SxStyle, sx } from "../foundation/sx.ts";

/** The two-line carved rule. */
export interface SeparatorProps {
  variant?: "rule" | "labelled" | "vertical" | "groove";
  label?: string;
}

const H: SxStyle = { height: "1px", background: "var(--rule)", boxShadow: "var(--rule-hi)" };

export function Separator(rawProps: SeparatorProps): JSX.Element {
  const props = mergeProps({ variant: "rule" as const }, rawProps);
  return (
    <Switch fallback={<div style={sx(H)} />}>
      <Match when={props.variant === "vertical"}>
        <span style={sx({ width: "1px", alignSelf: "stretch", background: "var(--rule)", boxShadow: "var(--rule-hi-v)" })} />
      </Match>
      <Match when={props.variant === "groove"}>
        <div
          style={sx({
            height: "3px",
            borderRadius: "var(--radius)",
            background: "var(--well)",
            borderTop: "1px solid var(--rule)",
            boxShadow: "inset 0 1px 2px rgba(0,0,0,0.5), 0 1px 0 rgba(255,255,255,0.06)",
          })}
        />
      </Match>
      <Match when={props.variant === "labelled" || props.label}>
        <div style={sx({ display: "flex", alignItems: "center", gap: "8px" })}>
          <span style={sx({ flex: 1 }, H)} />
          <span
            style={sx({
              fontFamily: "var(--font-mono)",
              fontSize: "9px",
              letterSpacing: "var(--track-caption)",
              textTransform: "uppercase",
              color: "var(--ink-caption)",
            })}
          >
            {props.label}
          </span>
          <span style={sx({ flex: 1 }, H)} />
        </div>
      </Match>
    </Switch>
  );
}
