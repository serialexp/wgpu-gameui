// Port of components/data/MiniMeter.jsx (Forge DS snapshot 1797569150-6948).
//
// Row-scale meter: 30×5 sunken well + mono percentage. Turns amber at warnAt (default 80%).

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** 30×5 row meter with percentage; amber at or above `warnAt`. For list rows (scopes, quotas). */
export interface MiniMeterProps {
  /** 0–1. */
  value: number;
  /** Default 0.8. */
  warnAt?: number;
  /** Well width px. Default 30. */
  width?: number;
  label?: boolean;
}

export function MiniMeter(rawProps: MiniMeterProps): JSX.Element {
  const props = mergeProps({ value: 0, warnAt: 0.8, width: 30, label: true }, rawProps);
  const v = () => Math.max(0, Math.min(1, props.value || 0));
  const warn = () => v() >= props.warnAt;
  return (
    <span style={sx({ display: "inline-flex", alignItems: "center", gap: "6px", flexShrink: 0 })}>
      <span
        style={sx({
          position: "relative",
          width: `${props.width}px`,
          height: "5px",
          borderRadius: "1px",
          overflow: "hidden",
          background: "var(--well-deep)",
          border: "1px solid var(--well-border)",
          boxShadow: "var(--well-inset-row)",
          boxSizing: "content-box",
        })}
      >
        <span
          style={sx({
            position: "absolute",
            left: 0,
            top: 0,
            bottom: 0,
            width: `${v() * 100}%`,
            background: warn() ? "var(--warn-meta)" : "var(--accent)",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.25)",
          })}
        />
      </span>
      {props.label ? (
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-meta)",
            fontVariantNumeric: "tabular-nums",
            minWidth: "4ch",
            textAlign: "right",
            color: warn() ? "var(--warn-meta)" : "var(--ink-glyph)",
          })}
        >
          {Math.round(v() * 100)}%
        </span>
      ) : null}
    </span>
  );
}
