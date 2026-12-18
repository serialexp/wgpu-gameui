// Port of components/editors/GradientRamp.jsx (Forge DS snapshot 1797569150-6948).
//
// Stops hang below the bar on a stem so they never cover the colour they set.
// Selected stop takes the white double ring. stops = [{ at: 0–1, color }].

import { Index, type JSX, mergeProps } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useDrag } from "../forms/useDrag.ts";

export interface GradientStop {
  at: number;
  color: string;
}

/** Gradient bar with draggable stops hanging on stems. */
export interface GradientRampProps {
  stops: GradientStop[];
  onChange?: (s: GradientStop[]) => void;
  selected?: number;
  onSelect?: (i: number) => void;
}

/** The CSS gradient a ramp of `stops` paints (any order; sorted by position). */
export function gradientCss(stops: readonly GradientStop[]): string {
  const sorted = stops.slice().sort((a, b) => a.at - b.at);
  return `linear-gradient(90deg, ${sorted.map((s) => `${s.color} ${(s.at * 100).toFixed(1)}%`).join(", ")})`;
}

export function GradientRamp(rawProps: GradientRampProps): JSX.Element {
  const props = mergeProps({ stops: [] as GradientStop[] }, rawProps);
  let bar: HTMLDivElement | undefined;
  // Which stop the current drag moves: read only by the drag's move handler.
  let dragI: number | null = null;
  const [, start] = useDrag((e) => {
    if (dragI == null || !bar) return;
    const r = bar.getBoundingClientRect();
    const i = dragI;
    const at = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
    props.onChange?.(props.stops.map((s, k) => (k === i ? { ...s, at } : s)));
  });
  return (
    <div ref={bar} style={sx({ position: "relative", paddingBottom: "13px" })}>
      <span
        data-ramp-bar=""
        style={sx({
          display: "block",
          height: "18px",
          borderRadius: "var(--radius)",
          background: gradientCss(props.stops),
          border: "1px solid var(--edge-sheet)",
          boxShadow: "inset 0 1px 0 rgba(255,255,255,0.18), 0 1px 0 rgba(255,255,255,0.06)",
        })}
      />
      <Index each={props.stops}>
        {(s, i) => {
          const sel = () => props.selected === i;
          return (
            <span
              data-ramp-stop={i}
              onMouseDown={(e) => {
                e.preventDefault();
                dragI = i;
                props.onSelect?.(i);
                start(e);
              }}
              style={sx({
                position: "absolute",
                top: "14px",
                left: `${s().at * 100}%`,
                marginLeft: "-6px",
                width: "12px",
                display: "flex",
                flexDirection: "column",
                alignItems: "center",
                cursor: "ew-resize",
              })}
            >
              <span style={sx({ width: "1px", height: "6px", background: sel() ? "#f1f5f9" : "rgba(255,255,255,0.45)" })} />
              <span
                style={sx({
                  width: "10px",
                  height: "10px",
                  borderRadius: "var(--radius)",
                  background: s().color,
                  border: "1px solid rgba(0,0,0,0.7)",
                  boxShadow: sel()
                    ? "0 0 0 1px #f1f5f9, 0 0 0 2px rgba(0,0,0,0.7)"
                    : "inset 0 1px 0 rgba(255,255,255,0.3), 0 1px 2px rgba(0,0,0,0.6)",
                })}
              />
            </span>
          );
        }}
      </Index>
    </div>
  );
}
