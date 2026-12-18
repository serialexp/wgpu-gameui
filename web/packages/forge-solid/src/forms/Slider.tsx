// Port of components/forms/Slider.jsx (Forge DS snapshot 1797569150-6948).
//
// Mixed: bare sunken track, no fill, no knob, "—" readout, rejects drags.
// Keyboard: ←/→ step 0.01 (⇧ 0.1), Home/End to the ends. Ring on the knob.
// Track thickness = --slider-track; knob scales with it. Outer row pads the drag area to --hit-min.

import { type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { ringStyle, useFocusRing } from "../layout/focus.ts";
import { FieldLabel } from "./FieldLabel.tsx";
import { useDrag } from "./useDrag.ts";

/** 0–1 slider: sunken 5px track, accent fill, raised knob. */
export interface SliderProps {
  label?: string;
  value?: number;
  onChange?: (v: number) => void;
  mixed?: boolean;
  format?: (v: number) => string;
}

export function Slider(rawProps: SliderProps): JSX.Element {
  const props = mergeProps({ value: 0.5, mixed: false, format: (v: number) => v.toFixed(2) }, rawProps);
  let track!: HTMLDivElement;
  const [ring, fp] = useFocusRing();
  const [drag, start] = useDrag((e) => {
    const r = track.getBoundingClientRect();
    props.onChange?.(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)));
  });
  const key = (e: KeyboardEvent) => {
    if (props.mixed) return;
    const s = e.shiftKey ? 0.1 : 0.01;
    const v = props.value;
    const n =
      e.key === "ArrowRight" || e.key === "ArrowUp"
        ? v + s
        : e.key === "ArrowLeft" || e.key === "ArrowDown"
          ? v - s
          : e.key === "Home"
            ? 0
            : e.key === "End"
              ? 1
              : null;
    if (n == null) return;
    e.preventDefault();
    props.onChange?.(Math.round(Math.min(1, Math.max(0, n)) * 1000) / 1000);
  };
  const knob = () =>
    drag()
      ? sx({
          position: "absolute",
          top: "50%",
          transform: "translateY(-50%)",
          left: `${props.value * 100}%`,
          width: "calc(var(--slider-track) + 6px)",
          height: "calc(var(--slider-track) + 8px)",
          marginLeft: "calc(var(--slider-track) / -2 - 3px)",
          borderRadius: "var(--radius)",
          background: "linear-gradient(180deg, #cfd6dd, #f1f5f9)",
          border: "1px solid rgba(0,0,0,0.65)",
          boxShadow: "inset 0 1px 2px rgba(0,0,0,0.35), 0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.28)",
        })
      : sx(
          {
            position: "absolute",
            top: "50%",
            transform: "translateY(-50%)",
            left: `${props.value * 100}%`,
            width: "calc(var(--slider-track) + 6px)",
            height: "calc(var(--slider-track) + 9px)",
            marginLeft: "calc(var(--slider-track) / -2 - 3px)",
            borderRadius: "var(--radius)",
            background: "linear-gradient(180deg, #f1f5f9, #c6ced5)",
            border: "1px solid rgba(0,0,0,0.55)",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.8), 0 1px 3px rgba(0,0,0,0.6)",
          },
          ringStyle(ring()),
        );
  return (
    <div style={sx({ display: "flex", flexDirection: "column", gap: "6px" })}>
      <Show when={props.label}>
        <FieldLabel value={props.mixed ? "—" : props.format(props.value)}>{props.label}</FieldLabel>
      </Show>
      <div
        onMouseDown={(e) => {
          if (!props.mixed) start(e);
        }}
        tabIndex={props.mixed ? -1 : 0}
        role="slider"
        aria-label={props.label}
        aria-valuemin={0}
        aria-valuemax={1}
        aria-valuenow={props.mixed ? undefined : props.value}
        onKeyDown={key}
        onFocus={fp.onFocus}
        onBlur={fp.onBlur}
        style={sx({
          display: "flex",
          alignItems: "center",
          minHeight: "var(--hit-min)",
          outline: "none",
          cursor: props.mixed ? "default" : "pointer",
        })}
      >
        <div
          ref={track}
          style={sx({
            position: "relative",
            flex: 1,
            height: "var(--slider-track)",
            borderRadius: "3px",
            background: "rgba(0,0,0,0.55)",
            border: "1px solid var(--well-border)",
            boxShadow: "inset 0 1px 3px rgba(0,0,0,0.7), 0 1px 0 rgba(255,255,255,0.06)",
            cursor: props.mixed ? "default" : "pointer",
          })}
        >
          <Show when={!props.mixed}>
            <div
              style={sx({
                position: "absolute",
                left: 0,
                top: 0,
                bottom: 0,
                right: `${100 - props.value * 100}%`,
                borderRadius: "2px",
                background: drag()
                  ? "linear-gradient(180deg, var(--accent-fill-live-top), var(--accent-fill-live-bottom))"
                  : "linear-gradient(180deg, var(--accent-fill-top), var(--accent-fill-bottom))",
              })}
            />
            <div style={knob()} />
          </Show>
        </div>
      </div>
    </div>
  );
}
