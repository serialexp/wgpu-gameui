// Port of components/media/Scrubber.jsx (Forge DS snapshot 1797569150-6948).
//
// Timeline track: buffered (dim) under played (accent). Knob always visible (Forge never hides
// controls); knob={false} for a bare meter. Hover shows the time under the pointer. Seeks live
// while dragging; onScrub(true/false) brackets the drag. Keyboard: ←/→ step (⇧ ×6), Home/End.

import { createEffect, createSignal, type JSX, mergeProps, on, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useDrag } from "../forms/useDrag.ts";
import { ringStyle, useFocusRing } from "../layout/focus.ts";
import { fmtTime } from "./useMedia.ts";

/** Media timeline track: buffered + played fill, hover time tip, knob on hover/drag. Also works as a compact volume bar. */
export interface ScrubberProps {
  value?: number;
  max?: number;
  buffered?: number;
  onSeek?: (v: number) => void;
  /** true when a drag starts, false when it ends. */
  onScrub?: (dragging: boolean) => void;
  /** Arrow-key step. Default 5 s (max > 30) or max/50. */
  step?: number;
  format?: (v: number) => string;
  /** Show the knob. Default true; false gives a bare progress meter. */
  knob?: boolean;
  label?: string;
  disabled?: boolean;
  /** Hover tooltip with the time under the pointer. Default true. */
  tip?: boolean;
}

export function Scrubber(rawProps: ScrubberProps): JSX.Element {
  const props = mergeProps(
    { value: 0, max: 1, format: fmtTime, knob: true, label: "Seek", disabled: false, tip: true },
    rawProps,
  );
  let track: HTMLDivElement | undefined;
  const [hover, setHover] = createSignal<number | null>(null);
  const [ring, fp] = useFocusRing();
  const at = (e: MouseEvent) => {
    const r = (track as HTMLDivElement).getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * props.max;
  };
  const [drag, start] = useDrag((e) => {
    const v = at(e);
    props.onSeek?.(v);
    setHover(v);
  });
  createEffect(on(drag, (d) => props.onScrub?.(d), { defer: true }));
  const step = () => (props.step != null ? props.step : props.max > 30 ? 5 : props.max / 50);
  const key = (e: KeyboardEvent) => {
    if (props.disabled) return;
    const s = e.shiftKey ? step() * 6 : step();
    const n =
      e.key === "ArrowRight"
        ? props.value + s
        : e.key === "ArrowLeft"
          ? props.value - s
          : e.key === "Home"
            ? 0
            : e.key === "End"
              ? props.max
              : null;
    if (n == null) return;
    e.preventDefault();
    props.onSeek?.(Math.min(props.max, Math.max(0, n)));
  };
  const pct = (v: number) => `${props.max > 0 ? Math.min(1, Math.max(0, v / props.max)) * 100 : 0}%`;
  const showKnob = () => !props.disabled && props.knob;
  return (
    <div
      role="slider"
      aria-label={props.label}
      aria-valuemin={0}
      aria-valuemax={props.max}
      aria-valuenow={props.value}
      aria-valuetext={props.format(props.value)}
      aria-disabled={props.disabled || undefined}
      tabIndex={props.disabled ? -1 : 0}
      onKeyDown={key}
      onFocus={fp.onFocus}
      onBlur={fp.onBlur}
      onMouseDown={(e) => !props.disabled && start(e)}
      onMouseMove={(e) => !props.disabled && track && setHover(at(e))}
      onMouseLeave={() => setHover(null)}
      style={sx({
        position: "relative",
        display: "flex",
        alignItems: "center",
        flex: 1,
        minWidth: 0,
        minHeight: "var(--hit-min)",
        outline: "none",
        cursor: props.disabled ? "default" : "pointer",
        opacity: props.disabled ? 0.5 : 1,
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
        })}
      >
        <Show when={props.buffered != null}>
          <div
            data-scrub-buffered=""
            style={sx({
              position: "absolute",
              left: 0,
              top: 0,
              bottom: 0,
              width: pct(props.buffered as number),
              borderRadius: "2px",
              background: "rgba(255,255,255,0.2)",
            })}
          />
        </Show>
        <Show when={hover() != null && !drag()}>
          <div
            style={sx({
              position: "absolute",
              left: 0,
              top: 0,
              bottom: 0,
              width: pct(hover() as number),
              borderRadius: "2px",
              background: "rgba(255,255,255,0.08)",
            })}
          />
        </Show>
        <div
          data-scrub-played=""
          style={sx({
            position: "absolute",
            left: 0,
            top: 0,
            bottom: 0,
            width: pct(props.value),
            borderRadius: "2px",
            background: drag()
              ? "linear-gradient(180deg, var(--accent-fill-live-top), var(--accent-fill-live-bottom))"
              : "linear-gradient(180deg, var(--accent-fill-top), var(--accent-fill-bottom))",
          })}
        />
        <Show when={showKnob()}>
          <div
            data-scrub-knob=""
            style={sx(
              {
                position: "absolute",
                top: "50%",
                left: pct(props.value),
                transform: "translate(-50%, -50%)",
                width: "calc(var(--slider-track) + 5px)",
                height: "calc(var(--slider-track) + 5px)",
                borderRadius: "50%",
                background: drag()
                  ? "linear-gradient(180deg, #cfd6dd, #f1f5f9)"
                  : "linear-gradient(180deg, #f1f5f9, #c6ced5)",
                border: "1px solid rgba(0,0,0,0.6)",
                boxShadow: drag()
                  ? "0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.28)"
                  : "inset 0 1px 0 rgba(255,255,255,0.8), 0 1px 3px rgba(0,0,0,0.6)",
              },
              ringStyle(ring()),
            )}
          />
        </Show>
      </div>
      <Show when={props.tip && hover() != null && !props.disabled}>
        <div
          data-scrub-tip=""
          style={sx({
            position: "absolute",
            bottom: "calc(50% + 10px)",
            left: pct(hover() as number),
            transform: "translateX(-50%)",
            padding: "2px 5px",
            borderRadius: "2px",
            background: "var(--surface-tooltip)",
            border: "1px solid var(--edge-hard)",
            boxShadow: "0 2px 6px rgba(0,0,0,0.5)",
            font: "10px var(--font-mono)",
            color: "var(--ink-value)",
            whiteSpace: "nowrap",
            pointerEvents: "none",
          })}
        >
          {props.format(hover() as number)}
        </div>
      </Show>
    </div>
  );
}
