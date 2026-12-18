// Port of components/editors/CurveEditor.jsx (Forge DS snapshot 1797569150-6948).
//
// Keys are raised square plates. Drag a key; double-click to delete; click empty space to add.
// points = [[x 0–1, y 0–1], …] sorted by x.

import { createSignal, Index, type JSX, mergeProps, Show } from "solid-js";
import { sx } from "../foundation/sx.ts";
import { useDrag } from "../forms/useDrag.ts";

export type CurvePoint = [number, number];

/** Keyframe curve in a gridded well: drag, double-click delete, click to add. */
export interface CurveEditorProps {
  points: CurvePoint[];
  onChange?: (p: CurvePoint[]) => void;
  height?: number;
}

const clamp = (x: number) => Math.min(1, Math.max(0, x));

export function CurveEditor(rawProps: CurveEditorProps): JSX.Element {
  const props = mergeProps({ points: [] as CurvePoint[], height: 150 }, rawProps);
  let box: HTMLDivElement | undefined;
  const [sel, setSel] = createSignal<number | null>(null);
  // Which key the current drag moves: read only by the drag's move handler.
  let dragI: number | null = null;
  const at = (e: MouseEvent): CurvePoint => {
    const r = (box as HTMLDivElement).getBoundingClientRect();
    return [clamp((e.clientX - r.left) / r.width), clamp(1 - (e.clientY - r.top) / r.height)];
  };
  const [, start] = useDrag((e) => {
    if (dragI == null) return;
    const p = at(e);
    const i = dragI;
    props.onChange?.(props.points.map((q, k) => (k === i ? p : q)));
  });
  const add = (e: MouseEvent) => {
    const target = e.target as HTMLElement;
    if (target !== e.currentTarget && target.dataset.bg !== "1") return;
    const p = at(e);
    const next = props.points.concat([p]).sort((a, b) => a[0] - b[0]);
    setSel(next.indexOf(p));
    props.onChange?.(next);
  };
  const poly = () =>
    props.points.map((p) => `${(p[0] * 100).toFixed(2)}% ${((1 - p[1]) * 100).toFixed(2)}%`).join(", ");
  return (
    <div
      ref={box}
      onMouseDown={add}
      style={sx({
        position: "relative",
        height: `${props.height}px`,
        borderRadius: "var(--radius)",
        cursor: "crosshair",
        background: "rgba(0,0,0,0.45)",
        border: "1px solid rgba(0,0,0,0.7)",
        boxShadow: "var(--well-inset-tall)",
      })}
    >
      <span
        data-bg="1"
        style={sx({
          position: "absolute",
          inset: 0,
          backgroundImage:
            "linear-gradient(rgba(255,255,255,0.055) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,0.055) 1px, transparent 1px)",
          backgroundSize: "25% 25%",
        })}
      />
      <Show when={props.points.length}>
        <span
          data-bg="1"
          data-curve-fill=""
          style={sx({
            position: "absolute",
            inset: 0,
            clipPath: `polygon(${poly()}, 100% 100%, 0% 100%)`,
            background:
              "linear-gradient(180deg, oklch(0.74 0.11 var(--hue-accent) / 0.3), oklch(0.74 0.11 var(--hue-accent) / 0.05))",
          })}
        />
      </Show>
      <Index each={props.points}>
        {(p, i) => (
          <span
            data-curve-key={i}
            onMouseDown={(e) => {
              e.stopPropagation();
              e.preventDefault();
              dragI = i;
              setSel(i);
              start(e);
            }}
            onDblClick={(e) => {
              e.stopPropagation();
              props.onChange?.(props.points.filter((_, k) => k !== i));
              setSel(null);
            }}
            style={sx({
              position: "absolute",
              left: `${p()[0] * 100}%`,
              top: `${(1 - p()[1]) * 100}%`,
              width: "9px",
              height: "9px",
              marginLeft: "-5px",
              marginTop: "-5px",
              borderRadius: "var(--radius)",
              cursor: "move",
              background: sel() === i ? "linear-gradient(180deg, #ffffff, #cfd6dd)" : "linear-gradient(180deg, #c6ced5, #8b939b)",
              border: "1px solid rgba(0,0,0,0.7)",
              boxShadow:
                sel() === i
                  ? "0 0 0 2px oklch(0.74 0.11 var(--hue-accent) / 0.5), 0 1px 3px rgba(0,0,0,0.6)"
                  : "inset 0 1px 0 rgba(255,255,255,0.7), 0 1px 3px rgba(0,0,0,0.6)",
            })}
          />
        )}
      </Index>
    </div>
  );
}
