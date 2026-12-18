// Port of components/hud/StatBar.jsx (Forge DS snapshot 1797569150-6948).
//
// Labelled meter for game stats and needs: label · sunken track · value. Colour only when it means something:
// neutral fill normally, warn below `low`, danger below `critical` (label and value turn danger too). Threshold ticks sit in the track.
// tone overrides: "neutral" | "good" | "warn" | "bad" | "accent".

import { type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";

export type StatBarTone = "neutral" | "good" | "warn" | "bad" | "accent";

const FILLS: Record<StatBarTone, string> = {
  neutral: "linear-gradient(180deg, #cdd5dc, #959da5)",
  good: "linear-gradient(180deg, oklch(0.76 0.13 var(--hue-ok)), oklch(0.6 0.13 var(--hue-ok)))",
  warn: "linear-gradient(180deg, var(--warn-meta), var(--warn-chip-bottom))",
  bad: "linear-gradient(180deg, var(--danger-text), var(--danger-chip-bottom))",
  accent: "linear-gradient(180deg, var(--accent-fill-top), var(--accent-fill-bottom))",
};

/** Labelled game meter: label · sunken track · value. Neutral fill; warn below `low`, danger below `critical` (label + value tint). Threshold ticks in the track. */
export interface StatBarProps {
  label?: JSX.Element;
  value: number;
  /** Default 1 (value is a fraction, shown as %). */
  max?: number;
  /** Below this: warn fill, amber value. */
  low?: number;
  /** Below this: danger fill, label + value in danger ink. */
  critical?: number;
  format?: (v: number) => string;
  /** px. Default 72. */
  labelWidth?: number;
  showValue?: boolean;
  /** Override the threshold logic. "good" = ok green, for meters where full is the point (health). */
  tone?: StatBarTone;
  /** Track height px. Default 6. */
  height?: number;
  title?: string;
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
}

export function StatBar(rawProps: StatBarProps): JSX.Element {
  const props = mergeProps({ value: 0, max: 1, labelWidth: 72, showValue: true, height: 6 }, rawProps);
  const f = () => (props.max > 0 ? Math.max(0, Math.min(1, props.value / props.max)) : 0);
  const st = (): StatBarTone =>
    props.tone ||
    (props.critical != null && props.value < props.critical
      ? "bad"
      : props.low != null && props.value < props.low
        ? "warn"
        : "neutral");
  const text = () => {
    if (props.format) return props.format(props.value);
    return props.max === 1 ? `${Math.round(props.value * 100)}%` : String(Math.round(props.value));
  };
  const hasLabel = () => props.label != null;
  const Tick = (p: { t: number | undefined; c: string }) => (
    <Show when={p.t != null && props.max > 0}>
      <span
        style={sx({
          position: "absolute",
          top: "-2px",
          bottom: "-2px",
          left: `calc(${((p.t ?? 0) / props.max) * 100}% - 0.5px)`,
          width: "1px",
          background: p.c,
          opacity: 0.8,
        })}
      />
    </Show>
  );
  const enter = () => props.onMouseEnter?.();
  const leave = () => props.onMouseLeave?.();
  return (
    <div
      title={props.title}
      onMouseEnter={enter}
      onMouseLeave={leave}
      style={sx({
        display: "grid",
        gridTemplateColumns: `${hasLabel() ? `${props.labelWidth}px ` : ""}minmax(0,1fr)${props.showValue ? " auto" : ""}`,
        alignItems: "center",
        columnGap: "8px",
        minHeight: "18px",
      })}
    >
      <Show when={hasLabel()}>
        <span
          style={sx({
            fontSize: "var(--text-row)",
            color: st() === "bad" ? "var(--danger-text)" : "var(--ink-row)",
            whiteSpace: "nowrap",
            overflow: "hidden",
            textOverflow: "ellipsis",
          })}
        >
          {props.label}
        </span>
      </Show>
      <span
        style={sx({
          position: "relative",
          height: `${props.height}px`,
          borderRadius: "var(--radius)",
          background: "var(--well)",
          border: "1px solid var(--well-border)",
          boxShadow: "var(--well-inset-row)",
        })}
      >
        <span
          data-statbar-fill=""
          style={sx({
            position: "absolute",
            left: 0,
            top: 0,
            bottom: 0,
            width: `${f() * 100}%`,
            background: FILLS[st()] || FILLS.neutral,
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.28)",
            borderRadius: "var(--radius)",
          })}
        />
        <Tick t={props.low} c="var(--warn-rule)" />
        <Tick t={props.critical} c="var(--danger-rule)" />
      </span>
      <Show when={props.showValue}>
        <span
          style={sx({
            fontFamily: "var(--font-mono)",
            fontSize: "var(--text-meta)",
            fontVariantNumeric: "tabular-nums",
            minWidth: "28px",
            textAlign: "right",
            color: st() === "bad" ? "var(--danger-text)" : st() === "warn" ? "var(--warn-meta)" : "var(--ink-2)",
          })}
        >
          {text()}
        </span>
      </Show>
    </div>
  );
}
