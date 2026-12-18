// Port of components/layout/Splitter.jsx (Forge DS snapshot 1797569150-6948).
//
// 6px track; grip goes 0.26 → 0.55 on hover → accent + glow while dragging (the only live-drag cue).

import { createEffect, createSignal, type JSX, mergeProps, onCleanup } from "solid-js";
import { sx } from "../foundation/sx.ts";

/** 6px resize track with a 2×26 grip that glows while dragging. */
export interface SplitterProps {
  orientation?: "vertical" | "horizontal";
  onDrag?: (e: MouseEvent) => void;
}

export function Splitter(rawProps: SplitterProps): JSX.Element {
  const props = mergeProps({ orientation: "vertical" as const }, rawProps);
  const [hover, setHover] = createSignal(false);
  const [drag, setDrag] = createSignal(false);
  createEffect(() => {
    if (!drag()) return;
    const m = (e: MouseEvent) => props.onDrag?.(e);
    const u = () => setDrag(false);
    window.addEventListener("mousemove", m);
    window.addEventListener("mouseup", u);
    onCleanup(() => {
      window.removeEventListener("mousemove", m);
      window.removeEventListener("mouseup", u);
    });
  });
  const v = () => props.orientation === "vertical";
  return (
    <div
      onMouseDown={(e) => {
        e.preventDefault();
        setDrag(true);
      }}
      onMouseEnter={() => setHover(true)}
      onMouseLeave={() => setHover(false)}
      style={sx({
        flexShrink: 0,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        [v() ? "width" : "height"]: "var(--splitter)",
        cursor: v() ? "col-resize" : "row-resize",
        background: v() ? "linear-gradient(90deg, #16191b, #0e1113)" : "linear-gradient(180deg, #16191b, #0e1113)",
        boxShadow: v()
          ? "inset 1px 0 0 #08090a, inset -1px 0 0 #08090a, inset 2px 0 0 #1e2122"
          : "inset 0 1px 0 #08090a, inset 0 -1px 0 #08090a, inset 0 2px 0 #1e2122",
      })}
    >
      <span
        style={sx({
          [v() ? "width" : "height"]: "2px",
          [v() ? "height" : "width"]: "26px",
          borderRadius: "1px",
          background: drag() ? "var(--accent-grip)" : `rgba(255,255,255,${hover() ? 0.55 : 0.26})`,
          boxShadow: drag() ? "0 0 7px var(--accent-glow)" : "none",
        })}
      />
    </div>
  );
}
