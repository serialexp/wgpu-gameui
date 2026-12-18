// Port of components/mobile/QuotaRow.jsx (Forge DS snapshot 1797569150-6948).
//
// Quota / rate-limit row: label + % on one line, a sunken track with the used fill and a pace tick
// (how far through the window we are — fill past the tick means burning faster than the window
// refills), and a mono caption (resets in…, plan). Warn at 80%, danger at 95%, or when ahead of pace by > 25pt.

import { type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** Quota / rate-limit row (a.k.a. usage limit, allowance meter). Label + %, sunken track with fill and a pace tick, mono caption. Warn ≥ 80% or > 25pt ahead of pace; danger ≥ 95%. */
export interface QuotaRowProps {
  label: JSX.Element;
  /** 0–1. */
  used: number;
  /** 0–1: how far through the window. Fill past the tick = ahead of pace. */
  pace?: number;
  /** "resets in 1d 13h · plus plan". */
  caption?: JSX.Element;
  format?: (v: number) => string;
}

/** QuotaRow's state for a fill and pace: "bad" ≥ 95%, "warn" ≥ 80% or > 25pt ahead of pace, else null. */
export function quotaHeat(used: number, pace?: number): "bad" | "warn" | null {
  const u = Math.max(0, Math.min(1, used));
  return u >= 0.95 ? "bad" : u >= 0.8 || (pace != null && u - pace > 0.25) ? "warn" : null;
}

export function QuotaRow(rawProps: QuotaRowProps): JSX.Element {
  const props = mergeProps({ used: 0, format: (v: number) => `${Math.round(v * 100)}%` }, rawProps);
  const u = () => Math.max(0, Math.min(1, props.used));
  const hot = () => quotaHeat(props.used, props.pace);
  const fill = () =>
    hot() === "bad"
      ? "oklch(0.66 0.17 var(--hue-danger, 25))"
      : hot() === "warn"
        ? "oklch(0.75 0.14 var(--hue-warn, 75))"
        : "var(--ink-icon)";
  const ink = () =>
    hot() === "bad"
      ? "oklch(0.75 0.15 var(--hue-danger, 25))"
      : hot() === "warn"
        ? "oklch(0.8 0.13 var(--hue-warn, 75))"
        : "var(--ink-value)";
  return (
    <div
      style={sx({
        display: "flex",
        flexDirection: "column",
        gap: "6px",
        padding: "10px 16px 12px",
        borderBottom: "1px solid rgba(0,0,0,0.6)",
        boxShadow: "0 1px 0 rgba(255,255,255,0.03)",
      })}
    >
      <div style={sx({ display: "flex", alignItems: "baseline", gap: "8px" })}>
        <span
          style={sx({
            flex: 1,
            minWidth: 0,
            fontSize: "15px",
            color: "var(--ink-value)",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          })}
        >
          {props.label}
        </span>
        <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "14px", color: ink() })}>{props.format(u())}</span>
      </div>
      <div
        role="meter"
        aria-valuenow={Math.round(u() * 100)}
        aria-valuemin={0}
        aria-valuemax={100}
        style={sx({
          position: "relative",
          height: "8px",
          borderRadius: "2px",
          background: "rgba(0,0,0,0.6)",
          boxShadow: "inset 0 1px 2px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.05)",
        })}
      >
        <div
          style={sx({
            position: "absolute",
            left: 0,
            top: 0,
            bottom: 0,
            width: `${u() * 100}%`,
            minWidth: u() > 0 ? "3px" : 0,
            borderRadius: "2px",
            background: fill(),
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.25)",
          })}
        />
        {props.pace != null ? (
          <div
            title={`Window ${Math.round((props.pace ?? 0) * 100)}% elapsed`}
            style={sx({
              position: "absolute",
              left: `calc(${Math.max(0, Math.min(1, props.pace ?? 0)) * 100}% - 1px)`,
              top: "-3px",
              bottom: "-3px",
              width: "2px",
              background: "var(--ink-row)",
              boxShadow: "0 0 0 1px rgba(0,0,0,0.7)",
            })}
          />
        ) : null}
      </div>
      {props.caption ? (
        <span style={sx({ fontFamily: "var(--font-mono)", fontSize: "12px", color: "var(--ink-caption)" })}>
          {props.caption}
        </span>
      ) : null}
    </div>
  );
}
